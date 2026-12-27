import json,glob,sys
n=int(sys.argv[1]) if len(sys.argv)>1 else 150
for f in sorted(glob.glob('out/b*.json')):
    with open(f) as h: t=h.read()
    try: d=json.loads(t[t.index('['):t.rindex(']')+1])
    except Exception: continue
    for r in d: print(r['id'],r['verdict'],'|',(r.get('missing') or '')[:n])
