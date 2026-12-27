"""El panda. Su mitad izquierda sale píxel a píxel de la imagen elegida como diseño."""
import side
from base import *

# K contorno, B pelo oscuro, N su sombra, W blanco, S su sombra, P mejillas
HALF="""
......KKKKKK.........
....KKBBBBBBKK...KKKK
...KBBBBBBBBBKKKKWWWW
..KKBBBBBBBBBKKWWWWWW
..KBBBBBBBBBKWWWWWWWW
..KNNBBBBBKKWWWWWWWWW
..KNNNNBBKWWWWWWWWWWW
..KNNNNNKWWWWWWWWWWWW
..KKNNNNKWWWWWWWWWWWW
...KKNNKWWWWWWWWWWWWW
....KKKKWWWWWWWWWWWWW
.....KSWWWWWWBBBWWWWW
.....KSWWWWBBBBBBBWWW
....KSWWWWBBBBBBBBWWW
....KWWWWWBBBKKWWBWSS
...KSWWWWBBBBKKWWBSWW
...KSWWWWBBBBKKKKWWWW
...KSWWWWBBBBKKKKWKKK
...KSWWWWBBBBBBWWWWKK
...KSSWPPPBBBBWWWWWWK
...KSSWPPPPPWWWWWKWWK
....KSSSPPPPWWWWWWKKW
....KKSSSWWWWWWWWWWWW
.....KKSSSSWWWWWWWWWW
......KKSSSSSWWWWWWWW
......KKKKSSSSSSWWWWW
.....KBBNKKKKSSSSSSSS
....KBBBBNNNNKKKKKKKK
...KBBBBBBBNNNNNNNNNN
..KBBBBBBBBBBBBNNNNNN
..KBBBBBBBKBBBBBBBBBB
.KBBBBBBBKKBBBBBBWWWW
.KBBBBBBBKBBBBWWWWWWW
KBBBBBBBBKBBBWWWWWWWW
KBBBBBBBKKBWWWWWWWWWW
KBBBBBBBKKSWWWWWWWWWW
KNBBBBBBKSWWWWWWWWWWW
KNNBBBBBKSWWWWWWWWWWW
.KNNNBNNKSWWWWWWWWWWW
.KNNNNNKKSSWWWWWWWWWW
..KNNNNKSSSWWWWWWWWWW
...KKKKSSSSSWWWWWWWWW
.....KKKSSSSSWWWWWWWW
.....KBBKKKSSSSWWWWWW
....KBBBBBBKKSSSSWWWW
....KBBBBBBBBKKSSSSSS
....KBNNNBBBBBKKSSSSS
....KNNNNNNBBNNKKKKKK
....KKNNNNNNBBNNKK...
.....KNNNNNNNBNNK....
.....KKNNNNNNNKKK....
......KKKKKKKKK......
""".split()
assert len(HALF)==52 and all(len(r)==21 for r in HALF),[ (i,len(r)) for i,r in enumerate(HALF) if len(r)!=21]
ROWS=[r+r[::-1] for r in HALF]
COL=dict(K=K,N=N,B=B,W=W,S=S,P=P)
OX,OY=7,8
def grab(f): return {(x+OX,y+OY):COL[c] for y,r in enumerate(ROWS) for x,c in enumerate(r) if c!='.' and f(min(x,41-x),y)}
HEAD=grab(lambda x,y:y<=24 or(y==25 and x>=6)or(y==26 and x>=9)or(y==27 and x>=13))
ARML=[5,4,3,2,2,1,1,0,0,0,0,0,1,1,2,3]
def in_arm(x,y): return 26<=y<=41 and x<=(9 if 31<=y<=35 else 8 if y in(30,36,37,38,39) else 7 if y>=40 else 7)
ARMS=grab(in_arm)
FOOT={42:7,43:9,44:12,45:14,46:15,47:16,48:17,49:16,50:16,51:16}
FEET=grab(lambda x,y:y>=43 and x<=FOOT[y] or y==42 and 5<=x<=7)
TORSO=grab(lambda x,y:y>=26 and not in_arm(x,y) and not(y>=43 and x<=FOOT[y]) and not(y==42 and x<=7))
ARM=[(15,34),(17.6,37),(16.6,41),(15,46),(13.6,49.2),(10,49.2),(8,46.5),(7.4,41.5),(9,38),(11.5,35.4)]
def turn(deg,k,ox=0,oy=0,fat=1.0):
    a=math.radians(deg);cx,cy=14.6,38;ux,uy=-.29,.957;o=[]
    for x,y in ARM:
        dx,dy=x-cx,y-cy;l=(dx*ux+dy*uy)*k;w=(-dx*uy+dy*ux)*fat
        dx,dy=l*ux-w*uy,l*uy+w*ux
        o.append((cx+ox+dx*math.cos(a)-dy*math.sin(a),cy+oy+dx*math.sin(a)+dy*math.cos(a)))
    return poly(o)
