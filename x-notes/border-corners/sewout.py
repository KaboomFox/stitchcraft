"""A small file for a later sew-out: 2 round-join corners, 90 and 45 degrees, 3.5 mm wide, main on the left (1 mark) and the
switch on the right (2 marks). python3 -I sewout.py -> sewout/corners.pes, corners.png"""
import json,math,os,subprocess,sys
W='/home/claude/work/notes/border-corners-work'; sys.path[:0]=[W,'/home/claude/work/notes/gallery-work']; import bc,dstio
O=f'{W}/sewout'; R=[]; cells=[]
for T,L in((90,24),(45,19)):
    a=math.radians(180-T)/2; p=[(20-L*math.sin(a),6+L*math.cos(a)),(20,6),(20+L*math.sin(a),6+L*math.cos(a))]
    open(f'{O}/t{T}.svg','w').write('<svg xmlns="http://www.w3.org/2000/svg" width="40mm" height="40mm" viewBox="0 0 40 40"><path fill="none" stroke="#1e3a8a" stroke-width="3.5" stroke-linejoin="round" d="M'+' L'.join(f'{x:.3f},{y:.3f}' for x,y in p)+'"/></svg>')
    for w,b in(('main','main'),('switch','new')):
        b=bc.builds()[b]; f=f'{O}/t{T}-{w}'; bc.with_origin(f'{O}/t{T}.svg',f'{O}/o.svg'); rc,log=bc.run([b['bin'],'plan',f'{O}/o.svg','--auto','-o',f+'.pes'],b.get('env')); assert rc==0,log; bc.run([bc.READER,'convert',f+'.pes','-o',f+'.dst']); cells.append((T,w,dstio.read(f+'.dst')))
def place(recs,dx,dy): return [(x+dx,y+dy,k) for x,y,k in recs]
def mark(x,y,n):
    out=[]
    for i in range(n):
        q=[(x+30*i,y+20*j) for j in range(4)]; lock=[q[0],(q[0][0],q[0][1]+10),q[0]]; out+=[(*q[0],'j'),*[(*p,'s') for p in lock],*[(*p,'s') for p in q[1:]],*[(*p,'s') for p in q[::-1]],*[(*p,'s') for p in lock]]
    return out
for (T,w,r) in cells[:2]+cells[:1:-1]:
    if T==45: r=[(-x,y,k) for x,y,k in r]      # both cells of this row mirrored left to right, so that no jump crosses a cell
    s=[p for p in r if p[2]=='s']; x0=min(p[0] for p in s); y0=min(p[1] for p in s); x1=max(p[0] for p in s); y1=max(p[1] for p in s)
    cx=(0 if w=='main' else 480); cy=0 if T==90 else 290; dx=cx-(x0+x1)//2; dy=cy-y0; q=place(r,dx,dy); i=next(k for k,p in enumerate(q) if p[2]=='s'); print(T,w,'size mm',(x1-x0)/10,(y1-y0)/10,'stitches',len(s))
    R+=mark(cx-15 if w!='main' else cx,cy-100,1 if w=='main' else 2)+q
X=[p[0] for p in R]; Y=[p[1] for p in R]; mx,my=(min(X)+max(X))//2,(min(Y)+max(Y))//2; R=place(R,-mx,-my); dstio.write(f'{O}/corners.dst',R,'corners')
rc,log=bc.run([bc.READER,'convert',f'{O}/corners.dst','-o',f'{O}/corners.pes']); assert rc==0,log
bc.run([bc.MAINB,'preview',f'{O}/corners.pes','--style','realistic','--scale','12','-o',f'{O}/corners.png']); print(bc.run([bc.READER,'inspect',f'{O}/corners.pes'])[1][:900])
