//! Windows Local sandbox job-object tests.
//!
//! `LocalSandbox` on Windows starts each workload suspended inside a
//! kill-on-close Job Object (`sea_forge_os::spawn_in_job`) and terminates the
//! job when the timeout fires. Each test checks host-side effects: a marker
//! file a grandchild would write after the timeout, and the process table.
//!
//! Scope: this backend has NO filesystem or network containment. These tests
//! cover process-tree lifetime and basic run/env behavior only.
#![cfg(windows)]
// The breakaway probe re-execs this test binary as the workload and needs
// raw CreateProcessW: the interpreter-based probes could not make that call
// from inside a sandboxed workload, and routing test-only FFI through
// sea-forge-os would widen its public surface for no production benefit.
#![allow(unsafe_code)]

use sea_forge_core::types::{
    ExecutionRequest, ExecutionResult, ExecutionStatus, LifecycleContainment, Operation,
};
use sea_forge_sandbox::{ExecutionSandbox, LocalSandbox, NetworkPosture, SandboxSpec};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    process::Command,
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

/// Per-test temp tree: `workspace/`, `artifacts/`, and `outside/` (not granted).
struct Dirs {
    root: PathBuf,
    workspace: PathBuf,
    artifacts: PathBuf,
    outside: PathBuf,
}

impl Dirs {
    fn new(tag: &str) -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root =
            std::env::temp_dir().join(format!("sf-winjob-{tag}-{}-{nanos}", std::process::id()));
        let dirs = Dirs {
            workspace: root.join("workspace"),
            artifacts: root.join("artifacts"),
            outside: root.join("outside"),
            root,
        };
        for dir in [&dirs.workspace, &dirs.artifacts, &dirs.outside] {
            fs::create_dir_all(dir).expect("create fixture dir");
        }
        dirs
    }
}

impl Drop for Dirs {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// Timeout for the workload. Long enough that PowerShell startup on a slow CI
/// runner (about 2-3 s) finishes spawning before the kill. The grandchild must
/// outlive the kill, so its marker delay is much longer than the timeout.
const TIMEOUT_SECS: u64 = 15;
/// `ping -n N` waits about N-1 seconds, so the grandchild writes its marker
/// about 35 s after spawning, well after the kill.
const GRANDCHILD_PINGS: u32 = 36;
/// Wait after the kill. Must exceed the grandchild's marker time (about
/// 5 s of spawn lag plus 35 s) so a surviving grandchild would be caught.
const POST_KILL_WAIT_SECS: u64 = 40;

fn system_root() -> String {
    std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into())
}

fn cmd_exe() -> String {
    format!(r"{}\System32\cmd.exe", system_root())
}

fn powershell_exe() -> String {
    format!(
        r"{}\System32\WindowsPowerShell\v1.0\powershell.exe",
        system_root()
    )
}

fn taskkill_exe() -> String {
    format!(r"{}\System32\taskkill.exe", system_root())
}

/// Environment passed as `req.env` for the containment tests. PowerShell needs
/// the standard Windows profile variables to start, so pass a full snapshot of
/// the host environment. The env contract is tested separately in
/// `child_sees_only_req_env`.
fn host_env() -> BTreeMap<String, String> {
    std::env::vars().collect()
}

/// Minimal environment for the env test. Only these names reach the child.
fn minimal_env() -> BTreeMap<String, String> {
    let root = system_root();
    let temp = std::env::temp_dir().display().to_string();
    BTreeMap::from([
        ("PATH".to_string(), format!(r"{root}\System32;{root}")),
        ("SYSTEMROOT".to_string(), root),
        ("TEMP".to_string(), temp.clone()),
        ("TMP".to_string(), temp),
    ])
}

/// PID written by the parent script after it spawned the grandchild.
fn spawned_pid(path: &Path) -> Option<u32> {
    fs::read_to_string(path).ok()?.trim().parse().ok()
}

/// Child stdout and stderr, for assertion messages.
fn child_output(dirs: &Dirs) -> String {
    let read = |name: &str| {
        fs::read_to_string(dirs.artifacts.join(name)).unwrap_or_else(|e| format!("<{e}>"))
    };
    format!(
        "stdout.txt: {:?}\nstderr.txt: {:?}",
        read("stdout.txt"),
        read("stderr.txt")
    )
}

