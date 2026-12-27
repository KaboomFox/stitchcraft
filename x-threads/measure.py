"""measure.py WAY .. -> m-WAY.json: each page sewn, laid on its drawing: openings kept by width, letters read, bare cloth, thick, loose, stitches"""
import json,os,sys,subprocess
H='/home/claude/work/notes/threads-work/ocr'; os.chdir(H); WS=sys.argv[1:]; sys.argv=['x']
for q in('large-photos-work','photo-colours-work','x-photos-work','x-zigzag-work'): sys.path.insert(0,'/home/claude/work/notes/'+q)
import numpy as np,cv2,photos,thick
os.makedirs('/tmp/lpt',exist_ok=True); STB='/home/claude/work/notes/best-way-work/bin/stitch-main2'; K=20; WIDE=.42; PF=os.environ.get('PF',''); CACHE='/tmp/lpt/cache'; os.makedirs(CACHE,exist_ok=True)
def dst(pes):
    o='/tmp/lpt/o%d.dst'%os.getpid(); subprocess.run([STB,'convert',pes,'-o',o],check=True,capture_output=True); a=photos.decode(o); os.remove(o); return a
def fill(rings,W,H_,k=K):
    im=np.zeros((round(H_*k),round(W*k)),np.uint8)
    if rings: cv2.fillPoly(im,[np.round(np.array(r)*k*16).astype(np.int32) for r in rings],1,cv2.LINE_8,4)
    return im>0
def fillnz(rings,W,H_,k=K):
    """nonzero winding, row by row (variable fonts overlap their own strokes)"""
    h,w=round(H_*k),round(W*k); im=np.zeros((h,w+1),np.int32)
    for r in rings:
        a=np.array(r)*k; b=np.roll(a,-1,0)
        for (x0,y0),(x1,y1) in zip(a,b):
            if y0==y1: continue
            s=1 if y1>y0 else -1; lo,hi=(y0,y1) if s>0 else (y1,y0); ys=np.arange(max(0,int(np.ceil(lo-.5))),min(h,int(np.ceil(hi-.5))))
            if len(ys): np.add.at(im,(ys,np.clip(np.ceil(x0+(ys+.5-y0)*(x1-x0)/(y1-y0)-.5).astype(int),0,w)),s)
    return np.cumsum(im,1)[:,:w]!=0
def page(p): return fillnz([r for l in p['letters'] for r in l['rings']],p['W'],p['H'])
def short(a):
    """MV=1: a move under 3 mm lies on the cloth as thread (nobody cuts it)"""
    if not os.environ.get('MV'): return a
    ALL=os.environ['MV']=='all'
    a=a.copy(); i=1
    while i<len(a):
        if a[i,2]:
            j=i
            while j<len(a) and a[j,2]: j+=1
            if j<len(a) and a[j,3]==a[i-1,3] and (ALL or np.hypot(*(a[j,:2]-a[i-1,:2]))<3): a[i:j,2]=0; a[i:j,:2]=a[i-1,:2]
            i=j
        i+=1
    return a
def lines(a,off,shape,wide=WIDE,k=K):
    a=short(a)
    im=np.zeros(shape,np.uint8); q=np.round((a[:,:2]+off)*k*16).astype(int)
    for i in np.where(a[1:,2]==0)[0]:
        cv2.line(im,tuple(int(v) for v in q[i]),tuple(int(v) for v in q[i+1]),1,round(wide*k),cv2.LINE_8,4)
    return im>0
def lay(a,d):
    """the offset (mm) that lays the needle path on the drawing: best overlap of the thread with the letters, .05 mm steps"""
    n=a[a[:,2]==0]; ys,xs=np.nonzero(d); o0=np.array([(xs.min()+xs.max())/2/K,(ys.min()+ys.max())/2/K])-np.array([(n[:,0].min()+n[:,0].max())/2,(n[:,1].min()+n[:,1].max())/2])
    im=lines(a,o0,d.shape,.3); best=(-1,0,0); D=d.astype(np.float32)-.5; I=im.astype(np.float32); m=14; r=cv2.matchTemplate(cv2.copyMakeBorder(D,m,m,m,m,cv2.BORDER_CONSTANT,value=-.5),I,cv2.TM_CCORR); _,_,_,(x,y)=cv2.minMaxLoc(r); return o0+np.array([x-m,y-m])/K
def openings(d):
    """what is not letter: its width at each place (diameter of the largest disc of cloth that holds it), as a map in mm, up to 2 mm"""
    out=np.zeros(d.shape,np.float32); e=(~d).astype(np.uint8)
    for w in (.2,.3,.4,.5,.6,.7,.8,.9,1.0,1.2,1.4,1.7,2.0):
        q=max(1,round(w*K)); o=cv2.morphologyEx(e,cv2.MORPH_OPEN,cv2.getStructuringElement(cv2.MORPH_ELLIPSE,(q,q))); out[o>0]=w
    return out