POSE={'mid':turn(38,.95,.5,.5),'up':turn(112,1.0,.5,.5),'hold':turn(-42,1.0,.5,0),'eat':turn(-120,.95,0,1),'wave':turn(80,1.0,.5,.5)}
def arm(c,p,n=2): c.part(p,B);low(c,p,n,N)
def torso(c):
    # lo que asoma del cuerpo cuando el brazo no lo tapa
    t=poly([(15,33.5),(40,33.5),(42,40),(42,51),(38,56),(17,56),(13,51),(13,40)])
    c.part(t,B); c.fill({p for p in t if p[1]<38 and abs(p[0]-27.5)<13-(p[1]-34)*2},N)
    c.fill({(x,y) for x in range(11,45) for y in range(49,53) if (x,y) in t},S)
    c.g.update(TORSO)
def feet(c,tap=None):
    for (x,y),col in FEET.items():
        up=(tap=='L' and x<28)or(tap=='R' and x>=28); c.g[(x,y-1 if up else y)]=col
def rest(c,side): c.g.update({p:k for p,k in ARMS.items() if (p[0]<28)==(side=='L')})
def head(c,dx=0,dy=0,eyes='open',mouth='w'):
    h=dict(HEAD)
    def e(col,*pts):
        for x,y in pts: h[(x+OX,y+OY)]=col; h[(41-x+OX,y+OY)]=col
    pupil=[(x,y) for x in range(13,17) for y in range(14,18)]
    if eyes!='open': e(B,*pupil)
    if eyes in('left','right'):
        for x0 in((12,24) if eyes=='left' else (14,26)):
            for x in range(4):
                for y in range(14,18): h[(x0+x+OX,y+OY)]=K
            for x in((0,1) if eyes=='left' else (2,3)):
                for y in(14,15): h[(x0+x+OX,y+OY)]=W
    if eyes=='shut': e(S,(12,15),(13,16),(14,16),(15,16),(16,15))
    if eyes=='sleep': e(S,(12,15),(13,16),(14,16),(15,16),(16,15))
    if eyes=='happy': e(W,(12,16),(13,15),(14,14),(15,15),(16,16))
    if eyes=='half': e(B,*[(x,y) for x in range(12,17) for y in(14,15)]); e(K,*[(x,y) for x in range(13,17) for y in(16,17)]); e(S,*[(x,15) for x in range(12,17)])
    if isinstance(eyes,int):  # mareado: espirales que giran un cuarto de vuelta por paso
        e(B,*[(x,y) for x in range(11,17) for y in range(13,18)]); e(W,*[(11+x,13+y) for x,y in spiral(eyes)])
    M=[(x,y) for x in range(16,21) for y in(20,21,22)]
    if mouth!='w': e(W,*M); e(K,(20,20))
    if mouth=='open': e(K,(18,20),(19,20),(18,21),(19,22),(20,23),(20,22));e(T,(19,21),(20,21),(20,22))
    if mouth=='chew': e(K,(18,21),(19,21),(20,21))
    if mouth=='gulp': e(K,*[(x,y) for x in(18,19,20) for y in(20,21,22,23)]);e(T,(19,22),(20,22),(20,21),(19,23),(20,23))
    if mouth=='small': e(W,(20,20),(20,19));e(K,(19,22),(20,22))
    if mouth=='yawn': e(K,*[(x,y) for x in(18,19,20) for y in range(20,25)],(17,21),(17,22),(17,23));e(T,(19,23),(20,23),(20,22),(19,24),(20,24),(18,23))
    if mouth=='wavy': e(W,(20,20));h.update({(x+OX,y+OY):K for x,y in((16,22),(17,21),(18,21),(19,22),(20,22),(21,21),(22,21),(23,22),(24,22),(25,21))})
    for (x,y),col in h.items(): c.g[(x+dx,y+dy)]=col
    mark(c,27,14,dx,dy)