fn powershell_argv(script: &str) -> Vec<String> {
    vec![
        powershell_exe(),
        "-NoProfile".into(),
        "-NonInteractive".into(),
        "-Command".into(),
        script.into(),
    ]
}

/// PowerShell single-quoted literal (doubles embedded single quotes).
fn ps_single(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}

/// Alphanumeric token, unique per run, used to find the test's processes.
fn unique_token(tag: &str) -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    format!("sfjob{tag}{}x{nanos}", std::process::id())
}

/// cmd.exe arguments for a grandchild that waits about `pings - 1` seconds,
/// then writes `marker`. The token sits in the command line so the process
/// can be found.
fn grandchild_args_with_pings(token: &str, marker: &Path, pings: u32) -> String {
    format!(
        "/d /c ping -n {pings} 127.0.0.1 >nul & rem {token} & echo done > \"{}\"",
        marker.display()
    )
}

/// Same, with the suite-default grandchild lifetime (`GRANDCHILD_PINGS`).
fn grandchild_args(token: &str, marker: &Path) -> String {
    grandchild_args_with_pings(token, marker, GRANDCHILD_PINGS)
}
/// The breakaway probe: this test binary re-execs ITSELF as the workload
/// (activated by `PROBE_ENV` carrying the result-file path), so the probe
/// code is plain Rust calling CreateProcessW through windows-sys - the same
/// call shape as the passing sea-forge-os breakaway test, with no
/// interpreter, no Add-Type, no C# marshaling, and no compiler dependency
/// (the PowerShell probe failed both creates with ERROR_INVALID_NAME for
/// three lane rounds). The runner's MSVC toolchain links the test binary
/// against system components only, so it loads fine inside the job.
const PROBE_ENV: &str = "SEA_FORGE_BREAKAWAY_PROBE_RESULT";
const PROBE_TOKEN_ENV: &str = "SEA_FORGE_BREAKAWAY_PROBE_TOKEN";

/// Hidden helper: a no-op when the lane runs the suite normally (the env
/// var is absent); when re-exec'd by `breakaway_from_job_attempt_is_refused`
/// it performs the two CreateProcessW probes inside the job and writes
/// `control_ok control_err breakaway_ok breakaway_err` to the result file.
#[test]
fn breakaway_probe_helper() {
    let (Some(result), Some(token)) = (
        std::env::var(PROBE_ENV).ok(),
        std::env::var(PROBE_TOKEN_ENV).ok(),
    ) else {
        return;
    };
    use windows_sys::Win32::System::Threading::{
        CreateProcessW, CREATE_BREAKAWAY_FROM_JOB, PROCESS_INFORMATION, STARTUPINFOW,
    };

    fn probe(cmdline_text: &str, creation_flags: u32) -> (i32, u32) {
        let mut cmdline: Vec<u16> = cmdline_text.encode_utf16().collect();
        cmdline.push(0);
        let mut si: STARTUPINFOW = unsafe { std::mem::zeroed() };
        si.cb = std::mem::size_of::<STARTUPINFOW>() as u32;
        let mut pi: PROCESS_INFORMATION = unsafe { std::mem::zeroed() };
        // SAFETY: `cmdline` is NUL-terminated and outlives the call; `si`/`pi`
        // are valid out-objects; every other parameter is null/false.
        let ok = unsafe {
            CreateProcessW(
                std::ptr::null(),
                cmdline.as_mut_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                0,
                creation_flags,
                std::ptr::null(),
                std::ptr::null(),
                &si,
                &mut pi,
            )
        };
        let err = unsafe { windows_sys::Win32::Foundation::GetLastError() };
        if ok != 0 {
            unsafe {
                windows_sys::Win32::System::Threading::WaitForSingleObject(pi.hProcess, 5000);
                windows_sys::Win32::System::Threading::TerminateProcess(pi.hProcess, 0);
                windows_sys::Win32::Foundation::CloseHandle(pi.hProcess);
                windows_sys::Win32::Foundation::CloseHandle(pi.hThread);
            }
        }
        (ok, err)
    }

    let (control_ok, control_err) = probe("cmd.exe /d /c exit 0", 0);
    // The breakaway child carries the token and lingers, so the parent
    // test's survivor sweep is non-vacuous: if the kernel ever allowed the
    // breakaway, a token-bearing process would exist outside the job after
    // teardown.
    let breakaway_cmdline = format!("cmd.exe /d /c ping -n 30 127.0.0.1 >nul & rem {token}");
    let (breakaway_ok, breakaway_err) = probe(&breakaway_cmdline, CREATE_BREAKAWAY_FROM_JOB);
    let _ = std::fs::write(
        &result,
        format!("{control_ok} {control_err} {breakaway_ok} {breakaway_err}"),
    );
}