BINS=[(.2,.4),(.4,.5),(.5,.6),(.6,.8),(.8,1),(1,1.4)]
def one(name,way,J):
    p=J['pages'][name]; d=page(p); f=f'sew/{name}-{way}.pes'; a=dst(f); off=lay(a,d); s=lines(a,off,d.shape); mm=p['mm']; R=dict(face=p['face'],mm=mm,kind=p['kind'],off=[float(v) for v in off])
    R['out']=float((s&~d).sum()/K/K); R['drawn']=float(d.sum()/K/K); R['bare']=float((d&~s).sum()/d.sum())
    er=cv2.erode(d.astype(np.uint8),np.ones((3,3),np.uint8))>0; k,l,st,_=cv2.connectedComponentsWithStats((er&~s).astype(np.uint8)); R['bareholes']=float(sum(v for v in st[1:,4] if v>=.05*K*K)/K/K)
    # holes: cloth wholly inside one letter
    H1=[]; 
    for l in p['letters']:
        x0,y0=int((l['x']-1)*K),int((l['y']-mm*1.35)*K); x1,y1=int((l['x']+l['adv']+1)*K),int((l['y']+mm*.45)*K); x0,y0=max(0,x0),max(0,y0)
        g=fillnz([[(q[0]-x0/K,q[1]-y0/K) for q in r] for r in l['rings']],(x1-x0)/K,(y1-y0)/K); S=s[y0:y0+g.shape[0],x0:x0+g.shape[1]]; g=g[:S.shape[0],:S.shape[1]]; k,lb,st,_=cv2.connectedComponentsWithStats((~g).astype(np.uint8),connectivity=4)
        dt=cv2.distanceTransform(np.pad(~g,1).astype(np.uint8),cv2.DIST_L2,5)[1:-1,1:-1]; edge=set(np.unique(np.r_[lb[0],lb[-1],lb[:,0],lb[:,-1]]))
        for i in range(1,k):
            if i in edge or st[i,4]<.04*K*K: continue
            z=lb==i; H1.append([l['c'],round(float(2*dt[z].max()/K),2),round(float(st[i,4]/K/K),3),round(float((z&~S).sum()/K/K),3)])
    R['holes']=H1
    # gaps between strokes and letters: lines through the middle of the cloth, by width: is any cloth left across them?
    cf=f'{CACHE}/{name}.npz'
    if os.path.exists(cf): z=np.load(cf); o,gap=z['o'],z['gap']
    else: o=openings(d); gap=(cv2.morphologyEx(d.astype(np.uint8),cv2.MORPH_CLOSE,cv2.getStructuringElement(cv2.MORPH_ELLIPSE,(int(1.5*K),int(1.5*K))))>0)&~d; np.savez_compressed(cf,o=o,gap=gap)
    R['gaps']=[[float((gap&(o>=lo)&(o<hi)).sum()/K/K),float((gap&~s&(o>=lo)&(o<hi)).sum()/K/K)] for lo,hi in BINS]
    # pieces: how many separate letters of the drawing run together
    k,_=cv2.connectedComponents(d.astype(np.uint8)); k2,_=cv2.connectedComponents(s.astype(np.uint8)); R['pieces']=[k-1,k2-1]
    # letters apart: a letter whose thread touches the next one's
    # fallen apart: a drawn piece whose thread is in 2 pieces or more, or is missing
    k,lb,st,_=cv2.connectedComponentsWithStats(d.astype(np.uint8)); br=[]; gone=0
    sc,sl=cv2.connectedComponents(s.astype(np.uint8))
    for i in range(1,k):
        z=lb==i; u=np.bincount(sl[z],minlength=sc); 
        if u[1:].sum()<.5*z.sum(): gone+=1
        elif (u[1:]>.04*K*K).sum()>1: br.append(i)
    R['broken']=len(br); R['gone']=gone
    t=thick.grid(thick.stitches(f)); w=cv2.boxFilter(t[0],-1,(10,10),normalize=False)*.25; R['fine']=float(w.max()); R['over3']=float((w>3).sum()/100)
    log=open(f'sew/{name}-{way}.log').read(); js=json.load(open(f'sew/{name}-{way}.json')) if way[0]!='C' else {}
    R['stitches']=int((a[:,2]==0).sum()); mv=0; s0=None
    for q,r in zip(a,a[1:]):
        if r[2]: s0=q if s0 is None else s0
        elif s0 is not None: mv+=np.hypot(r[0]-s0[0],r[1]-s0[1])>=2; s0=None
    R['jumps']=int(mv); n=a[1:][a[1:,2]==0]; ln=np.hypot(*(np.diff(a[:,:2],axis=0)).T)[a[1:,2]==0]; R['tiny']=int((ln<.5).sum()); R['thread']=float(ln.sum()); return R
if __name__=='__main__':
    J=json.load(open(os.environ.get('WORDS','words.json')))
    ON=os.environ.get('ONLY','')
    for w in WS:
        o=json.load(open(f'm{PF}-{w}.json')) if ON else {}; o.update({n:one(n,w,J) for n in J['pages'] if os.path.exists(f'sew/{n}-{w}.pes') and n.startswith(ON)}); json.dump(o,open(f'm{PF}-{w}.json','w')); print(w,len(o),flush=True)
