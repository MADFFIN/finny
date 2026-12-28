"""Lienzo, formas y accesorios comunes a todos los personajes."""
import math,os,struct,zlib

CHARACTERS=os.path.join(os.path.dirname(__file__),'../../characters')
W_,H_=56,60  # donde se dibuja
TOP=8  # filas libres por encima, para saltar: el fotograma mide 56×68
# paleta del panda; cada personaje cambia lo que necesita
K=(3,3,6,255);N=(16,14,36,255);B=(48,42,50,255);W=(250,250,248,255);S=(196,194,212,255);P=(240,166,163,255);T=(240,120,130,255)
RD=(214,48,56,255);RS=(150,28,44,255);CY=(64,190,220,255);YE=(255,232,150,255);YS=(236,190,92,255)
VI=(132,98,236,255);VS=(92,62,182,255);VL=(176,150,255,255)

class C:
    def __init__(s): s.g={}
    def el(s,cx,cy,rx,ry,a=0,n=2):
        a=math.radians(a);o=set()
        for y in range(-10,H_+10):
            for x in range(-10,W_+10):
                dx,dy=x-cx,y-cy;u=dx*math.cos(a)+dy*math.sin(a);v=-dx*math.sin(a)+dy*math.cos(a)
                if abs(u/rx)**n+abs(v/ry)**n<=1:o.add((x,y))
        return o
    def fill(s,pts,c,clip=None):
        for p in pts:
            if clip is None or p in clip:s.g[p]=c
    def part(s,pts,c,shade=None,sc=None):
        """relleno con contorno negro y sombra abajo"""
        edge={(x+a,y+b) for x,y in pts for a,b in((1,0),(-1,0),(0,1),(0,-1))}-pts
        s.fill(edge,K);s.fill(pts,c)
        if shade: s.fill({p for p in pts if (p[0]+shade[0],p[1]+shade[1]) not in pts},sc)
        return pts
class Mark(tuple):
    """Un color que recuerda de qué punto de la cabeza salió."""
def mark(c,x,y,dx=0,dy=0):
    """Marca la cabeza, dibujada a `dx`,`dy` de su sitio, para saber dónde acaba y ponerle un gorro. Son varios puntos por si algo tapa uno."""
    for a,b in((0,0),(-3,1),(3,1),(-3,-1),(3,-1)):
        p=(x+a+dx,y+b+dy);c.g[p]=Mark(c.g[p]);c.g[p].home=(x+a,y+b)
def moved_head(f):
    """Cuánto se ha movido la cabeza en el fotograma terminado."""
    (at,)={(x-k.home[0],y-k.home[1]) for (x,y),k in f.g.items() if isinstance(k,Mark)};return at
def m(pts,dx=0): return {(55-x+dx,y) for x,y in pts}
def outline(s): return {(x+a,y+b) for x,y in s for a,b in((1,0),(-1,0),(0,1),(0,-1))}-s
def ell(cx,cy,rx,ry,e=2.3): return {(x,y) for x in range(56) for y in range(60) if abs((x-cx)/rx)**e+abs((y-cy)/ry)**e<=1}
def poly(pts):
    o=set()
    for y in range(-5,H_+5):
        for x in range(-5,W_+5):
            c=False;j=len(pts)-1
            for i in range(len(pts)):
                (xi,yi),(xj,yj)=pts[i],pts[j]
                if (yi>y)!=(yj>y) and x<(xj-xi)*(y-yi)/(yj-yi)+xi: c=not c
                j=i
            if c:o.add((x,y))
    return o
def low(c,pts,n,col,clip=None):
    c.fill({p for p in pts if any((p[0],p[1]+k) not in pts for k in range(1,n+1))},col,clip)
def over(c,pts,col):
    for x,y in pts:
        for a in(-1,0,1):
            for b in(-1,0,1):
                if (x+a,y+b) not in c.g:c.g[(x+a,y+b)]=K
    for p in pts:c.g[p]=col
