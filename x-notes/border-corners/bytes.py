"""python3 -I bytes.py BIN ENV(K=V,...|-) OTHERBIN : which design pictures sew other stitches than OTHERBIN with no switch"""
import sys,json,os,subprocess,hashlib
sys.path.insert(0,'/home/claude/work/notes/border-corners-work');import bc
B,E,M=sys.argv[1:4]; env={} if E=='-' else dict(x.split('=',1) for x in E.split(';')); n=0; diff=[]; os.makedirs(f'/tmp/bm{os.getpid()}'); os.makedirs(f'/tmp/bb{os.getpid()}')
def pes(b,cmd,o,e): 
    r=subprocess.run([b,*cmd,'-o',o],capture_output=True,text=True,env=dict(os.environ,**e)); return hashlib.md5(open(o,'rb').read()).hexdigest() if r.returncode==0 else 'FAILED '+r.stderr[-200:]
for k in ('logos','patches','text','images'):
    for m in json.load(open(f'{bc.Q}/{k}/design/set.json')):
        if m.get('typed'): L=m['letter']; cmd=['lettering',L['words'],'--font',L['font'],'--height',str(L['height'])]
        else: cmd=['plan',f"{bc.Q}/{k}/design/svg/{m['name']}.svg",'--auto']+(['--style','photo'] if k=='images' else [])
        c=f"{bc.W}/bytes-main.json"; C=json.load(open(c)) if os.path.exists(c) else {}
        if m['name'] not in C: C[m['name']]=pes(M,cmd,f'/tmp/bm{os.getpid()}/x.pes',{}); json.dump(C,open(c,'w'))
        h=pes(B,cmd,f'/tmp/bb{os.getpid()}/x.pes',env); n+=1
        if h!=C[m['name']]: diff.append(m['name']); print(k,m['name'],h if 'FAILED' in h else 'differs',flush=True)
print('same',n-len(diff),'of',n)
