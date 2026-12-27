"""edge.py: one owner of the sewn edge, tried on an expanded design (SVG of `stitch expand`): every automatic part's outline is moved so that its THREAD ends at the drawn edge + an allowance.
env W: "ae=.1,as=.1,share=.2,L=.5"  ae/as = allowance at rows' ends / along rows' sides, share = most of a gap the thread may take a side, L = least needle width. W=today: nothing moved
used as a stitch binary: edge.py plan FILE [--auto | --size MM --vectorcraft-cli VC] [--set ..] --report R -o P  (env BIN = the real one)"""
import sys,os,re,subprocess,math
import numpy as np
from shapely.geometry import Polygon,LineString,Point,MultiPolygon,MultiLineString
from shapely.ops import unary_union,linemerge
from shapely.strtree import STRtree
import shapely,shapely.ops
HALF=.21; TOUCH=.06; Q=.03
def rings(d):
    """rings of a path as the engine writes it: M L C Q Z, absolute; curves flattened"""
    out=[];cur=[]
    for c,t in re.findall(r'([MLCQZHV])([^MLCQZHV]*)',d):
        v=np.array([float(q) for q in re.findall(r'-?\d+\.?\d*(?:e-?\d+)?',t)]).reshape(-1,2)
        if c=='M':
            if cur: out.append((np.array(cur),False))
            cur=[v[0],*v[1:]]
        elif c=='L': cur+=list(v)
        elif c in 'CQ':
            n=3 if c=='C' else 2
            for k in range(0,len(v),n):
                p=[cur[-1],*v[k:k+n]]; u=np.linspace(0,1,13)[1:,None]
                cur+=list((1-u)**3*p[0]+3*u*(1-u)**2*p[1]+3*u*u*(1-u)*p[2]+u**3*p[3]) if n==3 else list((1-u)**2*p[0]+2*u*(1-u)*p[1]+u*u*p[2])
        elif c=='Z': out.append((np.array(cur),True)); cur=[]
        else: raise ValueError(c)
    if cur: out.append((np.array(cur),False))
    return out
def region(d):
    g=Polygon()
    for p,_ in rings(d):
        if len(p)>=3: g=g.symmetric_difference(Polygon(p).buffer(0))
    return g.buffer(0)
polys=lambda g:[p for p in (g.geoms if hasattr(g,'geoms') else [g]) if p.geom_type=='Polygon' and not p.is_empty]
def dpath(g): return ' '.join('M '+' L '.join(f'{x:.4f},{y:.4f}' for x,y in r.coords[:-1])+' Z' for p in polys(g) for r in [p.exterior,*p.interiors])
def rays(o,dv,far,tree,segs,facing=None):
    # facing: outward normals of the edge looked from; only an edge that looks the other way (60 degrees at most off) counts
    """distance along each ray from o+.01dv to the first of segs (n,2,2), far when none"""
    L=shapely.linestrings(np.stack([o+.01*dv,o+far*dv],1)); i,j=tree.query(L,predicate='intersects'); out=np.full(len(o),float(far))
    if len(i):
        p=o[i];r=dv[i];a=segs[j,0];b=segs[j,1]-a; den=r[:,0]*b[:,1]-r[:,1]*b[:,0]; w=a-p
        with np.errstate(all='ignore'): t=(w[:,0]*b[:,1]-w[:,1]*b[:,0])/den
        t=np.where(np.isfinite(t)&(t>.005),t,far)
        if facing is not None: u=np.stack([b[:,1],-b[:,0]],1)/np.maximum(1e-9,np.hypot(*b.T))[:,None]; t=np.where((u*facing[i]).sum(1)<-.5,t,far); np.minimum.at(out,i,t)
    return out
