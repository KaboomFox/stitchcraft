"""pread.py WAY=BIN:switches .. : word pages on a panel, sewn, read by the thread that shows on top, by height and face; ONLY=regex"""
import sys; sys.path.insert(0,'/home/claude/work/notes/threads-work/ocr'); A=sys.argv[1:]; sys.argv=['x']; os_=__import__('os'); os_.environ['WORDS']='words.json'
from measure import *
import re,difflib
src=open('readpx.py').read(); exec(src[src.index('def tess'):src.index('for w in A:')])
J=json.load(open('words.json')); ON=re.compile(os.environ.get('ONLY','.')); OUT={}
for w in A:
    lab,_,b=w.partition('='); b,_,x=b.partition(':'); out={}
    for n in sorted(f[:-4] for f in os.listdir('psvg')):
        if not ON.search(n): continue
        o=f'psew/{n}-{lab}'; p=J['pages'][n]
        if not os.path.exists(o+'.pes'): r=subprocess.run(['nice','-n','12','../bin/'+b,'plan',f'psvg/{n}.svg','--auto','-p','brother-pe800-5x7','--report',o+'.json','-o',o+'.pes'],capture_output=True,text=True,env={**os.environ,'SC_X_OVER':x.replace('+',',')})
        if not os.path.exists(o+'.pes'): print('none',o,r.stderr[:200]); continue
        a=dst(o+'.pes'); cols=[c['color'].lower() for c in json.load(open(o+'.json'))['threads']]; dark=[sum(int(c[i:i+2],16) for i in (1,3,5))<400 for c in cols]
        q=a[a[:,2]==0]; lo,hi=q[:,:2].min(0),q[:,:2].max(0); off=np.array([p['W']/2,p['H']/2])-(lo+hi)/2; d=page(p); im=np.zeros(d.shape,np.uint8); a=short(a); z=np.round((a[:,:2]+off)*K*16).astype(int)
        for i in range(1,len(a)):
            if a[i,2]==0 and a[i,3]==a[i-1,3]: cv2.line(im,tuple(int(v) for v in z[i-1]),tuple(int(v) for v in z[i]),2 if dark[min(int(a[i,3]),len(dark)-1)] else 1,round(WIDE*K),cv2.LINE_8,4)
        s=im==2; ims=[]; here=sorted({l['w'] for l in p['letters']}); WD=[J['words'][i] for i in here]; bare=float(((im==0)&cv2.dilate(d.astype(np.uint8),np.ones((41,41),np.uint8)).astype(bool)).sum()/K/K)
        for i in here:
            P=np.array([q for l in p['letters'] if l['w']==i for r in l['rings'] for q in r]); x0,y0=(P.min(0)-.5)*K; x1,y1=(P.max(0)+.5)*K; c=s[int(max(0,y0)):int(y1),int(max(0,x0)):int(x1)]; g=np.full(c.shape,255,np.uint8); g[c]=0; r=float(os.environ.get('PX','40'))/(p['mm']*K); g=cv2.resize(g,None,fx=r,fy=r,interpolation=cv2.INTER_AREA); ims.append(cv2.GaussianBlur(cv2.copyMakeBorder(g,16,16,16,16,cv2.BORDER_CONSTANT,value=255),(3,3),0))
        t=[[t,same(t,v)] for t,v in zip(tess(ims),WD)]; bad=[i for i,x in enumerate(t) if x[1]<1]
        for i,v in zip(bad,tess([ims[i] for i in bad],'13') if bad else []):
            if same(v,WD[i])>t[i][1]: t[i]=[v,same(v,WD[i])]
        out[n]=dict(read=t,bare=bare,wrong=float((s^d).sum()/d.sum()),threads=len(cols))
    OUT[lab]=out; json.dump(out,open(f'p-{lab}.json','w'))
    print(f'{lab:8}',' | '.join(f"{mm} mm {100*np.mean([x[1] for n,v in out.items() if n.endswith(f'-{mm}') for x in v['read']]):.1f}/{100*np.mean([x[1]==1 for n,v in out.items() if n.endswith(f'-{mm}') for x in v['read']]):.0f} wrong {100*np.mean([v['wrong'] for n,v in out.items() if n.endswith(f'-{mm}')]):.0f} bare {np.mean([v['bare'] for n,v in out.items() if n.endswith(f'-{mm}')]):.1f}" for mm in (3,4,5,6,8) if any(n.endswith(f'-{mm}') for n in out)),flush=True)