def zed(x,y,n): return {(x+i,y) for i in range(n)}|{(x+i,y+n-1) for i in range(n)}|{(x+n-1-i,y+i) for i in range(n)}
def heart(x,y): return {(x+a,y+b) for b,q in enumerate(('.#.#.','#####','#####','.###.','..#..')) for a,k in enumerate(q) if k=='#'}
def star(x,y): return {(x+1,y),(x,y+1),(x+1,y+1),(x+2,y+1),(x+1,y+2)}
def spiral(turn):
    """Ojo mareado de 5×5; cada paso gira un cuarto de vuelta."""
    g=['.###.','#...#','#.#.#','#.##.','#....']
    for _ in range(turn%4): g=[''.join(q) for q in zip(*g[::-1])]
    return {(x,y) for y in range(5) for x in range(5) if g[y][x]=='#'}
def eyes_from(shut,opened,eyes,cx,cy,dx,dy,K,dark=False):
    """Ojos a medias (`half`) o mareados (un número) a partir de la cabeza con los ojos cerrados y abiertos."""
    if eyes=='half':
        g=dict(opened.g)
        for (x,y),k in shut.g.items():
            if y-dy<cy and y-dy>cy-7 and (x,y) in g: g[(x,y)]=k
        for x in range(cx-2,cx+4):
            for q in(x,55-x): g[(q+dx,cy+dy)]=K
        return g
    g=dict(shut.g);WH=(255,255,255,255)  # `dark`: en una cara blanca, espiral blanca sobre fondo oscuro
    for f in(lambda z:z,m):
        e=ell(cx+.5,cy+.5,3.5,3.6)
        for ps,k in((outline(e),K),(e,K if dark else WH),({(cx-2+x,cy-2+y) for x,y in spiral(eyes)},WH if dark else K)):
            for x,y in f(ps): g[(x+dx,y+dy)]=k
    return g
def note(x,y): return {(x+2,y+i) for i in range(6)}|{(x+3,y),(x+4,y+1),(x+3,y+1),(x+4,y+2)}|{(x,y+5),(x+1,y+5),(x,y+6),(x+1,y+6),(x+1,y+4),(x+2,y+6)}
def save(path,fr,w=W_,h=H_,top=0):
    raw=b'';h+=top
    for y in range(-top,h-top): raw+=b'\0'+b''.join(bytes(f.g.get((x,y)) or (0,0,0,0)) for f in fr for x in range(w))
    ch=lambda t,d:struct.pack('>I',len(d))+t+d+struct.pack('>I',zlib.crc32(t+d))
    open(path,'wb').write(b'\x89PNG\r\n\x1a\n'+ch(b'IHDR',struct.pack('>IIBBBBB',w*len(fr),h,8,6,0,0,0))+ch(b'IDAT',zlib.compress(raw,9))+ch(b'IEND',b''))
# accesorios
def bucket(c,less=0):
    b=c.part(poly([(20.5,41),(35,41),(33.4,54),(22,54)]),W)
    for x,y in b:
        if (x-20)//3%2==0: c.g[(x,y)]=RS if y>51 else RD
        elif y>51: c.g[(x,y)]=S
    pop=set()
    for cx,cy,r in((21.8,39.6,2.1),(25,38.2,2.4),(28.6,37.6+less,2.5),(32,38.6,2.3),(34,40,1.9)): pop|=c.el(cx,cy,r,r)
    pop={p for p in pop if p[1]<42}; c.part(pop,YE); low(c,pop,1,YS)
    for p in((24,38),(29,37+less),(32,39)): c.g[p]=W
def glasses(c,dy):
    for x0,col in((16,RD),(31,CY)):
        r={(x,y+dy) for x in range(x0,x0+9) for y in range(15,21)}-{(x0,15+dy),(x0+8,15+dy),(x0,20+dy),(x0+8,20+dy)}
        c.part(r,W); i={(x,y+dy) for x in range(x0+1,x0+8) for y in range(16,20)}; c.fill(i,col)
        c.fill({(x0+2,16+dy),(x0+3,16+dy),(x0+2,17+dy)},W)
    for x in range(25,31): c.g[(x,16+dy)]=W; c.g[(x,15+dy)]=K; c.g[(x,17+dy)]=S
    for x in(12,13,14,41,42,43): c.g[(x,16+dy)]=K
