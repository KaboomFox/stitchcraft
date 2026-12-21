"""python3 -I run.py WHO [names...] -> rows/WHO/NAME.json"""
import json,os,sys,traceback
sys.path.insert(0,'/home/claude/work/notes/border-corners-work'); import bc
who=sys.argv[1]; force='--force' in sys.argv; names=[a for a in sys.argv[2:] if a!='--force'] or [n for _,n in bc.DESIGN]+[d['name'] for d in json.load(open(f'{bc.W}/drawings.json'))]
os.makedirs(f'{bc.W}/rows/{who}',exist_ok=True)
for n in names:
    f=f'{bc.W}/rows/{who}/{n}.json'
    if os.path.exists(f) and not force: continue
    try:
        if force:
            for k in range(4): bc.sew(n,who,k,True)
        r=bc.measure(n,who)
    except Exception as e: r=dict(name=n,who=who,error=f'{type(e).__name__}: {e}'); print(n,who,r['error'][:200],flush=True); traceback.print_exc()
    json.dump(r,open(f,'w'))
print('DONE',who,len(names))
