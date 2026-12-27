"""read.py WAY.. : words read by a program that knows nothing of sewing (tesseract, one line, upper and lower case letters allowed), the drawing and each way. -> r-WAY.json"""
import sys; sys.path.insert(0,'/home/claude/work/notes/threads-work/ocr'); A=sys.argv[1:]; sys.argv=['x']
from measure import *
import subprocess,difflib
J=json.load(open(os.environ.get('WORDS','words.json')))
def tess(ims,psm='7'):
    """many lines at once: a list file"""
    os.makedirs('/tmp/lpt/t',exist_ok=True); fs=[]
    for i,im in enumerate(ims): f=f'/tmp/lpt/t/{os.getpid()}-{i}.png'; cv2.imwrite(f,im); fs.append(f)
    l=f'/tmp/lpt/t/{os.getpid()}.txt'; open(l,'w').write('\n'.join(fs)); r=subprocess.run(['nice','-n','15','tesseract',l,'-','--psm',psm,'-l','eng','-c','page_separator=\x0c'],capture_output=True,text=True,env=dict(os.environ,OMP_THREAD_LIMIT='1')).stdout.split('\x0c')
    for f in fs: os.remove(f)
    return [t.strip() for t in r[:len(ims)]]
def same(a,b):
    a,b=a.replace(' ',''),b.replace(' ',''); return sum(m.size for m in difflib.SequenceMatcher(None,a,b,autojunk=False).get_matching_blocks())/max(len(a),len(b),1)
for w in A:
    out={}
    for n,p in J['pages'].items():
        if not os.path.exists(f'sew/{n}-{w}.pes'): continue
        d=page(p)
        if w=='D': s=d
        else: a=dst(f'sew/{n}-{w}.pes'); s=lines(a,np.array(json.load(open(f'm{PF}-{w}.json'))[n]['off']),d.shape)
        if os.environ.get('CLEAN') and w!='D':
            C=os.environ['CLEAN']; near=cv2.dilate(d.astype(np.uint8),cv2.getStructuringElement(cv2.MORPH_ELLIPSE,(11,11)))>0; gap=np.zeros(d.shape,bool)
            for i in {l['w'] for l in p['letters']}:
                L=[l for l in p['letters'] if l['w']==i]; bx=[(min(q[0] for r in l['rings'] for q in r),max(q[0] for r in l['rings'] for q in r),l) for l in L if l['rings']]; bx.sort(key=lambda t:t[0]); wd=J['words'][i]; ys=[q[1] for l in L for r in l['rings'] for q in r]; k=wd.find(' ')
                if k<0: continue
                x0=max(t[1] for t in bx[:k]); x1=min(t[0] for t in bx[k:]); gap[int((min(ys)-.5)*K):int((max(ys)+.5)*K),int(x0*K):int(x1*K)]=1
            s=s&(near|(~gap if C=='word' else gap if C=='letter' else False))
        ims=[]
        here=sorted({l['w'] for l in p['letters']}); WD=[J['words'][i] for i in here]
        for i,word in zip(here,WD):
            P=np.array([q for l in p['letters'] if l['w']==i for r in l['rings'] for q in r]); x0,y0=(P.min(0)-.5)*K; x1,y1=(P.max(0)+.5)*K; c=s[int(max(0,y0)):int(y1),int(max(0,x0)):int(x1)]; im=np.full(c.shape,255,np.uint8); im[c]=0; r=float(os.environ.get('PX','40'))/(p['mm']*K); im=cv2.resize(im,None,fx=r,fy=r,interpolation=cv2.INTER_AREA); ims.append(cv2.GaussianBlur(cv2.copyMakeBorder(im,16,16,16,16,cv2.BORDER_CONSTANT,value=255),(3,3),0))
        o=[[t,same(t,word)] for t,word in zip(tess(ims),WD)]
        # a line it takes for a picture (nothing read) is read again as raw text: the better of both
        bad=[i for i,x in enumerate(o) if x[1]<1]
        for i,t in zip(bad,tess([ims[i] for i in bad],'13') if bad else []):
            if same(t,WD[i])>o[i][1]: o[i]=[t,same(t,WD[i])]
        out[n]=o
    json.dump(out,open(f'rp{os.environ.get("MV","0")}{os.environ.get("CLEAN","")}-{os.environ.get("PX","40")}-{w}.json','w')); 
    for mm in (3,4,5):
        if mm and not any(n.endswith(f'-{mm}') for n in out): continue
        q=[x[1] for n,v in out.items() if not mm or n.endswith(f'-{mm}') for x in v]; print(w,mm or 'all','letters read %.1f %%, whole words %.0f %%'%(100*np.mean(q),100*np.mean([v==1 for v in q])),end='; ')
    print(os.environ.get('MV','no'),os.environ.get('CLEAN',''),flush=True)
