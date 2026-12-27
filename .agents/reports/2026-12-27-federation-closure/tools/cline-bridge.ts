// Scratch: lets a local test speak to the owner's ClinePass model. Cline's own tools are never approved, and a try of one ends the call.
const PORT = Number(process.env.BRIDGE_PORT ?? 3201), S = import.meta.dir, MODEL = "cline-pass/deepseek-v4.1-flash";
const SYSTEM = "You are a model behind an API. You have no tools of your own and never use any. The user message holds a whole conversation; continue it as the assistant.";
type Call = { function: { name: string; arguments: string } };
type Msg = { role: string; content?: unknown; tool_calls?: Call[] };
type Tool = { function: { name: string; description?: string; parameters?: unknown } };
type Answer = { text: string } | { call: Call["function"] };
const textOf = (c: unknown): string =>
  typeof c === "string" ? c : Array.isArray(c) ? c.map((p) => (p as { text?: string }).text ?? "").join("") : c == null ? "" : JSON.stringify(c);
const shown = (m: Msg) => `[${m.role}]\n${[textOf(m.content), ...(m.tool_calls ?? []).map((c) => `called ${c.function.name} ${c.function.arguments}`)].filter(Boolean).join("\n")}`;
const promptFor = (messages: Msg[], tools: Tool[]) =>
  [
    ...(tools.length ? ["Your tools. Call one at a time. They work in a folder of their own, not the one you were started in: give paths relative to it.\n" + tools.map((t) => JSON.stringify(t.function)).join("\n")] : []),
    ...messages.map(shown),
    tools.length ? "To call one, answer with ONLY one JSON object {\"call\":\"<name>\",\"arguments\":{...}} and nothing before or after it. Call the next tool now. If the [tool] results above show that the work is finished, answer in plain text instead." : "Answer the last user message directly in plain text. You have no tools.",
  ].join("\n\n");


async function ask(_m: string, messages: Msg[], tools: Tool[]): Promise<Answer> {
  const prompt = promptFor(messages, tools);
  if (prompt.length > 120_000) throw new Error("too long for one argument");
  const p = Bun.spawn(["cline", "-P", "cline-pass", "-m", MODEL, "--json", "--auto-approve", "false", "--retries", "1", "--compaction", "off", "--hooks-dir", `${S}/hooks`, "-t", "110", "-s", SYSTEM, prompt], { cwd: `${S}/cwd`, stdin: "ignore", stdout: "pipe", stderr: "pipe", timeout: 115_000 });
  void new Response(p.stderr).text();
  const out = await new Response(p.stdout).text(); await p.exited;
  const events = out.split("\n").flatMap((l) => { try { return [JSON.parse(l)]; } catch { return []; } });
  if (events.some((e) => e.event?.type === "iteration_end" && e.event.hadToolCalls)) throw new Error("it tried a tool of its own");
  const text = String(events.findLast((e) => e.type === "run_result")?.text ?? "").trim();
  if (!text) throw new Error(`no answer: ${JSON.stringify(events.findLast((e) => e.type === "error") ?? null).slice(0, 300)}`);
  const bare = text.replace(/^```(?:json)?\s*|\s*```$/g, ""), at = bare.indexOf('{"call"');
  if (tools.length && at >= 0) {
    try {
      const o = JSON.parse(bare.slice(at)) as { call: string; arguments?: object };
      if (tools.some((t) => t.function.name === o.call)) return { call: { name: o.call, arguments: JSON.stringify(o.arguments ?? {}) } };
    } catch { throw new Error(`a call that cannot be read: ${bare.slice(at, at + 200)}`); }
  }
  return { text };
}

Bun.serve({
  hostname: "127.0.0.1", port: PORT, idleTimeout: 255,
  async fetch(req) {
    const path = new URL(req.url).pathname;
    if (path === "/health") return Response.json({ ok: true });
    if (path.endsWith("/models")) return Response.json({ object: "list", data: [{ id: process.env.BRIDGE_MODEL, object: "model" }] });
    if (!path.endsWith("/chat/completions") || req.method !== "POST") return new Response(null, { status: 404 });
    const body = (await req.json()) as { model: string; messages: Msg[]; tools?: Tool[]; stream?: boolean };
    if (body.model !== MODEL) return Response.json({ error: { message: `refused: ${body.model}` } }, { status: 403 });
    const started = Date.now();
    try {
      const once = () => ask(body.model, body.messages, body.tools ?? []);
      const answer = await once().catch((e: Error) => (console.error(new Date().toISOString(), body.model, "again after:", e.message), once())); // a free route stalls now and then
      console.log(new Date().toISOString(), body.model, "messages", body.messages.length, "call" in answer ? `call ${answer.call.name}` : `chars ${answer.text.length}`, "ms", Date.now() - started);
      require("node:fs").appendFileSync(import.meta.dir + "/answers.jsonl", JSON.stringify({ at: new Date().toISOString(), messages: body.messages.length, answer }) + "\n");
      const message = { role: "assistant", ...("call" in answer ? { content: null, tool_calls: [{ index: 0, id: "call-" + started, type: "function", function: answer.call }] } : { content: answer.text }) };
      const finish_reason = "call" in answer ? "tool_calls" : "stop";
      const base = { id: "cl-" + started, created: Math.floor(started / 1000), model: body.model };
      const size = (s: string) => Math.ceil(s.length / 4);
      const prompt_tokens = body.messages.reduce((n, m) => n + size(textOf(m.content)), 0), completion_tokens = size(JSON.stringify(answer));
      const usage = { prompt_tokens, completion_tokens, total_tokens: prompt_tokens + completion_tokens };
      if (!body.stream) return Response.json({ ...base, object: "chat.completion", choices: [{ index: 0, message, finish_reason }], usage });
      const chunk = (x: object) => `data: ${JSON.stringify({ ...base, object: "chat.completion.chunk", ...x })}\n\n`;
      return new Response(
        chunk({ choices: [{ index: 0, delta: message, finish_reason: null }] }) + chunk({ choices: [{ index: 0, delta: {}, finish_reason }], usage }) + "data: [DONE]\n\n",
        { headers: { "content-type": "text/event-stream" } });
    } catch (e) {
      console.error(new Date().toISOString(), body.model, (e as Error).message);
      return Response.json({ error: { message: (e as Error).message } }, { status: 502 });
    }
  },
});
console.log("cline bridge on", PORT);