def segments(g,step=.2):
    """-> list per ring of (points n+1,2) densified, solid on the left"""
    out=[]
    for p in polys(g):
        p=shapely.geometry.polygon.orient(p,1)
        for r in [p.exterior,*p.interiors]:
            c=np.array(r.coords); o=[c[0]]
            for a,b in zip(c,c[1:]):
                n=max(1,math.ceil(np.hypot(*(b-a))/step)); o+= [a+(b-a)*k/n for k in range(1,n+1)]
            out.append(np.array(o))
    return out
def smooth(d,ln,span=.35):
    """a running mean round a closed ring, by length, of the median"""
    n=len(d); k=max(1,min(n//4,round(span/max(.02,ln.mean())))); ext=np.concatenate([d[-k:],d,d[:k]]); w=np.lib.stride_tricks.sliding_window_view(ext,2*k+1); return np.minimum(np.median(w,1),w.mean(1)+.02) if n>4 else d
class Way:
    def __init__(s,t):
        s.ae=s.as_=.1; s.share=.2; s.L=.5; s.Ls=.3; s.keep=.8; s.kf=.5; s.tp=0.; s.dot=1.; s.rails=1; s.hs=HALF; s.ol=0.; s.th=0.; s.tl=.4; s.og=1.; s.aw=0.; s.br=0.
        for kv in t.split(','):
            if '=' in kv: k,v=kv.split('='); setattr(s,{'as':'as_'}.get(k,k),float(v))
def moved(i,g,ang,parts,W,sat=None,lined=False):
    """the region of part i (rows at angle ang) as the needle shall sew it"""
    later=[p for j,p in parts if j>i and p.intersects(g)]; other=[(j,p) for j,p in parts if j!=i and p.distance(g)<1.6]
    hid=unary_union(later).buffer(.02) if later else None; early=unary_union([p for j,p in other if j<i]) if any(j<i for j,_ in other) else None
    allr=[g,*[p for _,p in other]]; segs=np.concatenate([np.stack([r[:-1],r[1:]],1) for h in allr for r in segments(h,5)]); tree=STRtree(shapely.linestrings(segs))
    own=np.concatenate([np.stack([r[:-1],r[1:]],1) for r in segments(g,5)]); otree=STRtree(shapely.linestrings(own))
    cut=[];add=[]; stat=[]
    for r in segments(g):
        a,b=r[:-1],r[1:]; m=(a+b)/2; t=b-a; ln=np.hypot(*t.T); ok=ln>1e-9; a,b,m,t,ln=a[ok],b[ok],m[ok],t[ok]/ln[ok,None],ln[ok]
        n=np.stack([t[:,1],-t[:,0]],1)   # outward: solid lies left
        hidden=shapely.contains_xy(hid,m[:,0]+.04*n[:,0],m[:,1]+.04*n[:,1]) if hid is not None else np.zeros(len(m),bool)
        c,s_=math.cos(math.radians(20)),math.sin(math.radians(20)); inn=-n; w=np.full(len(m),9.)
        for dv in(inn,np.matmul(inn,np.array([[c,s_],[-s_,c]])),np.matmul(inn,np.array([[c,-s_],[s_,c]]))): w=np.minimum(w,rays(m,dv,6,otree,own,n))
        gap=rays(m,n,3,tree,segs,n); al=np.array([math.cos(math.radians(ang)),-math.sin(math.radians(ang))]); e=(np.matmul(n,al))**2; allow=W.ae*e+W.as_*(1-e)
        allow=allow+W.aw*np.clip((.9-w)/.3,0,1); touch=np.zeros(len(m),bool); under=np.zeros(len(m),bool)
        if early is not None:
            touch=shapely.contains_xy(early,m[:,0]+(TOUCH+.04)*n[:,0],m[:,1]+(TOUCH+.04)*n[:,1]); under=shapely.contains_xy(early,m[:,0]-.35*n[:,0],m[:,1]-.35*n[:,1])
        al2=np.where(touch,allow,np.minimum(allow,W.share*gap)); d=(HALF*e+W.hs*(1-e) if not lined else HALF)-al2                       # how far in the needle goes
        Lw=np.where(w<.45,np.minimum(w,.2),0.) if lined else W.L*e+W.Ls*(1-e); d=np.minimum(d,(w-Lw)/2)                                                                   # a thin stroke keeps its least width
        d=np.where(d>0,d*np.clip((w-W.tl)/(W.th-W.tl),0,1),d) if W.th else d        # the thinner a stroke, the less is taken off it: nothing at tl, all from th on
        d=np.maximum(d,-np.where(touch,.2,np.clip(W.share*gap-HALF,-HALF,.2)))                      # and then the gap beside it decides
        d=np.where(touch&~under,np.minimum(d,0),d)                                                  # nothing lies under it: no cloth may show
        d=smooth(d,ln)
        if hid is not None and W.keep:
            deep=shapely.distance(shapely.points(m),hid.boundary)      # how far under the shape on top it reaches today
            back=(HALF-W.ae)*W.kf; back=np.where(shapely.contains_xy(sat,m[:,0],m[:,1]),back+.2*W.kf,back) if sat is not None else back
            d=np.where(hidden,np.where(deep<W.keep,-back,0),d)
        else: d=np.where(hidden,0,d)
        stat.append((d,ln)); q=np.round(d/Q).astype(int)
        k=0
        while k<len(q):
            j=k
            while j+1<len(q) and q[j+1]==q[k]: j+=1
            if q[k]: (cut if q[k]>0 else add).append(LineString([a[k],*b[k:j+1]]).buffer(abs(q[k])*Q,cap_style='round',join_style='round' if q[k]>0 else 'mitre',mitre_limit=2))
            k=j+1
    if W.dot:   # a dot, less than W.dot across, stays as it is drawn: a needle's width off it and it sews nothing
        dots=[p for p in polys(g) if max(p.bounds[2]-p.bounds[0],p.bounds[3]-p.bounds[1])<W.dot]
    h=g
    if add: h=unary_union([h,*add])
    if cut: h=h.difference(unary_union(cut))
    if W.br:     # one piece as drawn stays one piece: the neck that the cut opened comes back
        for p in polys(g):
            q=[a for a in polys(h.intersection(p)) if a.area>.02]
            if len(q)>1:
                for n_ in polys(p.difference(h)):
                    t=[a for a in q if a.distance(n_)<1e-6]
                    if len(t)>1:
                        near=unary_union([t[i].buffer(.35).intersection(t[j].buffer(.35)) for i in range(len(t)) for j in range(i)]); h=unary_union([h,n_.intersection(near).buffer(.02)])
    h=h.simplify(.01).buffer(0); h=MultiPolygon([p for p in polys(h) if p.area>.02 or p.area>.3*g.area]) if polys(h) else g
    if W.dot and dots: h=unary_union([h,*[p.buffer(.05,join_style='mitre') for p in dots]])
    d=np.concatenate([s[0] for s in stat]); ln=np.concatenate([s[1] for s in stat]); return (h if not h.is_empty else g),float((d*ln).sum()/ln.sum())
def railed(rs,pull):
    """a frame's rails moved in by the negative pulls, instead of its stitches shortened: its corners keep their shape"""
    P=[Polygon(r).buffer(0) for r,_ in rs[:2]]; big=0 if P[0].area>P[1].area else 1; N=[None,None]
    N[big]=P[big].buffer(min(0,pull[big]),join_style='mitre',mitre_limit=8); N[1-big]=P[1-big].buffer(-min(0,pull[1-big]),join_style='mitre',mitre_limit=8).intersection(N[big].buffer(-.03,join_style='mitre',mitre_limit=8))
    out=[]
    for (r,_),n in zip(rs[:2],N):
        n=max(polys(n),key=lambda p:p.area,default=None)
        if n is None: return None
        l=LineString(n.exterior.coords); c=np.array(n.exterior.coords)[:-1]; a=lambda q:np.sum(q[:-1,0]*q[1:,1]-q[1:,0]*q[:-1,1])
        if a(np.vstack([c,c[:1]]))*a(r)<0: c=c[::-1]
        l=LineString(np.vstack([c,c[:1]])); t=l.project(Point(r[0])); st=np.array(l.interpolate(t).coords[0]); at=np.array([l.project(Point(q)) for q in c]); at[0]=0; c=np.vstack([st,c[at>t+1e-6],c[at<t-1e-6],st]); out.append(c)   # starts where the old rail started
    L=[LineString(o) for o in out]; keep=[]
    for g,_ in rs[2:]:
        v=g[-1]-g[0]; n=np.hypot(*v)
        if n<.6: continue
        l=LineString(g)
        if all(l.intersection(q).geom_type=='Point' for q in L): keep.append(g)
    if len(keep)<4: return None
    return ' '.join('M '+' L '.join(f'{x:.4f},{y:.4f}' for x,y in g) for g in [*out,*keep])
def change(x,W):
    els=[]; order=0
    for m in re.finditer(r'<path id="(e\d+)"[^>]*>',x):
        e=m[0]; dd=re.search(r' d="([^"]*)"',e)[1]; el=dict(m=m,e=e,d=dd,part='digitized_as="part"' in e or 'digitized_as' not in e,stroke='fill="none"' in e,satin='satin_column="true"' in e,i=order); order+=1
        g=lambda a:(re.search(a+r'="([^"]*)"',e) or [0,None])[1]; el['ang']=float(g('inkstitch:angle') or 0); el['pull']=g('pull_compensation_mm'); el['w']=float(g('stroke-width') or 0)
        if 'digitized_as="base"' in e: el['part']=False
        if el['part'] and not el['stroke']: el['g']=region(dd)
        elif el['part'] and el['satin']:
            R=[p for p,z in rings(dd)][:2]
            if len(R)==1:   # a column given by its middle line and its width
                c=LineString(np.vstack([R[0],R[0][:1]]) if rings(dd)[0][1] else R[0]); el['g']=c.buffer(el['w']/2,cap_style='flat',join_style='mitre',mitre_limit=4); shut=np.hypot(*(np.array(c.coords[0])-c.coords[-1]))<.05
                R=[np.array(max(getattr(o_:=c.parallel_offset(el['w']/2*(1-1e-6),s_,join_style=2),'geoms',[o_]),key=lambda v:v.length).coords) if not shut else np.array(q_.coords) for s_,q_ in (zip(('left','right'),(None,None)) if not shut else zip(('left','right'),(lambda b:[b.exterior,*b.interiors])(polys(el['g'])[0])[:2]))]
            el['rails']=R; ends=[np.hypot(*(p[0]-p[-1]))<.05 for p in R]
            if 'g' not in el: el['g']=Polygon(R[0]).buffer(0).symmetric_difference(Polygon(R[1]).buffer(0)) if all(ends) and min(map(len,R))>3 else Polygon(np.vstack([R[0],R[1][::-1]])).buffer(0)
        els.append(el)
    parts=[(e['i'],e['g']) for e in els if 'g' in e and not e['g'].is_empty]; new={}; rep=[]
    for k,e in enumerate(els):
        if not e['part']: continue
        s=e['e']
        if e['satin']:
            later=[p for j,p in parts if j>e['i']]; hid=unary_union(later) if later else Polygon(); old=[float(v) for v in e['pull'].split()]; old=old*2 if len(old)==1 else old
            pull=[]
            if len(rings(e['d']))==1 and old[0]!=old[1] and not hid.is_empty:   # which side of its middle line lies under the next shape: the one with the longer reach
                near=[hid.buffer(.05).intersection(LineString(r)).length/max(.1,LineString(r).length) for r in e['rails']]
                if (near[0]>near[1])!=(old[0]>old[1]): e['rails']=e['rails'][::-1]
            for side,o in((0,old[0]),(1,old[1])):
                l,far=LineString(e['rails'][side]),LineString(e['rails'][1-side]); ps=np.array([l.interpolate(t).coords[0] for t in np.arange(.5,max(.6,l.length),1.)]); q=np.array([far.interpolate(far.project(Point(p))).coords[0] for p in ps]); v=ps-q; v/=np.maximum(1e-9,np.hypot(*v.T))[:,None]
                h=np.mean(shapely.contains_xy(hid.buffer(.05),*(ps+.12*v).T)) if not hid.is_empty else 0; fit=max(0,o-.2) if o>.25 and h<=.5 else 0
                own=min(.2,o) if h<=.5 else 0                                  # today's own margin; a frame's fit past it stays
                pull.append(o+(HALF+.2-W.ae)*W.kf if h>.5 and W.keep else o if h>.5 else max((W.L+.2-e['w'])/2,o-own+W.ae-HALF))
            if W.rails and len(rings(e['d']))>2 and min(pull)<0 and all(np.hypot(*(r[0]-r[-1]))<.05 for r in e['rails']):
                q=railed(rings(e['d']),pull)
                if q: s=s.replace(f' d="{e["d"]}"',f' d="{q}"'); pull=[max(0,v) for v in pull]
            ps=f'{pull[0]:.3f} {pull[1]:.3f}'; s=re.sub(r'pull_compensation_mm="[^"]*"',f'pull_compensation_mm="{ps}"',s); s=re.sub(r'point_taper_mm="[^"]*"',f'point_taper_mm="{W.tp:g}"',s) if min(pull)<0 else s; rep.append(('satin',e['w'],old,ps))
        elif not e['stroke'] and not e['g'].is_empty:
            lined=k+1<len(els) and els[k+1]['stroke'] and not els[k+1]['satin']
            bold=W.ol and not lined and 'expand_mm="0"' in s and e['g'].buffer(-W.ol/2).area>.02*e['g'].area and e['g'].buffer(-W.ol*.42).buffer(W.ol*.42+.1).area>.6*e['g'].area
            h,d=moved(e['i'],e['g'],e['ang'],parts,W,unary_union(q) if (q:=[f['g'] for f in els if f['satin'] and 'g' in f and f['i']>e['i']]) else None,lined or bold); e['new']=h; s=s.replace(f' d="{e["d"]}"',f' d="{dpath(h)}"'); s=re.sub(r'pull_compensation_mm="[^"]*"','pull_compensation_mm="0"',s); s=s if W.og else re.sub(r' inkstitch:open_gaps_mm="[^"]*"','',s)
            if bold:     # a bold letter gets its smooth edge back: a run along the moved edge, sewn right after its rows
                lab=(re.search(r'inkscape:label="([^"]*)"',s) or [0,'Edge'])[1]; col=re.search(r'fill="(#[0-9a-f]+)"',s)[1]; lk=' '.join(re.findall(r'inkstitch:lock_[a-z_]+="[^"]*"',s))
                nx=next((q for q in els[k+1:] if 'g' in q and not q['satin'] and not q['g'].is_empty),None)   # each ring starts where the needle leaves best: holes first, the rim last, ending nearest the next part
                to=nx and re.search(re.escape(re.search(r'id="(e\d+)"',nx['e'])[1])+r'-starting_point"[^>]* x="([^"]*)" y="([^"]*)"',x); to=Point(float(to[1]),float(to[2])) if to else nx and nx['g']
                def turned(r):
                    if nx is None: return r
                    l=LineString(r.coords); t=l.project(shapely.ops.nearest_points(l,to)[0]); c=np.array(r.coords)[:-1]; at=np.array([l.project(Point(q)) for q in c]); at[0]=0; p=np.array(l.interpolate(t).coords[0]); return LineString(np.vstack([p,c[at>t+1e-6],c[at<t-1e-6],p]))
                for z_,r in enumerate(turned(r) for p in polys(h) for r in [*p.interiors,p.exterior]):
                    if r.length<3: continue
                    c=np.array(LineString(r.coords).simplify(.02).coords); s+=f'<path id="e{9000+100*k+z_}" inkscape:label="{lab}" fill="none" stroke="{col}" stroke-width="0.4" stroke-linejoin="round" stroke-linecap="round" inkstitch:digitized_as="part" inkstitch:fill_underlay="false" {lk} inkstitch:running_stitch_tolerance_mm="0.1" d="M '+' L '.join(f'{x:.4f},{y:.4f}' for x,y in c)+'"/>'
            rep.append(('fill',round(e['g'].area,1),round(h.area,1),round(d,2)))
        elif e['stroke']:
            f=next((q for q in reversed(els[:k]) if 'new' in q),None)
            if f is None: continue
            ob=f['g'].boundary; nb=f['new'].boundary; dd=[]
            for p,z in rings(e['d']):
                if len(p)<2: dd.append((p,z)); continue
                l=LineString(np.vstack([p,p[:1]]) if z else p); c=np.array([l.interpolate(t).coords[0] for t in np.linspace(0,l.length,max(2,round(l.length/.25)+1))]); near=np.array([ob.distance(Point(q)) for q in c])
                c=np.array([nb.interpolate(nb.project(Point(q))).coords[0] if v<.03 else q for q,v in zip(c,near)]); c=c[:-1] if z else c; dd.append((np.array(LineString(c).simplify(.02).coords) if len(c)>2 else c,z))
            s=s.replace(f' d="{e["d"]}"',' d="'+' '.join('M '+' L '.join(f'{a:.4f},{b:.4f}' for a,b in p)+(' Z' if z else '') for p,z in dd)+'"'); rep.append(('line',e['w']))
        new[e['m'].start()]=(e['m'].end(),s)
    out=[];at=0
    for st in sorted(new): en,s=new[st]; out+=[x[at:st],s]; at=en
    return ''.join(out)+x[at:],rep
if __name__=='__main__':
    a=sys.argv[1:]; BIN=os.environ.get('BIN','stitch'); wt=os.environ.get('W','today')
    if a[0]!='plan' or wt=='today': sys.exit(subprocess.run([BIN,*a]).returncode)
    f=a[1]; rest=a[2:]; o=rest[rest.index('-o')+1]; rp=rest[rest.index('--report')+1] if '--report' in rest else None
    ex=[];k=0
    while k<len(rest):
        if rest[k] in('-o','--report','--preview'): k+=2
        else: ex.append(rest[k]); k+=1
    t=f'/tmp/edge{os.getpid()}.svg'; c=o[:-4]+'.expanded.svg'; cache=os.environ.get('EXP')
    if cache: os.makedirs(cache,exist_ok=True); c=f"{cache}/{re.sub(r'[^A-Za-z0-9]+','_','_'.join([f,*[q for q in ex if '/' not in q]]))[-110:]}.svg"
    if not cache or not os.path.exists(c):
        r=subprocess.run([BIN,'expand',f,*ex,'-o',c+f'.{os.getpid()}.svg'],capture_output=True,text=True)
        if r.returncode: sys.stderr.write(r.stderr); sys.exit(r.returncode)
        os.replace(c+f'.{os.getpid()}.svg',c)
    y,rep=change(open(c).read(),Way(wt)); open(t,'w').write(y)
    r=subprocess.run([BIN,'plan',t,'-o',o,*(['--report',rp] if rp else [])]); 
    if os.environ.get('KEEP'): os.replace(t,os.environ['KEEP'])
    else: os.remove(t)
    if not cache: os.remove(c)
    if os.environ.get('REP'): print(rep)
    sys.exit(r.returncode)
