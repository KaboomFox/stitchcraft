import json,glob,statistics as S
R={w:{f.split('/')[-1][:-5]:json.load(open(f)) for f in glob.glob(f'rows/{w}/*.json')} for w in('main','switch','C')}
P=[(n,i) for n in R['main'] for i in range(len(R['main'][n]['corners']))]; g=lambda w,p,k:R[w][p[0]]['corners'][p[1]][k]
print('corners',len(P)); print('thickest: lower than main by over 0.3',sum(g('switch',p,'thick')<g('main',p,'thick')-.3 for p in P),'within 0.3',sum(abs(g('switch',p,'thick')-g('main',p,'thick'))<=.3 for p in P),'higher by over 0.3',len(h:=[p for p in P if g('switch',p,'thick')>g('main',p,'thick')+.3]))
print('  of those higher, over 3.25 fills:',[(p,g('main',p,'thick'),g('switch',p,'thick')) for p in h if g('switch',p,'thick')>3.25])
b=[(28,50),(50,70),(70,100),(100,128),(128,181)]; print('  by turn',{lo:sum(lo<=g('main',p,'turn')<hi for p in h) for lo,hi in b}, 'of',{lo:sum(lo<=g('main',p,'turn')<hi for p in P) for lo,hi in b})
print('thinner than C',sum(g('switch',p,'thick')<=g('C',p,'thick') for p in P)); 
for k in('bare','pbare'):
    print(k,'more than main by over 0.5 points',[(p,g('main',p,k),g('switch',p,k),g('C',p,k)) for p in P if g('switch',p,k)>g('main',p,k)+.5])
print('holes 15 or more: main',sum(g('main',p,'holes')>=15 for p in P),'switch',[(p,g('switch',p,'holes')) for p in P if g('switch',p,'holes')>=15],'C',sum(g('C',p,'holes')>=15 for p in P))
print('longest over main by 0.3',[(p,g('main',p,'longest'),g('switch',p,'longest')) for p in P if g('switch',p,'longest')>g('main',p,'longest')+.3])
j=[(n,R['main'][n]['jumps'],R['switch'][n]['jumps'],R['main'][n]['jump_sum'],R['switch'][n]['jump_sum']) for n in R['main'] if (R['main'][n]['jumps'],R['main'][n]['jump_sum'])!=(R['switch'][n]['jumps'],R['switch'][n]['jump_sum'])]; print('jumps changed',j)
o=sorted(P,key=lambda p:-g('switch',p,'thick')); seen=[];
for p in o:
    if p[0] not in [q[0] for q in seen]: seen.append(p)
print('worst10',' '.join(f'{n}:{i}' for n,i in seen[:10]))
