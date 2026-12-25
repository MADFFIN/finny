"""El icono de la aplicación, la cabeza del panda sobre un fondo violeta, en `finny.ico`, y el dibujo del instalador."""
import os,struct
import panda
from base import C

SIZE=48
TOP,BOTTOM,EDGE,SHINE=(150,116,246),(112,78,214),(58,34,128),(184,158,255)
def art():
    def inside(x,y):
        # cuadrado con las esquinas redondeadas
        r=11;dx=max(r-x-.5,x+.5-(SIZE-r),0);dy=max(r-y-.5,y+.5-(SIZE-r),0);return dx*dx+dy*dy<=r*r
    g={}
    for y in range(SIZE):
        for x in range(SIZE):
            if not inside(x,y): continue
            border=not all(0<=a<SIZE and 0<=b<SIZE and inside(a,b) for a,b in((x-1,y),(x+1,y),(x,y-1),(x,y+1)))
            top=not border and not(y>1 and inside(x,y-2))
            g[x,y]=EDGE if border else SHINE if top else TOP if y<SIZE*.55 else BOTTOM
    head=C();panda.head(head)
    xs=[x for x,_ in head.g];ys=[y for _,y in head.g];dx=(SIZE-max(xs)-min(xs))//2;dy=(SIZE-max(ys)-min(ys))//2+1
    g.update({(x+dx,y+dy):k[:3] for (x,y),k in head.g.items()})
    return g
def resize(g,n):
    """Media por áreas: nítida en los múltiplos de 48 y suave en los tamaños pequeños."""
    k=SIZE/n;out=[]
    for y in range(n):
        for x in range(n):
            s=[0]*4
            for b in range(int(y*k),min(SIZE,int(-(-(y+1)*k//1)))):
                h=min(b+1,(y+1)*k)-max(b,y*k)
                for a in range(int(x*k),min(SIZE,int(-(-(x+1)*k//1)))):
                    w=h*(min(a+1,(x+1)*k)-max(a,x*k))
                    if w>0 and (a,b) in g:
                        for i in range(3): s[i]+=g[a,b][i]*w
                        s[3]+=w
            out.append(tuple(round(v/s[3]) for v in s[:3])+(round(255*s[3]/k/k),) if s[3] else (0,0,0,0))
    return out
def bitmap(px,n):
    # formato clásico de los .ico: BGRA de abajo arriba y una máscara, vacía porque ya hay transparencia
    rows=b''.join(bytes((b,g,r,a)) for y in reversed(range(n)) for r,g,b,a in px[y*n:(y+1)*n])
    mask=bytes((n+31)//32*4*n)
    return struct.pack('<IiiHHIIiiII',40,n,n*2,1,32,0,len(rows)+len(mask),0,0,0,0)+rows+mask
def side():
    """Lateral del instalador, de 164×314: el panda contento, a doble tamaño."""
    w,h=164,314;px=[[tuple(round(a+(b-a)*(y//8*8)/h) for a,b in zip(TOP,EDGE)) for x in range(w)] for y in range(h)]
    for (x,y),k in panda.reactions(panda.react,panda.lying)[0][2].g.items():
        for a in(0,1):
            for b in(0,1): px[150+y*2+b][26+x*2+a]=k[:3]
    rows=b''.join(b''.join(bytes(p[::-1]) for p in r) for r in reversed(px))  # 164×3 ya es múltiplo de 4
    return b'BM'+struct.pack('<IHHIIiiHHIIiiII',54+len(rows),0,0,54,40,w,h,1,24,0,len(rows),0,0,0,0)+rows
if __name__=='__main__':
    with open(os.path.join(os.path.dirname(__file__),'../../installer.bmp'),'wb') as f: f.write(side())
    g=art();sizes=(16,20,24,32,40,48,64,96,256);images=[bitmap(resize(g,n),n) for n in sizes]
    data=struct.pack('<HHH',0,1,len(sizes));offset=6+16*len(sizes)
    for n,image in zip(sizes,images): data+=struct.pack('<BBBBHHII',n%256,n%256,0,0,1,32,len(image),offset);offset+=len(image)
    with open(os.path.join(os.path.dirname(__file__),'../../finny.ico'),'wb') as f: f.write(data+b''.join(images))
