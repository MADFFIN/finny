"""Gorros y efectos de las fiestas, en `parties`. El programa los pone sobre cualquier personaje, siguiendo su `heads.toml`.

Cada fiesta lleva `hat.png`, `small_hat.png` (el del capibara, encima de la mandarina) y `effect.png`, lo que cae al hacerle clic:
un fotograma por cada uno de `cheering.png`."""
import os,random
from base import C,low,m,outline,save

PARTIES=os.path.join(os.path.dirname(__file__),'../../parties')
TOP=30  # filas por encima de la cabeza, donde caben el gorro y lo que cae: el dibujo mide 56×90
YE,YD=(255,214,84,255),(222,160,44,255);VI,VD=(132,98,236,255),(92,62,182,255);PK,PD=(255,112,160,255),(214,70,122,255)
CY,GR,W=(84,206,232,255),(120,220,130,255),(250,250,248,255)
def cone(c,top,rows,tip,grow,lean,stripe):
    """Cono ladeado con franjas; `lean` es lo que se tuerce por fila."""
    g={(x,top+i) for i in range(rows) for x in range(56) if abs(x-27.5-(rows-1-i)*lean)<=tip+i*grow}
    c.part(g,VI)
    for x,y in g:
        light=(x+y)%(stripe*2+1)<stripe;edge=(x+1,y) not in g or stripe==3 and (x+2,y) not in g
        c.g[(x,y)]=((YD if light else VD) if edge else (YE if light else VI))
def new_year():
    hat=C();cone(hat,-4,14,1,.46,.22,3)
    hat.part({(x,y) for x in range(20,36) for y in(9,10)}-{(20,9),(35,9)},PK);hat.fill({(x,10) for x in range(20,36)},PD)
    hat.part(hat.el(30.5,-6,2.4,2.4),PK);hat.g[(30,-7)]=W
    small=C();cone(small,-7,9,.7,.42,.2,2)
    small.part({(x,2) for x in range(23,33)},PK);small.part({(28,-8),(29,-8),(28,-9),(29,-9),(30,-9),(28,-10),(29,-10),(30,-10),(29,-11)},PK);small.g[(28,-10)]=W
    r=random.Random(11);bits=[(i*53%56+r.uniform(-1,1),r.uniform(-46,14),(YE,PK,CY,GR,VI,W)[i%6],i%3,r.uniform(6,8.5)) for i in range(46)]
    effect=[C()]
    for n in range(1,8):
        f=C();effect.append(f)
        for x,y,k,spin,fall in bits:
            x,y,turn=round(x+(n+spin)%2),round(y+fall*(n-1)),(n+spin)%3  # gira: tumbado, de cara y de pie
            f.fill({p for p in({(x,y),(x+1,y)},{(x,y),(x+1,y),(x,y+1),(x+1,y+1)},{(x,y),(x,y+1)})[turn] if 0<=p[0]<56 and -TOP<=p[1]<58},k)
    return hat,small,effect
K=(24,14,30,255)
def poly(pts):
    """Como la de `base`, pero sin cortar por arriba."""
    sides=list(zip(pts,pts[1:]+pts[:1]))
    return {(x,y) for y in range(-TOP,60) for x in range(56) if sum((b>y)!=(d>y) and x<(c-a)*(y-b)/(d-b)+a for (a,b),(c,d) in sides)%2}
def shape(rows,x,y):
    """Los puntos marcados con `#` en `rows`, con la esquina en `x`,`y`."""
    return {(x+a,y+b) for b,row in enumerate(rows) for a,q in enumerate(row) if q=='#'}
HEART=('.##.##.','#######','#######','.#####.','..###..','...#...');MINI=('#.#','###','.#.')
def rain(seed,count,wide,fall,draw):
    """Ocho fotogramas de `count` cosas de `wide` puntos de ancho que caen; `draw(c,x,y,i,n)` pinta la número `i` en el fotograma `n`."""
    r=random.Random(seed);things=[(min(1+i*(54-wide)/(count-1)+r.uniform(0,3),53-wide),r.uniform(-40,12),r.uniform(*fall)) for i in range(count)];frames=[C()]
    for n in range(1,8):
        f=C();frames.append(f)
        for i,(x,y,v) in enumerate(things):
            t=C();draw(t,round(x+((n+i)%4 in(1,2))),round(y+v*(n-1)),i,n)
            f.g.update({p:k for p,k in t.g.items() if 0<=p[0]<56 and -TOP<=p[1]<58})
    return frames