def pad(c,dx=0,dy=0,l=0,r=0):
    b=poly([(18,41),(22,39.6),(33,39.6),(37,41),(39.6,47),(38.6,50.4),(35.6,50.4),(32.6,47),(22.4,47),(19.4,50.4),(16.4,50.4),(15.4,47)])
    b={(x+dx,y+dy) for x,y in b}; c.part(b,VI); low(c,b,1,VS)
    g=lambda x,y,col:c.g.__setitem__((x+dx,y+dy),col)
    for x in range(23,33): g(x,40,VL)
    for x,y in((24,42+l),(23,43+l),(24,43+l),(25,43+l),(24,44+l)): g(x,y,W)         # cruceta
    for x,y,k in((31,42+r,RD),(32,43+r,YE),(30,43+r,CY),(31,44+r,(120,220,130,255))): g(x,y,k)
    for x in(27,28): g(x,43,W)
# comidas: `eaten` son las filas ya comidas, por arriba; `front`, lo que va por delante de las manos
def fish(c,eaten,dy,front=False):
    if front: return
    top=32+eaten+dy;body=c.el(27.5,40+dy,4,8.4,0,2.1)
    f=c.part({p for p in body|poly([(27.5,45+dy),(33,53+dy),(27.5,51+dy),(22,53+dy)]) if p[1]>=top},(112,170,214,255));low(c,f,1,(70,118,170,255))
    c.fill({p for p in f if p[0]<27 and p in body},(196,224,240,255))
    if eaten<3: c.g[(29,35+dy)]=(20,24,40,255)
    c.fill({(x,y) for x,y in f if y-dy in(39,42) and x>26},(70,118,170,255))
def melon(c,eaten,dy,front=False):
    if not front: return
    s=c.part({p for p in poly([(27.5,30+dy),(38,48+dy),(17,48+dy)]) if p[1]>=32+eaten+dy},(236,76,84,255))
    c.fill({p for p in s if p[1]>=44+dy},(246,240,220,255));c.fill({p for p in s if p[1]>=45+dy},(76,160,72,255));c.fill({p for p in s if p[1]>=47+dy},(48,116,52,255))
    c.fill({(27,37+dy),(30,40+dy),(25,41+dy),(28,42+dy),(32,42+dy),(22,42+dy)}&s,(50,20,30,255))
def drumstick(c,eaten,dy,front=False):
    if not front: return
    b=c.part({(x,y+dy) for x in range(26,30) for y in range(40,51)}|{(x,y+dy) for x in(23,24,25,26,29,30,31,32) for y in(49,50,51)}|{(x,52+dy) for x in(24,25,30,31)},(255,250,238,255));low(c,b,1,(206,190,170,255))
    t=c.part({p for p in c.el(27.5,37+dy,6.6,5.6,0,2.2)|poly([(22,38+dy),(33,38+dy),(29.6,45.6+dy),(25.4,45.6+dy)]) if p[1]>=32+eaten+dy},(164,84,42,255));low(c,t,2,(120,54,28,255))
    c.fill({(24,35+dy),(24,36+dy),(25,34+dy),(25,35+dy),(24,37+dy)}&t,(232,160,96,255))
def bone(c,eaten,dy,front=False):
    if not front: return
    ends={p for x in(24.6,30.4) for y in(34,50) for p in c.el(x,y+dy,2.7,2.7)}
    b=c.part({p for p in ends|{(x,y+dy) for x in range(25,31) for y in range(34,51)} if p[1]>=31+eaten+dy},(255,250,238,255));low(c,b,1,(206,190,170,255))
    c.fill({(x,y) for x,y in b if x>=30 and 37<=y-dy<=47},(226,212,194,255))
