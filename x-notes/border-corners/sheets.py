"""Whole design pictures, main | switch | C, realistic, 6 a sheet: python3 -I sheets.py OUT NAMES..."""
import sys;sys.path.insert(0,'/home/claude/work/notes/border-corners-work');import bc,pics
from PIL import Image,ImageDraw
out,names=sys.argv[1],sys.argv[2:]; cells=[]
for n in names:
    ims=[pics.preview(n,w,'realistic',8)[0] for w in ('main','switch','C')]; k=min(620/max(i.width for i in ims),1); ims=[i.resize((int(i.width*k),int(i.height*k)),Image.LANCZOS) for i in ims]
    H=max(i.height for i in ims); c=Image.new('RGB',(1890,H+24),'white'); d=ImageDraw.Draw(c)
    for j,(i,w) in enumerate(zip(ims,('main','switch','C'))): c.paste(i,(j*630,24)); d.text((j*630+4,3),f'{n}  {w}',fill='black',font=pics.F(15))
    cells.append(c)
S=Image.new('RGB',(1890,sum(c.height+8 for c in cells)),'white'); y=0
for c in cells: S.paste(c,(0,y)); y+=c.height+8
S.save(out); print(S.size)