def holes(c):
    for y in range(1,H_-1):
        for x in range(1,W_-1):
            if (x,y) not in c.g and all((x+a,y+b) in c.g for a,b in((1,0),(-1,0),(0,1),(0,-1))): c.g[(x,y)]=K
    return c
def awake(e): c=C();c.g.update(TORSO);feet(c);rest(c,'L');rest(c,'R');head(c,0,0,e);return c
def dance(dx,dy,L,R,tap=None,notes=()):
    c=C();t=C();torso(t)
    for side,pose in(('L',L),('R',R)):
        if pose=='down': rest(t,side)
        else: arm(t,POSE[pose] if side=='L' else m(POSE[pose]))
    s=int(dx/2)
    for (x,y),k in t.g.items(): c.g[(x+s,y)]=k
    feet(c,tap);head(c,dx,dy,'happy','open');phones(c,dx,dy)
    for n in notes:over(c,note(*n),W)
    return holes(c)
def moved(c,draw,dy):
    t=C();draw(t)
    for (x,y),k in t.g.items(): c.g[(x,y+dy)]=k
def watch(pose='hold',dy=0,mouth='w',less=0):
    c=C();torso(c);feet(c);moved(c,lambda t:bucket(t,less),4);arm(c,POSE['hold'])
    if pose=='hold':arm(c,m(POSE['hold']))
    head(c,0,dy,'open',mouth);moved(c,lambda t:glasses(t,dy),6)
    if pose=='eat':
        arm(c,m(POSE['eat']));k={(27,29),(28,29),(27,30),(28,30),(29,29)};c.part(k,YE);c.g[(28,29)]=W
    return holes(c)
def game(dx=0,dy=0,l=0,r=0,eyes='open',tongue=False,music=False,notes=(),tilt=0):
    c=C();torso(c);feet(c);moved(c,lambda t:pad(t,tilt,0,l,r),4)
    for f,k in((lambda z:z,l),(m,r)):arm(c,{(x+tilt,y+k) for x,y in f(POSE['hold'])})
    head(c,dx,dy,eyes)
    for x,y in((19,17),(20,17),(21,17),(22,18)):
        c.g[(x+dx,y+dy)]=K;c.g[(55-x+dx,y+dy)]=K
    if tongue:c.fill({(28+dx,30+dy),(29+dx,30+dy),(28+dx,31+dy),(29+dx,31+dy)},T)
    if music:phones(c,dx,dy)
    for n in notes:over(c,note(*n),W)
    return holes(c)
def phones(c,dx,dy):
    o=c.el(27.5+dx,22+dy,19.4,15.6,0,2.1);i=c.el(27.5+dx,22+dy,17.6,13.6,0,2.1)
    c.part({p for p in o-i if p[1]<20+dy},VI)
    for f in(lambda z:z,lambda z:m(z,2*dx)):
        cup=c.part(f(c.el(9.2+dx,23.5+dy,2.7,4.6,0,2.5)),VI);low(c,cup,1,VS);c.fill(f({(8+dx,21+dy),(8+dx,22+dy)}),VL)
def asleep(up,z):
    c=lying('sleep','small',up)
    for t in z:over(c,t,W)
    return c
def lying(eyes,mouth,up):
    c=C();b=c.part(c.el(27.5,51-up*.5,24.3,9.4,0,2.4),B);c.fill({p for p in b if p[1]>54},N)
    head(c,0,24-up,eyes,mouth)
    for f in(lambda t:t,m):
        w=c.part(f(c.el(12.5,56,6,2.6,0,2.4)),B);c.fill({p for p in w if p[1]>57},N)
    c.g={(x,y-LIFT):k for (x,y),k in c.g.items()}
    return c