def cookie(c,eaten,dy,front=False):
    if front: return
    t=c.part({p for p in c.el(27.5,39.5+dy,7.4,7.4) if p[1]>=32+eaten+dy},(226,172,102,255));low(c,t,1,(182,124,64,255))
    c.fill({(x+a,y+b+dy) for x,y in((24,36),(29,35),(26,40),(30,41),(23,42)) for a in(0,1) for b in(0,1)}&t,(92,54,38,255))
def shrimp(c,eaten,dy,front=False):
    if front: return
    b=c.el(28,40.5+dy,6.6,8.8,0,2.1)-c.el(32,41+dy,4.2,4.8);t=c.part({p for p in b|poly([(28,46+dy),(35,45+dy),(36,51+dy),(30,50+dy)]) if p[1]>=32+eaten+dy},(255,136,72,255))
    low(c,t,1,(216,84,44,255));c.fill({p for p in t if (p[1]-dy)%4==1 and p[0]<30},(255,206,160,255))
    if eaten<3: c.g[(29,34+dy)]=(40,16,30,255)
def cake(c,eaten,dy,front=False):
    """La tarta de cumpleaños, en su plato y con la vela encendida hasta el primer bocado."""
    if not front: return
    plate={(x,51+dy) for x in range(17,39)}|{(x,52+dy) for x in range(20,36)};c.part(plate,W);low(c,plate,1,S)
    t=c.part({(x,y) for x in range(20,36) for y in range(42+eaten+dy,51+dy)}-{(20,42+dy),(35,42+dy)},(250,222,160,255));sugar=(255,140,176,255)
    c.fill({p for p in t if p[1]-dy==48},(255,250,240,255));c.fill({p for p in t if p[1]-dy==50},(222,176,108,255))
    c.fill({p for p in t if p[1]-dy<45 or p[1]-dy==45 and p[0]%4 in(0,1) or p[1]-dy==46 and p[0]%4==0},sugar)
    c.fill({(x,42+dy) for x in range(20,36)}&t,(255,196,214,255));c.fill({(x,43+dy) for x in(22,26,33)}&t,(84,206,232,255));c.fill({(x,44+dy) for x in(24,30)}&t,YE)
    if eaten: return
    c.part({(x,y+dy) for x in(27,28) for y in(39,40,41)},(120,200,240,255));c.g[(27,40+dy)]=W
    c.part({(27,37+dy),(28,37+dy),(28,36+dy)},(255,170,50,255));c.g[(27,37+dy)]=(255,240,150,255)
def export(folder,animations,icon,size,drop=1):
    """Guarda las animaciones, en este orden, el icono de la bandeja y dónde va el gorro en cada fotograma. `drop` lo baja."""
    d=f'{CHARACTERS}/{folder}';os.makedirs(d,exist_ok=True);heads='# Lo escribe tools/draw: cuánto se mueve el gorro en cada fotograma, a la derecha y hacia abajo.\n'
    for name,frames in zip(('awake','asleep','dancing','watching','gaming','gaming_music','happy','dizzy','dragged','landing','waking','looking','waving','stretching','hopping','eating','headphones','popcorn','controller','controller_music','cheering','petted','walk_left','walk_right','cake'),animations,strict=True):
        assert all(0<=x<W_ and -TOP<=y<H_ for f in frames for x,y in f.g),(folder,name,'se sale del fotograma')
        save(f'{d}/{name}.png',frames,top=TOP)
        heads+=f'{name} = {[[x,y+drop] for x,y in map(moved_head,frames)]}\n'
    open(f'{d}/heads.toml','w',encoding='utf-8',newline='\n').write(heads)
    assert all(0<=x<size and 0<=y<size for x,y in icon.g),(folder,'el icono se sale')
    save(f'{d}/icon.png',[icon],size,size)
def centered(c,size):
    xs=[x for x,_ in c.g];ys=[y for _,y in c.g];ax=(size-(max(xs)-min(xs)+1))//2-min(xs);ay=(size-(max(ys)-min(ys)+1))//2-min(ys)
    c.g={(x+ax,y+ay):k for (x,y),k in c.g.items()};return c