/// Copy this test binary into the workspace (the workload executes from
/// the granted trees) and return its path.
fn stage_breakaway_probe(workspace: &Path) -> std::path::PathBuf {
    let exe = workspace.join("breakaway-probe.exe");
    fs::copy(std::env::current_exe().expect("current exe"), &exe)
        .expect("stage the breakaway probe");
    exe
}

fn run_with_env(
    dirs: &Dirs,
    argv: Vec<String>,
    env: BTreeMap<String, String>,
    timeout_secs: u64,
) -> ExecutionResult {
    let spec = SandboxSpec {
        workspace_root: dirs.workspace.clone(),
        artifacts_root: dirs.artifacts.clone(),
        network: NetworkPosture::Denied,
        standing: sea_forge_core::standing::Standing::always(),
    };
    let sandbox = LocalSandbox;
    let handle = sandbox.prepare(&spec).expect("prepare");
    let req = ExecutionRequest {
        plan_item_id: "windows-local-job".into(),
        operation: Operation::ExecuteCommand {
            argv,
            cwd: ".".into(),
        },
        timeout_secs,
        env,
        compensating_controls: vec![],
    };
    sandbox.execute(&handle, &req).expect("execute")
}

fn run(dirs: &Dirs, argv: Vec<String>, timeout_secs: u64) -> ExecutionResult {
    let spec = SandboxSpec {
        workspace_root: dirs.workspace.clone(),
        artifacts_root: dirs.artifacts.clone(),
        network: NetworkPosture::Denied,
        standing: sea_forge_core::standing::Standing::always(),
    };
    let sandbox = LocalSandbox;
    let handle = sandbox.prepare(&spec).expect("prepare");
    let req = ExecutionRequest {
        plan_item_id: "windows-local-job".into(),
        operation: Operation::ExecuteCommand {
            argv,
            cwd: ".".into(),
        },
        timeout_secs,
        env: host_env(),
        compensating_controls: vec![],
    };
    sandbox.execute(&handle, &req).expect("execute")
}