LIFT=2
# reacciones
def finish(c,lift,hearts):
    c.g={(x,y-lift):k for (x,y),k in c.g.items() if 0<=x<W_ and y-lift<H_}
    for x,y in hearts: over(c,heart(x,y),T);c.g[(x+1,y+1)]=W
    return c
def react(lift=0,dx=0,dy=0,eyes='happy',mouth='open',L='down',R='down',kick=(0,0),hearts=()):
    """De frente: `lift` lo levanta entero y `dy` baja la cabeza, que es lo que lo aplasta."""
    c=C();t=C();torso(t)
    for side,pose in(('L',L),('R',R)):
        if pose=='down': rest(t,side)
        else: arm(t,POSE[pose] if side=='L' else m(POSE[pose]))
    s=int(dx/2)
    for (x,y),k in t.g.items(): c.g[(x+s,y)]=k
    for (x,y),k in FEET.items(): c.g[(x,y+kick[x>=28])]=k
    head(c,dx,dy,eyes,mouth);return finish(end(c),lift,hearts)
end=holes
def dizzy(react,i,up):
    a=2*math.pi*i/8;c=react(0,round(2*math.sin(a)),1,i,'wavy');f=C()
    for k in range(3):
        b=a+k*2*math.pi/3;x=round(26.5+20*math.cos(b));y=round(7-up+4.5*math.sin(b));t=C();over(t,star(x,y),YE)
        # la mitad de atrás de la órbita queda tapada por la cabeza
        f.g.update({p:q for p,q in t.g.items() if math.sin(b)>=0 or p not in c.g})
    c.g.update(f.g);return c
def happy(react,H):
    return [react(0,0,2,mouth='w'),react(4,0,-1,L='up',R='up',hearts=H((1,9))),react(6,L='up',R='up',hearts=H((1,6),(49,8))),react(2,L='mid',R='mid',hearts=H((1,4),(49,5))),
        react(0,0,2,L='mid',R='mid',hearts=H((2,2),(49,3))),react(3,0,-1,L='up',R='up',hearts=H((49,2))),react(0,0,1,L='mid',R='mid'),react()]
def cheering(react):
    """Contento sin corazones: en las fiestas cae otra cosa."""
    return happy(react,lambda *q:())
def petted(react,up=0):
    """Con los ojos cerrados, a gusto, se mece hacia un lado y otro. Se repite mientras lo acarician."""
    f=lambda dx,dy,*hearts:react(0,dx,dy,'shut','w',hearts=[(x,y-up) for x,y in hearts])
    return [f(0,1),f(-1,2,(49,9)),f(-2,2,(49,7)),f(-1,2,(49,5)),f(0,1,(49,3)),f(1,2,(1,9)),f(2,2,(1,7)),f(1,2,(1,5))]
def reactions(react,lying,up=0):
    """Contento, mareado, arrastrado, aterrizaje y despertar. `up` sube corazones y estrellas si tiene orejas altas."""
    H=lambda *q:[(x,y-up) for x,y in q]
    return [
        happy(react,H),
        [dizzy(react,i,up) for i in range(8)],
        [react(3,-1,0,'open','gulp','up','up',(1,-2)),react(3,0,0,'open','gulp','mid','up'),react(3,1,0,'open','gulp','up','up',(-2,1)),react(3,0,0,'open','gulp','up','mid')],
        [react(0,0,4,'shut','small','mid','mid'),react(0,0,2,'shut','w','mid','mid'),react(0,0,-1,'open','w'),react(0,0,0,'open','w')],
        [lying('half','small',0),lying('sleep','small',0),lying('half','small',1),react(0,0,3,'half','w'),react(0,0,1,'shut','yawn','mid','mid'),react(0,0,-1,'shut','yawn','up','up'),
         react(0,1,-1,'shut','yawn','up','up'),react(0,0,1,'happy','w','mid','mid'),react(0,0,0,'shut','w')]]
