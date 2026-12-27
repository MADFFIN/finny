"""El ajolote. Usa el cuerpo y las poses del panda con otra cabeza y otros colores.

Cambia los colores del módulo `panda`: no se puede cargar junto a `animals`."""
import math
import base,side,panda as o
from base import C,poly,m,outline,ell,low,over,note,zed,export

K=(58,18,44,255);PK=(255,176,196,255);PS=(232,132,164,255);BE=(255,232,232,255);BS=(246,204,212,255)
G=(226,62,116,255);GS=(168,34,90,255);GL=(255,122,160,255);CH=(255,128,150,255);EY=(40,16,40,255);WH=(255,255,255,255)
REC={o.K:K,o.B:PK,o.N:PS,o.W:BE,o.S:BS}
def rec(g): return {p:REC[c] for p,c in g.items()}
def put(c,s,col):
    for p in outline(s): c.g[p]=K
    for p in s: c.g[p]=col
def branch(x0,y0,x1,y1,w):
    s=set();n=30
    for i in range(n+1):
        t=i/n;cx=x0+(x1-x0)*t;cy=y0+(y1-y0)*t-1.6*t*(1-t)*2;r=w*(1-.35*t)
        s|={(x,y) for x in range(int(cx-r)-1,int(cx+r)+2) for y in range(int(cy-r)-1,int(cy+r)+2) if (x-cx)**2+(y-cy)**2<=r*r}
    return s
GILLS=[(15,13,7,3.6,1.7),(10,20,2.6,13.6,1.7),(11,27,3.2,24.6,1.6)]
FR=[(.45,-2.4),(.45,2.6),(.8,-2.3),(.8,2.4)]
def tail_shape(c):
    s={p for p in poly([(38,52),(45,50),(48,45),(48.5,39),(51.5,33.5),(54.5,40),(54.6,47),(51.5,54),(46,58),(40,58)]) if p[0]<55 and p[1]<59}
    put(c,s,PK);c.fill({p for p in s if (p[0]+1,p[1]) not in s or (p[0]+2,p[1]) not in s},G)
    c.fill({p for p in s if (p[0]+1,p[1]) not in s},GS)
WHI=o.W
for k in('TORSO','ARMS','FEET'): setattr(o,k,rec(getattr(o,k)))
base.K=o.K=K
o.B,o.N,o.S=PK,PS,BS
def gills(c,dx=0,dy=0,d=0):
    for side in(0,1):
        f=m if side else (lambda z:z); sx=-dx if side else dx
        for x0,y0,x1,y1,w in GILLS:
            X0,Y0,X1,Y1=x0+sx,y0+dy,max(x1+sx,2.6),y1+dy+d
            s=branch(X0,Y0,X1,Y1,w);L=((X1-X0)**2+(Y1-Y0)**2)**.5;ux,uy=(X1-X0)/L,(Y1-Y0)/L
            for t,k in FR:
                A,B=X0+(X1-X0)*t,Y0+(Y1-Y0)*t
                s|=branch(A,B,A-uy*k+ux*1.4,B+ux*k+uy*1.4+.4,.95)
            s={p for p in s if p[0]>=1 and p[1]>=1};core=branch(X0,Y0,X1-1.5*ux,Y1-1.5*uy,.6)
            lo={p for p in s if (p[0],p[1]+1) not in s}
            put(c,f(s),G);c.fill(f(lo),GS);c.fill(f(core&s),GL)