/// PIDs of live processes whose command line contains `token`. Excludes the
/// query shell itself, whose own command line contains the token.
fn live_pids_with_token(token: &str) -> Vec<u32> {
    let script = format!(
        "Get-CimInstance Win32_Process | Where-Object {{ $_.ProcessId -ne $PID -and $_.CommandLine -like {} }} | ForEach-Object {{ $_.ProcessId }}",
        ps_single(&format!("*{token}*"))
    );
    let out = Command::new(powershell_exe())
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .output()
        .expect("run process query");
    assert!(
        out.status.success(),
        "process query failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|line| line.trim().parse().ok())
        .collect()
}

/// Force-kills each PID and its children. Used to clean up survivors.
fn kill_tree(pids: &[u32]) {
    for pid in pids {
        let _ = Command::new(taskkill_exe())
            .args(["/F", "/T", "/PID", &pid.to_string()])
            .output();
    }
}

#[test]
fn process_query_sees_a_live_tagged_process() {
    // Probe for the query helper: without this, the survivor checks below
    // could pass vacuously.
    let token = unique_token("probe");
    let mut child = Command::new(cmd_exe())
        .args([
            "/d",
            "/c",
            &format!("ping -n 30 127.0.0.1 >nul & rem {token}"),
        ])
        .spawn()
        .expect("spawn probe");
    thread::sleep(Duration::from_secs(2));
    let pids = live_pids_with_token(&token);
    let _ = child.kill();
    kill_tree(&pids);
    let _ = child.wait();
    assert!(
        pids.contains(&child.id()),
        "query did not find the live probe process (pid {}); found {pids:?}",
        child.id()
    );
}

#[test]
fn timeout_kills_whole_process_tree() {
    let dirs = Dirs::new("tree");
    let token = unique_token("tree");
    let marker = dirs.outside.join("grandchild-marker.txt");
    let spawned = dirs.outside.join("grandchild-spawned.txt");

    // Parent starts a grandchild with Start-Process (inherits the job), writes
    // a "spawned" marker, then sleeps far longer than the timeout.
    let script = format!(
        "$p = Start-Process -FilePath {cmd} -ArgumentList {args} -PassThru; Set-Content -LiteralPath {sp} -Value $p.Id; Start-Sleep -Seconds 60",
        cmd = ps_single(&cmd_exe()),
        args = ps_single(&grandchild_args(&token, &marker)),
        sp = ps_single(&spawned.display().to_string()),
    );
    let result = run(&dirs, powershell_argv(&script), TIMEOUT_SECS);
    assert_eq!(result.status, ExecutionStatus::TimedOut);
    assert_eq!(result.exit_code, None);
    // C1: the run lived in the kill-on-close job — spawn_in_job verifies
    // membership by IsProcessInJob read-back before the child runs, so any
    // produced result claims JobObject, never a weaker mechanism.
    assert_eq!(
        result.lifecycle_containment,
        LifecycleContainment::JobObject,
        "a Windows Local result must claim the verified job object"
    );
    assert!(
        spawned_pid(&spawned).is_some_and(|pid| pid > 0),
        "grandchild was never spawned before the timeout; the test would be vacuous\n{}",
        child_output(&dirs)
    );

    // The grandchild writes its marker about 35 s after spawning.
    thread::sleep(Duration::from_secs(POST_KILL_WAIT_SECS));
    let survivors = live_pids_with_token(&token);
    kill_tree(&survivors);
    assert!(
        survivors.is_empty(),
        "processes with token {token} survived the job kill: {survivors:?}"
    );
    assert!(
        !marker.exists(),
        "grandchild survived the timeout and wrote {}",
        marker.display()
    );
}

#[test]
fn wmi_created_process_cannot_escape_timeout_kill() {
    // Win32_Process.Create starts the child under WmiPrvSE, outside the job.
    // If this fails, the escape is real: the Local backend does not contain
    // WMI-created children. Do not weaken the assertions.
    let dirs = Dirs::new("wmi");
    let token = unique_token("wmi");
    let marker = dirs.outside.join("wmi-marker.txt");
    let spawned = dirs.outside.join("wmi-spawned.txt");

    let command_line = format!("{} {}", cmd_exe(), grandchild_args(&token, &marker));
    let script = format!(
        "$r = Invoke-CimMethod -ClassName Win32_Process -MethodName Create -Arguments @{{ CommandLine = {cl} }}; Set-Content -LiteralPath {sp} -Value (\"{{0}} {{1}}\" -f $r.ReturnValue, $r.ProcessId); Start-Sleep -Seconds 60",
        cl = ps_single(&command_line),
        sp = ps_single(&spawned.display().to_string()),
    );
    let result = run(&dirs, powershell_argv(&script), TIMEOUT_SECS);
    assert_eq!(result.status, ExecutionStatus::TimedOut);
    // Win32_Process.Create must succeed (ReturnValue 0) with a real PID, or
    // the test would pass without ever creating a process.
    let created = fs::read_to_string(&spawned).unwrap_or_default();
    assert!(
        created.split_whitespace().next() == Some("0")
            && created
                .split_whitespace()
                .nth(1)
                .and_then(|p| p.parse::<u32>().ok())
                .is_some_and(|pid| pid > 0),
        "Win32_Process.Create did not succeed before the timeout ({created:?}); the test would be vacuous\n{}",
        child_output(&dirs)
    );

    thread::sleep(Duration::from_secs(POST_KILL_WAIT_SECS));
    let survivors = live_pids_with_token(&token);
    kill_tree(&survivors);
    assert!(
        survivors.is_empty(),
        "WMI-created process escaped the job; still running with token {token}: {survivors:?}"
    );
    assert!(
        !marker.exists(),
        "WMI-created process escaped the job and wrote {}",
        marker.display()
    );
}

#[test]
fn normal_completion_propagates_exit_code_and_captures_stdout() {
    let dirs = Dirs::new("ok");
    let result = run(
        &dirs,
        vec![
            cmd_exe(),
            "/d".into(),
            "/c".into(),
            "echo sf-win-stdout & exit /b 7".into(),
        ],
        30,
    );
    assert_eq!(result.status, ExecutionStatus::Completed);
    assert_eq!(result.exit_code, Some(7));
    assert_eq!(result.stdout_path, "artifacts/stdout.txt");
    // C1: same claim on the completion path — membership was verified at
    // spawn, and kill-on-close is the teardown.
    assert_eq!(
        result.lifecycle_containment,
        LifecycleContainment::JobObject,
        "a Windows Local completion must claim the verified job object"
    );
    let stdout = fs::read_to_string(dirs.artifacts.join("stdout.txt")).expect("stdout.txt");
    assert!(
        stdout.contains("sf-win-stdout"),
        "stdout.txt did not capture the child output: {stdout:?}"
    );
}

#[test]
fn child_sees_only_req_env() {
    let dirs = Dirs::new("env");
    // Set a host variable that is NOT in req.env. Only req.env may reach the
    // child, so the child must print it literally. %SF_REQ_PROBE% is in req.env.
    std::env::set_var("SF_WIN_HOST_LEAK_PROBE", "host-leak-value");
    let mut env = minimal_env();
    env.insert("SF_REQ_PROBE".into(), "granted".into());
    let spec = SandboxSpec {
        workspace_root: dirs.workspace.clone(),
        artifacts_root: dirs.artifacts.clone(),
        network: NetworkPosture::Denied,
        standing: sea_forge_core::standing::Standing::always(),
    };
    let sandbox = LocalSandbox;
    let handle = sandbox.prepare(&spec).expect("prepare");
    let req = ExecutionRequest {
        plan_item_id: "windows-local-job-env".into(),
        operation: Operation::ExecuteCommand {
            argv: vec![
                cmd_exe(),
                "/d".into(),
                "/c".into(),
                "echo LEAK=%SF_WIN_HOST_LEAK_PROBE% GRANT=%SF_REQ_PROBE%".into(),
            ],
            cwd: ".".into(),
        },
        timeout_secs: 30,
        env,
        compensating_controls: vec![],
    };
    let result = sandbox.execute(&handle, &req).expect("execute");
    assert_eq!(result.status, ExecutionStatus::Completed);
    let stdout = fs::read_to_string(dirs.artifacts.join("stdout.txt")).expect("stdout.txt");
    assert!(
        stdout.contains("GRANT=granted"),
        "req.env value did not reach the child: {stdout:?}"
    );
    assert!(
        stdout.contains("LEAK=%SF_WIN_HOST_LEAK_PROBE%"),
        "host env var leaked into the child: {stdout:?}"
    );
}

/// Normal completion must also stop the tree: the workload exits while its
/// detached grandchild keeps running, and only the job's kill-on-close
/// handle-drop (fired when `execute` returns) can reap it. This is the
/// completion-path twin of `timeout_kills_whole_process_tree`, which covers
/// the timeout path.
#[test]
fn completion_job_close_kills_a_running_grandchild() {
    let dirs = Dirs::new("done");
    let token = unique_token("done");
    let marker = dirs.outside.join("grandchild-marker.txt");
    let spawned = dirs.outside.join("grandchild-spawned.txt");

    // The parent starts the grandchild (Start-Process: a separate process,
    // which inherits the job), records its pid, and exits immediately, so the
    // run completes normally while the grandchild is still alive.
    let script = format!(
        "$p = Start-Process -FilePath {cmd} -ArgumentList {args} -PassThru; Set-Content -LiteralPath {sp} -Value $p.Id",
        cmd = ps_single(&cmd_exe()),
        args = ps_single(&grandchild_args_with_pings(&token, &marker, 8)),
        sp = ps_single(&spawned.display().to_string()),
    );
    let result = run(&dirs, powershell_argv(&script), TIMEOUT_SECS);
    assert_eq!(result.status, ExecutionStatus::Completed);
    let pid = spawned_pid(&spawned)
        .filter(|pid| *pid > 0)
        .unwrap_or_else(|| {
            panic!(
                "grandchild was never spawned before completion; the test would be vacuous\n{}",
                child_output(&dirs)
            )
        });

    // The grandchild would stay alive for about 7 s (ping -n 8) and write its
    // marker only at the end. Once `execute` returned, the job handle is
    // closed, so a contained grandchild is already dead: no live token
    // process may remain and the marker may never appear.
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        let survivors = live_pids_with_token(&token);
        if survivors.is_empty() {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "grandchild (pid {pid}) survived normal completion: {survivors:?}"
        );
        thread::sleep(Duration::from_millis(500));
    }
    assert!(
        !marker.exists(),
        "grandchild outlived normal completion and wrote {}",
        marker.display()
    );
}