def piece(c,pts,col,edge=K):
    c.fill(outline(pts),edge);c.fill(pts,col)
# San Valentín: diadema con dos corazones
RO,RD,RL=(240,72,104,255),(186,38,78,255),(255,176,196,255)
def big_heart(c,x,y):
    h=shape(HEART,x,y);piece(c,h,RO);low(c,h,1,RD);c.fill({(x+1,y+1),(x+2,y+1),(x+1,y+2)},RL)
def valentine():
    hat=C();band={(x,y) for x in range(16,40) for y in(8,9) if (y==9 or 18<x<37)};piece(hat,band,RO);hat.fill({p for p in band if p[1]==9},RD)
    for x,s in((21,-1),(34,1)):
        for y in range(1,8): hat.g[(x+(s if y%2 else 0),y)]=RD
        big_heart(hat,x-3+s,-5)
    small=C()
    for y in range(-3,2): small.g[(28-(y%2),y)]=RD
    big_heart(small,25,-9)
    def draw(c,x,y,i,n):
        if i%3: piece(c,shape(MINI,x,y),(RO,RL)[i%2])
        else: piece(c,shape(('.#.#.','#####','#####','.###.','..#..'),x,y),RO);c.g[(x+1,y+1)]=RL
    return hat,small,rain(4,13,5,(5.5,8),draw)
# Pascua: orejas de conejo, una doblada
EW,ES,EP=(252,250,250,255),(208,202,222,255),(255,170,192,255)
def easter():
    hat=C();left=hat.el(21.5,0,3.6,9.6,-8,2.2);right=hat.el(33.5,2.5,3.6,7,8,2.2);tip=poly([(31.5,-3.5),(35,-5.5),(39.5,-3.5),(42.5,1.5),(41,3.8),(37.6,.8),(35,-.6)])
    for e,i in((left,hat.el(21.5,.6,1.6,7,-8,2.2)),(right,hat.el(33.3,4,1.6,4.6,8,2.2))): hat.part(e,EW);low(hat,e,1,ES);hat.fill(i,EP)
    hat.part(tip,EW);low(hat,tip,1,ES)
    band={(x,y) for x in range(17,39) for y in(9,10) if y==10 or 18<x<37};piece(hat,band,EP);hat.fill({p for p in band if p[1]==10},(224,120,152,255))
    small=C()
    for e,i in((small.el(25,-4,1.9,5.4,-8),small.el(25,-3.6,.6,3.4,-8)),(small.el(30.4,-4,1.9,5.4,8),small.el(30.4,-3.6,.6,3.4,8))): small.part(e,EW);small.fill(i,EP)
    COL=((126,206,232,255),(255,206,92,255),(255,140,176,255),(150,214,120,255),(184,150,246,255))
    def draw(c,x,y,i,n):
        egg=shape(('.##.','####','####','####','.##.'),x,y);piece(c,egg,COL[i%5]);c.fill({(x+a,y+2+(a+i)%2) for a in range(4)}&egg,EW)
    return hat,small,rain(9,11,4,(5.5,7.5),draw)
