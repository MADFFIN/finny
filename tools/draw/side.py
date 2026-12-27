"""Las mascotas de perfil, para pasear. Se dibujan hacia la derecha; hacia la izquierda son su reflejo."""
import math
import base
from base import C,ell,low,m,outline,poly

WH=(255,255,255,255);INK=(20,16,28,255)
# por fotograma: cuánto está adelantado cada pie y cuánto lo levanta; el otro va cuatro por detrás
STEP=[(6,0),(3,0),(0,0),(-3,0),(-6,0),(-5,3),(0,4),(5,2)]
BOB=[1,0,-1,0]
def put(c,s,col):
    c.fill(outline(s),base.K);c.fill(s,col)
def limb(x0,y0,x1,y1,r):
    """Un palo redondeado entre dos puntos."""
    dx,dy=x1-x0,y1-y0;n=dx*dx+dy*dy;o=set()
    for y in range(20,62):
        for x in range(56):
            t=max(0,min(1,((x-x0)*dx+(y-y0)*dy)/n))
            if (x-x0-t*dx)**2+(y-y0-t*dy)**2<=r*r:o.add((x,y))
    return o
def leg(c,i,col,foot,dy):
    x,up=STEP[i%8];l=limb(25.5+x*.35,50+dy,24.5+x,54-up,4);f=ell(26.5+x,55.9-up,5.4,2.7,2.3)
    put(c,l|f,col);c.fill(f,foot);low(c,f,1,tuple(v*4//5 for v in foot[:3])+(255,))
def arm(c,i,col,paw,dy):
    a=math.radians(STEP[i%8][0]*-8);x,y=25.5+9*math.sin(a),37.5+dy+8.5*math.cos(a);l=limb(25.5,38+dy,x,y,3.5)
    put(c,l,col);c.fill({p for p in l if (p[0]-x)**2+(p[1]-y)**2<=12},paw)
def walk(look):
    """Los ocho fotogramas hacia la derecha: el dibujo y cuánto sube la cabeza en cada uno.

    `look` lleva los colores (`fur`, `shade`, `belly`, `foot`, `paw`, `limb`) y cómo pintar lo que cambia (`tail(c,wag)`, `torso(c,puntos)`, `head(c)`)."""
    frames=[];dark=lambda k:tuple(v*3//4 for v in k[:3])+(255,)
    for i in range(8):
        dy=BOB[i%4];c=C();look['tail'](c,(0,1,2,1,0,-1,-2,-1)[i])
        arm(c,i+4,dark(look['limb']),dark(look['paw']),dy);leg(c,i+4,dark(look['limb']),dark(look['foot']),dy)
        t=ell(26,43.6+dy,13,11,2.3);put(c,t,look['fur']);c.fill({(x,y+dy) for x,y in ell(33.5,45,6.8,8.8,2.2)}&t,look['belly']);c.fill({p for p in t if (p[0],p[1]+2) not in t},look['shade'])
        if 'torso' in look:look['torso'](c,t,dy)
        leg(c,i,look['limb'],look['foot'],dy);arm(c,i,look['limb'],look['paw'],dy)
        h=C();look['head'](h);c.g.update({(x,y+dy):k for (x,y),k in h.g.items()});frames.append((c,dy))
    return frames
def both(look,x,y):
    """Los paseos a la izquierda y a la derecha, con la cabeza marcada en `x`,`y` para el gorro."""
    out=([],[])
    for c,dy in walk(look):
        inside={(a,b):k for (a,b),k in c.g.items() if 0<=a<56 and b<60}
        for frames,flip in zip(out,(True,False)):
            f=C();f.g={(55-a if flip else a,b):tuple(k) for (a,b),k in inside.items()};base.mark(f,x,y,0,dy);frames.append(f)
    return list(out)
def skull(c,s,col,shade):
    put(c,s,col);c.fill({p for p in s if (p[0],p[1]+2) not in s},shade)
def eye(c,x,y,rx,ry,col=None):
    """El ojo que se ve, mirando hacia delante; con `col`, de color y con pupila."""
    e=ell(x,y,rx,ry,2.4)
    if col:c.fill(outline(e),base.K);c.fill(e,col);c.fill(ell(x+1,y,rx-1.2,ry-.6,2.4),INK)
    else:c.fill(e,INK)
    a,b=round(x),round(y-ry/2);c.fill({(a,b),(a+1,b),(a,b-1),(a+1,b-1)},WH)
