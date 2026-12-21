"""Close-ups of corners. python3 -I pics.py OUT.png STYLE WHO,WHO,... NAME:CORNER ... (CORNER an index, or 'fin')
Each row a corner, each column a build; realistic | thickness | simple by `stitch preview`, cut round the corner, the
drawn stroke's edge as a thin line."""
import json,os,subprocess,sys
import numpy as np
sys.path.insert(0,'/home/claude/work/notes/border-corners-work'); import bc
from PIL import Image,ImageDraw,ImageFont
W=bc.W; F=lambda k: ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',k)
def preview(name,who,style,scale):
    o=bc.sew(name,who,0); p=f'{W}/prev/{who}-{name}-{style}-{scale}.png'
    if not os.path.exists(p) or os.path.getmtime(p)<os.path.getmtime(o+'.pes'):
        r=subprocess.run([bc.MAINB,'preview',o+'.pes','--style',style,'--scale',str(scale),'-o',p],capture_output=True,text=True)
        if r.returncode: raise RuntimeError(r.stderr)
    im=Image.open(p).convert('RGB'); a,blk,st,size=bc.laid(name,who,0); s=a[a[:,2]==0][:,:2]
    lo,hi=s.min(0),s.max(0); m=np.array(im.size)/scale-(hi-lo); return im,lo-m/2,st
def crop(name,who,at,half,style='realistic',scale=30,px=300,line=True):
    im,org,st=preview(name,who,style,scale); c=(np.array(at)-org)*scale; h=half*scale
    out=Image.new('RGB',(int(2*h),int(2*h)),(255,255,255)); out.paste(im,(int(round(h-c[0])),int(round(h-c[1])))); out=out.resize((px,px),Image.LANCZOS)
    if line:
        d=ImageDraw.Draw(out); f=px/(2*half)
        for s in st:
            for g in getattr(bc.painted(s),'geoms',[bc.painted(s)]):
                for r in [g.exterior]+list(g.interiors): d.line([((x-at[0]+half)*f,(y-at[1]+half)*f) for x,y in r.coords],fill=(230,30,30),width=1)
    return out
def spot(name,which):
    if which=='fin': 
        r=json.load(open(f'{W}/rows/main/{name}.json')); return r['fin']['at'],r['width'],'start and end',None
    s=max(bc.strokes(name)[0],key=lambda s:s['width']); c=bc.corner_list(s)[int(which)]; return c['at'],s['width'],f"turn {c['turn']:.0f}, {s['join']}",int(which)
def sheet(out,style,whos,spots,px=300,cols=1,line=True,half=None):
    cells=[]
    for t in spots:
        name,which=t.split(':'); at,w,txt,i=spot(name,which); h=half or max(2.2*w,3.0); ims=[]
        for who in whos:
            im=crop(name,who,at,h,style,px=px,line=line); f=f'{W}/rows/{who}/{name}.json'; lab=who
            if os.path.exists(f):
                r=json.load(open(f))
                if i is not None and 'corners' in r: c=r['corners'][i]; lab=f"{who}  {c['thick']} fills, {c['holes']} holes, bare {c['bare']}"
                elif r.get('fin'): lab=f"{who}  {r['fin']['thick']} fills"
            b=Image.new('RGB',(px,px+18),'white'); b.paste(im,(0,18)); ImageDraw.Draw(b).text((2,2),lab,fill='black',font=F(12)); ims.append(b)
        c=Image.new('RGB',((px+6)*len(ims),px+38),'white'); ImageDraw.Draw(c).text((2,2),f'{name}  {w} mm, {txt}',fill='black',font=F(14))
        for k,b in enumerate(ims): c.paste(b,(k*(px+6),20))
        cells.append(c)
    rows=(len(cells)+cols-1)//cols; cw,ch=cells[0].width+14,cells[0].height+6; S=Image.new('RGB',(cw*cols,ch*rows),'white')
    for k,c in enumerate(cells): S.paste(c,(k%cols*cw,k//cols*ch))
    S.save(out)
if __name__=='__main__': sheet(sys.argv[1],sys.argv[2],sys.argv[3].split(','),sys.argv[4:],cols=2)