# Halloween: sombrero de bruja
HP,HD,HL,OR,OD,GO=(92,62,150,255),(62,40,108,255),(128,94,196,255),(255,146,48,255),(214,98,24,255),(255,224,110,255)
def halloween():
    hat=C();peak=poly([(18.5,8),(22,1),(25,-6),(29,-11.5),(34,-13.5),(40,-11.5),(42.5,-7.5),(41,-6.5),(37.5,-8.5),(34.5,-7.5),(33.6,-3),(35,3),(37,8)])
    hat.part(peak,HP);hat.fill({p for p in peak if (p[0]+1,p[1]) not in peak or (p[0]+2,p[1]) not in peak},HD);hat.fill({p for p in peak if (p[0]-1,p[1]) not in peak and p[1]>-7},HL)
    band={p for p in peak if 4<=p[1]<=6};hat.fill(band,OR);hat.fill({p for p in band if p[1]==6},OD)
    hat.fill({(x,y) for x in range(26,31) for y in range(3,8)},GO);hat.fill({(x,y) for x in(27,28,29) for y in(4,5,6)},HD)
    brim=hat.el(27.5,9,15.5,2.3,0,2.4);hat.part(brim,HP);low(hat,brim,1,HD);hat.fill({(x,8) for x in range(17,30)}&brim,HL)
    small=C();p=poly([(23.5,1),(26,-5),(29.5,-8.5),(33.5,-7.4),(31,-5),(32,1)]);small.part(p,HP);small.fill({q for q in p if (q[0]+1,q[1]) not in p},HD);small.fill({q for q in p if q[1]==-1},OR)
    b={(x,y) for x in range(20,36) for y in(1,2) if y==1 or 21<x<34};small.part(b,HP);small.fill({q for q in b if q[1]==2},HD)
    UP=('#.......#','##.#.#.##','#########','.#######.','...#.#...');DOWN=('...#.#...','.#######.','#########','##.###.##','#.......#')
    def draw(c,x,y,i,n):
        y=16-y;bat=shape(UP if (n+i)%2 else DOWN,x,y);piece(c,bat,HP,(30,18,48,255));c.fill({(x+3,y+2),(x+5,y+2)},GO)
    return hat,small,rain(6,10,9,(5,7.5),draw)
# Día de Muertos: corona de flores
LE,LD=(92,168,84,255),(58,118,60,255);PI,PID=(238,84,150,255),(178,46,108,255);AM,AMD=(255,198,56,255),(226,146,28,255)
def flower(c,x,y,r,col,dark,heart):
    f=c.el(x,y,r,r)-{(round(x-r),round(y-r))};c.part(f,col)
    c.fill({(a,b) for a,b in f if (a+b)%2 and (a-x)**2+(b-y)**2>1.6},dark);c.fill({(a,b) for a,b in f if (a-x)**2+(b-y)**2<=1.6},heart)
def dead():
    hat=C()
    for f in(lambda z:z,m): hat.part(f(poly([(9,12.5),(12,7.5),(17,6),(16,11)])),LE);hat.fill(f({(12,10),(13,9),(14,8)}),LD)
    flower(hat,16,8.5,3.1,AM,AMD,OD);flower(hat,39,8.5,3.1,AM,AMD,OD);flower(hat,21.5,6,3.4,PI,PID,GO);flower(hat,33.5,6,3.4,PI,PID,GO);flower(hat,27.5,4.6,4.2,OR,OD,GO)
    small=C();flower(small,23.6,.4,2.2,PI,PID,GO);flower(small,31.4,.4,2.2,PI,PID,GO);flower(small,27.5,-1,2.7,OR,OD,GO)
    def draw(c,x,y,i,n):
        petal=({(x,y),(x+1,y),(x+2,y),(x+1,y+1)},{(x,y),(x+1,y),(x+1,y+1),(x,y+1),(x,y+2)},{(x,y),(x+1,y+1),(x+1,y),(x+2,y+1)})[(n+i)%3];c.fill(petal,(OR,AM,OR,PI)[i%4]);c.g[max(petal)]=(OD,AMD,OD,PID)[i%4]
    return hat,small,rain(8,30,3,(4.5,7),draw)