def bamboo(c,eaten,dy,front=False):
    """Caña que sujeta con las dos manos; `eaten` son las filas que ya se ha comido y `front`, lo que va por delante de las manos."""
    g,d,l=(126,190,74,255),(78,140,52,255),(176,222,112,255);top=32+eaten+dy
    if front:
        leaf=poly([(29.5,43+dy),(32,38.5+dy),(38.5,36.5+dy),(36.4,41.4+dy),(31,44+dy)]);c.part(leaf,g);low(c,leaf,1,d);return
    b=c.part({(x,y) for x in range(26,30) for y in range(top,53+dy)},g)
    for x,y in b:
        if x==26: c.g[(x,y)]=l
        if x==29 or (y-dy)%6==2: c.g[(x,y)]=d
def eating(food,eaten,dy=0,up=0,eyes='open',mouth='w'):
    c=C();torso(c);feet(c);head(c,0,dy,eyes,mouth);food(c,eaten,-up)
    for f in(lambda z:z,m): arm(c,f({(x+2,y-up) for x,y in POSE['hold']}))
    food(c,eaten,-up,True);return finish(end(c),0,())
def meal(react,eating,food):
    e=lambda *a,**k:eating(food,*a,**k)
    return [e(0),e(0,1,1,mouth='gulp'),e(3,0,0,mouth='chew'),e(3,1,0,'shut','chew'),e(3,0,0,mouth='chew'),e(3,2,2,mouth='gulp'),e(7,0,0,mouth='chew'),e(7,1,0,'shut','chew'),e(7,0,0,mouth='chew'),react(0,0,0,'happy','open')]
def idles(react,eating,food):
    """Lo que hace solo: mirar a los lados, saludar, estirarse, un saltito y comer."""
    return [
        [react(0,-1,0,'left','w'),react(0,0,0,'shut','w'),react(0,1,0,'right','w'),react(0,0,0,'shut','w')],
        [react(0,0,0,'open','w',R='mid'),react(0,1,0,R='up'),react(0,1,0,R='wave'),react(0,1,0,R='up'),react(0,1,0,R='wave'),react(0,1,0,R='up'),react(0,0,0,'open','w',R='mid')],
        [react(0,0,1,'half','w','mid','mid'),react(0,0,-1,'shut','yawn','up','up'),react(0,-2,-1,'shut','yawn','up','up'),react(0,2,-1,'shut','yawn','up','up'),react(0,0,1,'shut','w','mid','mid'),react(0,0,0,'happy','w')],
        [react(0,0,2,'open','w'),react(4,0,-1,'open','open','mid','mid'),react(6,0,0,'open','open','up','up'),react(3,0,0,'open','open','mid','mid'),react(0,0,2,'shut','w','mid','mid'),react(0,0,0,'open','w')],
        meal(react,eating,food)]
# sacar las cosas antes de usarlas; para guardarlas, la app lo hace al revés
def item(kind,dx,dy):
    t=C();{'phones':lambda:phones(t,0,0),'bucket':lambda:bucket(t),'glasses':lambda:glasses(t,6),'pad':lambda:pad(t)}[kind]()
    return {(x+dx,y+dy):k for (x,y),k in t.g.items()}
def behind(c,g):
    """Pone `g` por detrás de lo dibujado y recorta lo que se sale."""
    c.g={p:k for p,k in {**g,**c.g}.items() if 0<=p[0]<W_ and -TOP<=p[1]<H_};return c
def step(dx=0,dy=0,eyes='open',mouth='w',L='down',R='down',back=None,front=None,phones=None,glasses=None,lift=0):
    """`back` va detrás del cuerpo y `front`, en la barriga. Los audífonos y las gafas dicen lo que les falta para llegar a su sitio."""
    c=C();torso(c);feet(c)
    if front:c.g.update(item(*front))
    for side,pose in(('L',L),('R',R)):
        if pose=='down':rest(c,side)
        elif pose!='eat':arm(c,{(x,y-lift) for x,y in(POSE[pose] if side=='L' else m(POSE[pose]))})
    head(c,dx,dy,eyes,mouth)
    if phones is not None:c.g.update(item('phones',dx,dy+phones))
    if R=='eat':arm(c,m(POSE['eat']))
    if glasses is not None:c.g.update(item('glasses',0,dy+glasses))
    return behind(end(c),item(*back) if back else {})
