"""Every satin of the design pictures that turns a corner, read from `stitch expand` (the parts as they are sewn).
python3 -I census.py BIN OUT.json"""
import glob, json, math, os, re, subprocess, sys
import xml.etree.ElementTree as ET
Q='/home/claude/work/notes/quality-loop-work/sets'; W='/home/claude/work/notes/border-corners-work'
INK='{http://inkstitch.org/namespace}'
def subpaths(d):
    out=[]; toks=re.findall(r'[MLCQZz]|-?[\d.]+(?:e-?\d+)?',d); i=0; cur=None; cmd=None
    while i<len(toks):
        if toks[i] in 'MLCQZz': cmd=toks[i]; i+=1
        if cmd in 'Zz':
            if cur: cur['closed']=True
            continue
        n={'M':2,'L':2,'C':6,'Q':4}[cmd]; v=[float(x) for x in toks[i:i+n]]; i+=n
        if cmd=='M': cur={'pts':[(v[0],v[1])],'closed':False,'curved':False}; out.append(cur); cmd='L'; continue
        if cmd=='L': cur['pts'].append((v[0],v[1])); continue
        p0=cur['pts'][-1]; c=[p0]+[(v[k],v[k+1]) for k in range(0,n,2)]; cur['curved']=True
        for s in range(1,17):
            q=c; t=s/16
            while len(q)>1: q=[(a[0]+(b[0]-a[0])*t,a[1]+(b[1]-a[1])*t) for a,b in zip(q,q[1:])]
            cur['pts'].append(q[0])
    return out
def clean(p,closed):
    q=[p[0]]
    for a in p[1:]:
        if math.dist(a,q[-1])>1e-4: q.append(a)
    if closed and len(q)>1 and math.dist(q[0],q[-1])<1e-4: q.pop()
    return q
def mid(rails):
    def at(p,n):
        L=[0]
        for a,b in zip(p,p[1:]): L.append(L[-1]+math.dist(a,b))
        o=[]; j=0
        for k in range(n+1):
            s=L[-1]*k/n
            while j<len(p)-2 and L[j+1]<s: j+=1
            t=(s-L[j])/max(1e-9,L[j+1]-L[j]); o.append((p[j][0]+(p[j+1][0]-p[j][0])*t,p[j][1]+(p[j+1][1]-p[j][1])*t))
        return o,L[-1]
    n=max(8,int(at(rails[0],1)[1]/0.25)); a,b=at(rails[0],n)[0],at(rails[1],n)[0]
    return [((p[0]+q[0])/2,(p[1]+q[1])/2) for p,q in zip(a,b)]
def corners(line,closed,width,least=30):
    """(point, turn over half a width each way, vertex turn, arms) at each local sharpest place"""
    p=line; n=len(p)
    if n<3: return []
    seg=[math.dist(p[k],p[(k+1)%n]) for k in range(n if closed else n-1)]; tot=sum(seg); S=[0]
    for s in seg: S.append(S[-1]+s)
    def pos(s):
        if closed: s%=tot
        s=max(0,min(tot,s)); lo,hi=0,len(seg)-1
        while lo<hi:
            m=(lo+hi)//2
            if S[m+1]<s: lo=m+1
            else: hi=m
        t=(s-S[lo])/max(seg[lo],1e-9); a,b=p[lo],p[(lo+1)%n]; return (a[0]+(b[0]-a[0])*t,a[1]+(b[1]-a[1])*t)
    def turn(a,b,c):
        u=math.atan2(b[1]-a[1],b[0]-a[0]); v=math.atan2(c[1]-b[1],c[0]-b[0]); d=math.degrees(v-u); return abs((d+180)%360-180)
    h=max(width/2,0.4); cand=[]
    for k in (range(n) if closed else range(1,n-1)):
        s=S[k]
        if not closed and (s<h or tot-s<h): continue
        w=turn(pos(s-h),p[k],pos(s+h)); v=turn(p[k-1],p[k],p[(k+1)%n])
        if w>=least: cand.append((w,v,s,p[k]))
    cand.sort(reverse=True); kept=[]
    for w,v,s,q in cand:
        if all(min(abs(s-o[2]),tot-abs(s-o[2]) if closed else 1e9)>width for o in kept): kept.append((w,v,s,q))
    return [dict(at=q,turn=round(w,1),vertex=round(v,1),s=s) for w,v,s,q in kept]
def main():
    b,out=sys.argv[1:3]; rows=[]; tag=os.path.basename(b); os.makedirs(f'{W}/exp/{tag}',exist_ok=True)
    for kind in ('logos','patches','text','images'):
        meta={m['name']:m for m in json.load(open(f'{Q}/{kind}/design/set.json'))}
        for name,m in meta.items():
            f=f'{Q}/{kind}/design/svg/{name}.svg'; o=f'{W}/exp/{tag}/{name}.svg'
            if m.get('typed'): rows.append(dict(kind=kind,name=name,typed=True)); continue
            if not os.path.exists(o):
                r=subprocess.run([b,'expand',f,'--auto',*(['--style','photo'] if kind=='images' else []),'-o',o],capture_output=True,text=True)
                if r.returncode: print(name,r.stderr[-300:]); continue
            row=dict(kind=kind,name=name,satins=0,corners=[])
            for e in ET.parse(o).getroot().iter('{http://www.w3.org/2000/svg}path'):
                if e.get(INK+'satin_column')!='true': continue
                row['satins']+=1; sp=subpaths(e.get('d')); w=float(e.get('stroke-width'))
                rails=len(sp)>1
                if rails:
                    two=sorted(sp,key=lambda q:-sum(math.dist(a,b) for a,b in zip(q['pts'],q['pts'][1:])))[:2]
                    line=mid([q['pts'] for q in two]); cl=False
                else: line=clean(sp[0]['pts'],sp[0]['closed']); cl=sp[0]['closed']
                for c in corners(line,cl,w):
                    row['corners'].append(dict(id=e.get('id'),label=e.get('{http://www.inkscape.org/namespaces/inkscape}label'),width=w,rails=rails,closed=cl,join=e.get('stroke-linejoin'),**c))
            rows.append(row); print(kind,name,row['satins'],len(row['corners']),sorted({(c['id'],round(c['width'],2),c['closed'],c['rails'],c['join'],round(c['turn'])) for c in row['corners']})[:6],flush=True)
    json.dump(rows,open(out,'w'))
if __name__=='__main__': main()