# Navidad: gorro de Papá Noel
XR,XD,XL=(220,48,58,255),(160,26,46,255),(246,104,104,255)
def christmas():
    hat=C();bag=poly([(17.5,8),(20.5,1),(25,-4.5),(31.5,-6.5),(37.5,-4.5),(41.5,0),(43,4.5),(39.5,5),(37,2),(35.5,3),(37,8)])
    hat.part(bag,XR);low(hat,bag,1,XD);hat.fill({p for p in bag if (p[0]+1,p[1]) not in bag or (p[0]+2,p[1]) not in bag},XD);hat.fill({(23,-1),(24,-2),(25,-3),(26,-3),(22,1),(22,0)}&bag,XL);hat.fill({(33,0),(34,1),(34,2),(33,3)},XD)
    fur=hat.el(27.5,8.6,12,2.7,0,3);hat.part(fur,EW);low(hat,fur,1,ES);hat.fill({(20,8),(25,9),(30,8),(35,9)},ES)
    ball=hat.el(42,6.6,2.9,2.9);hat.part(ball,EW);low(hat,ball,1,ES)
    small=C();b=poly([(23.5,1),(25.5,-4),(29,-6.6),(33.5,-5),(35.6,-1.6),(33,-1.4),(31.8,-2.4),(32,1)]);small.part(b,XR);small.fill({p for p in b if (p[0]+1,p[1]) not in b},XD)
    f={(x,y) for x in range(21,34) for y in(0,1,2) if y==1 or 21<x<33};small.part(f,EW);low(small,f,1,ES);q=small.el(35,.4,1.6,1.6);small.part(q,EW)
    ICE=(170,206,240,255)
    def draw(c,x,y,i,n):
        if i%4==0: piece(c,shape(('.#.','###','.#.'),x,y),EW,ICE)
        else: c.fill({(x,y),(x+1,y),(x,y+1),(x+1,y+1)} if i%2 else {(x,y)},EW);c.g[(x+i%2,y+i%2)]=ICE if i%2 else EW
    return hat,small,rain(3,30,3,(3.5,5.5),draw)
# Cumpleaños: cucurucho azul con lunares, y confeti y globos que suben
BL,BD=(84,184,240,255),(44,128,204,255)
def birthday():
    hat=C();g=poly([(17.4,9),(26.6,-10),(28.4,-10),(37.6,9)]);hat.part(g,BL);hat.fill({p for p in g if (p[0]+1,p[1]) not in g or (p[0]+2,p[1]) not in g},BD)
    for x,y,k in((23,5,YE),(29,6,PK),(26,0,W),(30,-1,YE),(27,-5,PK),(33,3,W),(19,7,W)): hat.fill({(x,y),(x+1,y),(x,y+1),(x+1,y+1)}&g,k)
    frill={(x,y) for x in range(16,40) for y in(8,9,10) if y<10 or x%3};hat.part(frill,YE);low(hat,frill,1,YD)
    hat.part(hat.el(27.5,-11.5,2.9,2.9),PK);hat.fill({(26,-13),(27,-13),(26,-12)},(255,200,220,255));low(hat,hat.el(27.5,-11.5,2.9,2.9),1,PD)
    small=C();q=poly([(23.4,2),(27.2,-8),(28.8,-8),(32.6,2)]);small.part(q,BL);small.fill({p for p in q if (p[0]+1,p[1]) not in q},BD);small.fill({(26,-1),(29,-3)},YE);small.fill({(29,0),(27,-4)},W)
    small.part({(x,2) for x in range(23,33)},YE);small.part({(27,-9),(28,-9),(27,-10),(28,-10)},PK)
    paper=rain(5,26,2,(6,8.5),lambda c,x,y,i,n:c.fill(({(x,y),(x+1,y)},{(x,y),(x+1,y),(x,y+1),(x+1,y+1)},{(x,y),(x,y+1)})[(n+i)%3],(YE,PK,CY,GR,W)[i%5]))
    def balloon(c,x,y,i,n):
        y=14-y;b=shape(('.###.','#####','#####','#####','.###.','..#..'),x,y);k,d=((PK,PD),(BL,BD),(YE,YD),(GR,(70,170,90,255)))[i%4]
        piece(c,b,k);low(c,b,1,d);c.g[(x+1,y+1)]=W;c.fill({(x+2+(j+n)%2,y+7+j) for j in range(3)},W)
    for a,b in zip(paper,rain(12,5,6,(5,7),balloon)): a.g.update(b.g)
    return hat,small,paper
for name,party in dict(birthday=birthday,new_year=new_year,valentine=valentine,easter=easter,halloween=halloween,day_of_the_dead=dead,christmas=christmas).items():
    d=f'{PARTIES}/{name}';os.makedirs(d,exist_ok=True);hat,small,effect=party()
    assert all(0<=x<56 and -TOP<=y<60 for c in(hat,small,*effect) for x,y in c.g),(name,'se sale del dibujo')
    save(f'{d}/hat.png',[hat],top=TOP);save(f'{d}/small_hat.png',[small],top=TOP);save(f'{d}/effect.png',effect,top=TOP)