def head(c,dx=0,dy=0,eyes='open',mouth='w',flap=None):
    if eyes=='half' or isinstance(eyes,int):
        a,b=C(),C();head(a,dx,dy,'shut',mouth,flap);head(b,dx,dy,'open',mouth,flap)
        c.g.update(base.eyes_from(a,b,eyes,16,20,dx,dy,K));return
    gills(c,dx,dy,(4 if eyes=='sleep' else 0) if flap is None else flap)
    t=C(); h=ell(27.5,21.4,18.6,13.4,2.4);put(t,h,PK)
    t.fill({p for p in h if ((p[0]-27.5)/18.6)**2+((p[1]-19)/13.4)**2>1 and p[1]>20},PS)
    for f in(lambda z:z,m):
        t.fill(f(ell(13,26,2.6,1.3,2.6)),CH)
        if eyes in('open','left','right'): t.fill(f(ell(16.5,20.5,2.6,3.3,2.3)),EY)
        if eyes in('shut','sleep'): t.fill(f({(14,20),(15,21),(16,21),(17,21),(18,21),(19,20)}),EY)
        if eyes=='happy': t.fill(f({(14,21),(14,20),(15,19),(16,18),(17,18),(18,19),(19,20),(19,21)}),EY)
    if eyes in('open','left','right'):
        k={'left':-1,'right':1}.get(eyes,0)
        for x in(16,38): t.fill({(x+k,18),(x+k+1,18),(x+k,19),(x+k+1,19)},WH)
        t.fill({(17+k,22),(39+k,22)},GL)
    smile={(22,24),(23,25),(24,25),(25,26),(26,26),(27,26),(28,26),(29,26),(30,26),(31,25),(32,25),(33,24)}
    if mouth=='w': t.fill(smile,K)
    if mouth=='open':
        t.fill({(x,y) for x in range(23,33) for y in range(24,29) if y<27 or 22+(y-25)<x<33-(y-25)},K);t.fill({(x,27) for x in range(26,30)}|{(x,26) for x in range(25,31)},o.T)
    if mouth=='gulp':
        t.fill(ell(27.5,26.5,3.6,3.4,2.4),K);t.fill(ell(27.5,28,2.3,1.4),o.T)
    if mouth=='yawn':
        t.fill(ell(27.5,27.5,4.6,4.4,2.3),K);t.fill(ell(27.5,29.6,3,1.9),o.T)
    if mouth=='wavy': t.fill({(x,25+(x//2)%2) for x in range(23,33)},K)
    if mouth=='chew': t.fill({(x,26) for x in range(25,31)},K)
    if mouth=='small': t.fill({(26,26),(27,27),(28,27),(29,26)},K)
    if mouth=='tongue': t.fill(smile,K);t.fill({(30,27),(31,27),(30,28),(31,28)},(206,40,84,255))
    for (x,y),k in t.g.items(): c.g[(x+dx,y+dy)]=k
    base.mark(c,27,14,dx,dy)
o.head=head
def tail(c,w=0):
    # va detras: solo rellena lo que esta libre
    t=C();tail_shape(t)
    for (x,y),k in t.g.items():
        p=(x+(round(w*(58-y)/24) if w<0 else 0),y)
        if p not in c.g: c.g[p]=k
def fin(c,w=0,bottom=60):
    tail(c,w);o.holes(c)
    c.g={p:k for p,k in c.g.items() if 0<=p[0]<56 and 0<=p[1]<bottom};return c
def body(c): o.torso(c);o.feet(c)
def awake(e='open',d=0,w=0):
    c=C();c.g.update(o.TORSO);o.feet(c);o.rest(c,'L');o.rest(c,'R');head(c,0,0,e,'w',d);return fin(c,w)
def dance(dx,dy,L,R,tap,notes,d,w):
    global FL
    c=C();t=C();o.torso(t)
    for side,pose in(('L',L),('R',R)):
        if pose=='down': o.rest(t,side)
        else: o.arm(t,o.POSE[pose] if side=='L' else m(o.POSE[pose]))
    s=int(dx/2)
    for (x,y),k in t.g.items(): c.g[(x+s,y)]=k
    o.feet(c,tap);head(c,dx,dy,'happy','open',d);phones(c,dx,dy);fin(c,w)
    for n in notes:over(c,note(*n),WHI)  # por encima de las branquias
    return c
RE,CY=(214,48,56,255),(64,190,222,255)
def glasses(c,dy):
    fr=C()
    for x0,col,hi in((12,RE,(255,150,150,255)),(34,CY,(190,240,250,255))):
        box={(x,y) for x in range(x0,x0+10) for y in range(16,25)}
        edge={(x,y) for x,y in box if x in(x0,x0+9) or y in(16,24)}
        fr.fill(box-edge,col);fr.fill(edge,WHI);fr.fill({(x0+2,18),(x0+3,18),(x0+2,19)},hi)
        fr.fill(outline(box),K)
    fr.fill({(x,18) for x in range(22,34)}|{(x,19) for x in range(22,34)},WHI);fr.fill({(x,y) for x in range(22,34) for y in(17,20)},K)
    for (x,y),k in fr.g.items(): c.g[(x,y+dy)]=k
def watch(pose='hold',dy=0,mouth='w',less=0,d=0,w=0):
    c=C();body(c);o.moved(c,lambda t:o.bucket(t,less),4);o.arm(c,o.POSE['hold'])
    if pose=='hold':o.arm(c,m(o.POSE['hold']))
    head(c,0,dy,'open',mouth,d);glasses(c,dy)
    if pose=='eat':
        o.arm(c,m(o.POSE['eat']));c.part({(27,28),(28,28),(27,29),(28,29),(29,28)},o.YE);c.g[(28,28)]=WHI
    return fin(c,w)
def phones(c,dx,dy):
    r=c.el(27.5+dx,21.5+dy,20.6,16.6,0,2.2);i=c.el(27.5+dx,21.5+dy,18.8,14.6,0,2.2)
    c.part({p for p in r-i if p[1]<18+dy},o.VI)
    for f in(lambda z:z,lambda z:m(z,2*dx)):
        cup=c.part(f(c.el(8+dx,20.5+dy,2.6,4.4,0,2.5)),o.VI);low(c,cup,1,o.VS);c.fill(f({(7+dx,18+dy),(7+dx,19+dy)}),o.VL)
def game(dx=0,dy=0,l=0,r=0,eyes='open',tongue=False,music=False,notes=(),tilt=0,d=0,w=0):
    c=C();body(c);o.moved(c,lambda t:o.pad(t,tilt,0,l,r),4)
    for f,k in((lambda z:z,l),(m,r)):o.arm(c,{(x+tilt,y+k) for x,y in f(o.POSE['hold'])})
    head(c,dx,dy,eyes,'tongue' if tongue else 'w',d)
    for x,y in((15,14),(16,14),(17,15),(18,15),(19,16)):
        c.g[(x+dx,y+dy)]=K;c.g[(55-x+dx,y+dy)]=K
    if music:phones(c,dx,dy)
    for n in notes:over(c,note(*n),WHI)
    return fin(c,w)
o.phones,o.glasses=phones,lambda c,dy:glasses(c,dy-6)
def clip(c): c.g={p:k for p,k in c.g.items() if 0<=p[0]<56 and 0<=p[1]<60};return c
AW=[awake(),awake('shut',1),awake('open',0,-2),awake('left',-1,-2)]
def lying(eyes,mouth,up):
    c=o.lying(eyes,mouth,up)
    # restos del cuerpo que asoman entre las branquias
    for p,k in list(c.g.items()):
        if (p[0]<9 or p[0]>46) and p[1]<50 and k in(PK,PS,BE,BS): c.g[p]=GS
    return clip(c)
def sleep(up,z):
    c=lying('sleep','small',up)
    for t in z: over(c,t,WHI)
    return clip(c)
o.end=lambda c:fin(c,0,61)  # al patalear, el contorno de la pata baja una fila más antes de levantarlo
SL=[sleep(0,[zed(45,19,4)]),sleep(1,[zed(43,18,4),zed(48,9,6)])]
DA=[dance(-2,0,'down','up','L',[(49,-5)],-2,0),dance(0,1,'mid','mid',None,[(50,-5)],3,-2),dance(2,0,'up','down','R',[(2,-5)],-2,-4),dance(0,1,'mid','mid',None,[(1,-5)],3,-2),dance(0,-1,'up','up',None,[],-3,0),dance(0,1,'mid','mid',None,[(1,-5),(49,-5)],3,-2)]
WA=[watch(),watch('hold',1,'gulp',1,-2,-2),watch('eat',1,'w',1,1),watch('hold',0,'chew',1),watch('hold',1,'chew',1,1),watch('hold',0,'chew',1),watch('hold',1,'chew',1,1)]
GA=[game(),game(l=1),game(),game(r=1),game(tongue=True,w=-2),game(tongue=True,r=1,w=-2),game(-1,0,tongue=True,tilt=-1,d=-1,w=-2),game(1,0,tongue=True,tilt=1,d=-1),game(eyes='shut',d=1)]
GM=[game(-1,0,music=True,d=-2),game(0,1,l=1,music=True,notes=[(49,1)],d=3,w=-2),game(1,0,music=True,d=-2,w=-4),game(0,1,r=1,music=True,notes=[(1,1)],d=3,w=-2)]
def side_head(c):
    for x0,y0,x1,y1,w in((36,12,41,3.2,1.6),)+tuple(GILLS):
        L=math.hypot(x1-x0,y1-y0);ux,uy=(x1-x0)/L,(y1-y0)/L;s=branch(x0,y0,x1,y1,w)
        for t,k in FR: A,B=x0+(x1-x0)*t,y0+(y1-y0)*t;s|=branch(A,B,A-uy*k+ux*1.4,B+ux*k+uy*1.4+.4,.95)
        s={p for p in s if p[0]>=1 and p[1]>=1};put(c,s,G);c.fill({p for p in s if (p[0],p[1]+1) not in s},GS);c.fill(branch(x0,y0,x1-1.5*ux,y1-1.5*uy,.6)&s,GL)
    side.skull(c,ell(28.5,21.4,18.4,13.2,2.3),PK,PS);side.eye(c,38.5,20,2.5,3.3)
    c.fill({(46,23),(45,24),(44,25),(43,25),(42,25),(41,24)},K);c.fill(ell(35,26,2.6,1.4,2.6),CH)
def side_tail(c,wag):
    s={(55-x+(wag if y<44 else 0),y) for x,y in poly([(36,51),(45,50),(48,45),(48.5,39),(51.5,33.5),(54,40),(54,47),(51.5,54),(46,57),(36,57)])};s={p for p in s if p[0]>0}
    put(c,s,PK);c.fill({p for p in s if (p[0]-1,p[1]) not in s or (p[0]-2,p[1]) not in s},G);c.fill({p for p in s if (p[0]-1,p[1]) not in s},GS)
SIDE=dict(fur=PK,shade=PS,belly=BE,foot=PK,paw=PK,limb=PK,head=side_head,tail=side_tail)
if __name__=='__main__':
    i=C();head(i);ys=[y for _,y in i.g];ay=(56-(max(ys)-min(ys)+1))//2-min(ys)
    i.g={(x,y+ay):k for (x,y),k in i.g.items() if 0<=x<56};export('axolotl',[AW,SL,DA,WA,GA,GM]+o.reactions(o.react,lying,6)+o.idles(o.react,o.eating,base.shrimp)+o.transitions(o.step,-1)+[o.cheering(o.react),o.petted(o.react,6)]+side.both(SIDE,27,14)+[o.meal(o.react,o.eating,base.cake)],i,56)