def transitions(step,side=1):
    """Audífonos, palomitas, mando y mando con los audífonos puestos. `side` es por donde saca las palomitas: 1, derecha."""
    look,near=('right','R') if side>0 else ('left','L');F={'L':'hold','R':'hold'};pop=dict(front=('bucket',0,4))
    def pad(on): return [step(0,3,'shut',phones=on),step(0,1,'left','w','mid','mid',back=('pad',0,-38),phones=on),step(0,0,'open','open','up','up',back=('pad',0,-45),phones=on),
        step(0,1,'happy',**F,front=('pad',0,-2),lift=5,phones=on),step(0,3,'shut',**F,front=('pad',0,4),phones=on),step(0,0,'happy',**F,front=('pad',0,4),phones=on)]
    return [
        [step(0,3,'shut'),step(0,1,'left','w','mid','mid',back=('phones',0,-5)),step(0,0,'open','open','up','up',back=('phones',0,-12)),step(0,1,'shut','w','up','up',phones=-6),step(0,3,'shut','w','up','up',phones=0),step(0,0,'happy','w','mid','mid',phones=0)],
        [step(side,1,look,**{near:'mid'}),step(side,2,look,**{near:'mid'},back=('bucket',14*side,3)),step(side,0,look,'open',**{near:'mid'},back=('bucket',19*side,-1)),
         step(0,2,'happy',**F,**pop),step(0,1,'open','w','hold','eat',glasses=10,**pop),step(0,-1,'shut','w','hold','eat',glasses=4,**pop),step(0,1,'open','w','hold','eat',glasses=0,**pop)],
        pad(None),pad(0)]
def side_head(c):
    for x,y in((12.5,11.5),(38,10.5)): c.part(c.el(x,y,5,5),B);c.fill(c.el(x+.5,y+1.5,2.4,2.4),N)
    side.skull(c,ell(27,21.5,17.6,12.6)|ell(41.5,26.5,5,4.4),W,S)
    c.fill(c.el(36,21,4.6,5.4,25),B);side.eye(c,37,20.5,2,2.6)
    c.fill({(44,24),(45,24),(46,24),(45,25),(46,25)},K);c.fill({(44,28),(43,29),(42,29),(41,28)},K);c.fill(c.el(32,28,2.8,1.8),P)
SIDE=dict(fur=W,shade=S,belly=W,foot=B,paw=B,limb=B,head=side_head,tail=lambda c,wag:c.part(c.el(15.5,50,3,3),B),torso=lambda c,t,dy:c.fill({p for p in t if p[1]<39+dy},B))
AW=[awake('open'),awake('shut'),awake('open'),awake('left')]
SL=[asleep(0,[zed(45,23,4)]),asleep(1,[zed(45,22,4),zed(49,13,6)])]
DA=[dance(-2,0,'down','up','L',[(49,3)]),dance(0,1,'mid','mid',None,[(50,1)]),dance(2,0,'up','down','R',[(2,3)]),dance(0,1,'mid','mid',None,[(1,1)]),dance(0,-1,'up','up',None,[(1,4),(49,4)]),dance(0,1,'mid','mid',None,[(1,2),(49,2)])]
WA=[watch(),watch('hold',1,'gulp',1),watch('eat',1,'w',1),watch('hold',0,'chew',1),watch('hold',1,'chew',1),watch('hold',0,'chew',1),watch('hold',1,'chew',1)]
GA=[game(),game(l=1),game(),game(r=1),game(tongue=True),game(tongue=True,r=1),game(-1,0,tongue=True,tilt=-1),game(1,0,tongue=True,tilt=1),game(eyes='shut')]
GM=[game(-1,0,music=True,notes=[(50,3)]),game(0,1,l=1,music=True,notes=[(50,1)]),game(1,0,music=True,notes=[(1,3)]),game(0,1,r=1,music=True,notes=[(1,1)])]
if __name__=='__main__':
    i=C();head(i);export('panda',[AW,SL,DA,WA,GA,GM]+reactions(react,lying)+idles(react,eating,bamboo)+transitions(step)+[cheering(react),petted(react)]+side.both(SIDE,27,14)+[meal(react,eating,cake)],centered(i,40),40,0)