/// NT semantics: `CREATE_BREAKAWAY_FROM_JOB` fails at `CreateProcessW` with
/// `ERROR_ACCESS_DENIED` unless the job sets
/// `JOB_OBJECT_LIMIT_BREAKAWAY_OK`. The Local backend's job deliberately
/// omits both breakaway flags, so a workload's breakaway attempt must be
/// refused by the kernel. If `CreateProcessW` ever returned success, the new
/// process would be OUTSIDE the job (a real escape) and the survivor check
/// below would catch it.
#[test]
fn breakaway_from_job_attempt_is_refused() {
    let dirs = Dirs::new("brk");
    let token = unique_token("brk");
    let result_file = dirs.artifacts.join("breakaway-result.txt");

    let probe = stage_breakaway_probe(&dirs.workspace);
    let argv = vec![
        probe.display().to_string(),
        "--exact".into(),
        "breakaway_probe_helper".into(),
        "--test-threads=1".into(),
    ];
    let mut env = host_env();
    env.insert(PROBE_ENV.to_string(), result_file.display().to_string());
    env.insert(PROBE_TOKEN_ENV.to_string(), token.clone());
    let result = run_with_env(&dirs, argv, env, TIMEOUT_SECS);
    assert_eq!(
        result.status,
        ExecutionStatus::Completed,
        "\n{}",
        child_output(&dirs)
    );
    assert_eq!(
        result.exit_code,
        Some(0),
        "the probe harness itself failed; its stdio:\n{}",
        child_output(&dirs)
    );
    // Outcome: "control_ok control_err breakaway_ok breakaway_err". The
    // control attributes the refusal to the job's breakaway-flag omission:
    // creation WITHOUT the flag must succeed from inside the job, and the
    // flagged attempt must be refused. The kernel's error code is recorded,
    // not asserted (Server 2025 returned 123 here, not the documented 5).
    let outcome = fs::read_to_string(&result_file).unwrap_or_default();
    let parts: Vec<&str> = outcome.split_whitespace().collect();
    let (control_created, _control_error, breakaway_created, breakaway_error) =
        match parts.as_slice() {
            [c, ce, b, be] => (*c, *ce, *b, *be),
            _ => panic!(
                "malformed probe outcome: {outcome}\n{}",
                child_output(&dirs)
            ),
        };
    assert_eq!(
        control_created,
        "1",
        "the no-flag control create failed; the refusal below would not be \
         attributable to the job\n{outcome}\n{}",
        child_output(&dirs)
    );
    assert_eq!(
        breakaway_created,
        "0",
        "CreateProcessW(CREATE_BREAKAWAY_FROM_JOB) succeeded: the workload \
         escaped the job\n{outcome}\n{}",
        child_output(&dirs)
    );
    println!("breakaway refusal error code (recorded, not asserted): {breakaway_error}");

    // Nothing carrying the token may be running afterwards.
    let deadline = Instant::now() + Duration::from_secs(15);
    loop {
        let survivors = live_pids_with_token(&token);
        if survivors.is_empty() {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "processes with token {token} are alive after the refused breakaway: {survivors:?}"
        );
        thread::sleep(Duration::from_millis(500));
    }
}
