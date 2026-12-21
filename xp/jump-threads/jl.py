import sys; sys.path.insert(0,'/home/claude/work/notes/jump-threads-work')
import jumps
for f in sys.argv[1:]:
    a=jumps.decode(f); m=jumps.measure(a); print(f)
    for L,u,i,b in m['jumps']:
        j=i
        while a[j,2]==1: j+=1
        print(' blk',b,'from',a[i-1,:2].round(1),'to',a[j-1,:2].round(1),'len',L,'uncov',u)
