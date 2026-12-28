"""El zorro, el mapache, el capibara y los gatos. Para otro pelaje, añade una entrada a `CATS` y a `FOLDERS`. Los perros están en `dogs.py`."""
import math
from functools import partial
import base,side,panda as o
from base import C,poly,m,outline,ell,low,over,note,zed,centered,export

WH=(255,255,255,255);ID=lambda z:z
CLS={o.K:'K',o.B:'B',o.N:'N',o.W:'W',o.S:'S'}
def h(s): return tuple(int(s[i:i+2],16) for i in(0,2,4))+(255,)
class Sp:
    # lo que solo cambian algunos: segundo ojo, patas, comida, y cómo pintar el cuerpo tumbado, el perfil y las colas
    eye2=foot=food=lie=marks=side=tail=lie_tail=side_tail=None;big_ears=dark_dizzy=False
def sp(**k):
    s=Sp();s.__dict__.update({a:(h(b) if isinstance(b,str) and len(b)==6 else b) for a,b in k.items()});return s
def put(c,s,col,K):
    for p in outline(s): c.g[p]=K
    for p in s: c.g[p]=col
# ---------- cabezas ----------
def face(c,s,H,sy=19):
    put(c,H,s.B,s.K)
    c.fill({p for p in H if (p[0],p[1]+2) not in H or (p[0],p[1]+3) not in H and abs(p[0]-27.5)>6},s.N)
def lum(k): return k[0]*.3+k[1]*.59+k[2]*.11
def line(c,s,pts):
    # trazo claro sobre pelo oscuro y oscuro sobre pelo claro
    for p in pts: c.g[p]=(200,194,214,255) if lum(c.g.get(p,WH))<95 else s.K
def closed(c,s,eyes,x0=15,y=22):
    n=6 if x0==15 else 5
    e={(x0,y-1),(x0+n,y-1)}|{(x,y) for x in range(x0+1,x0+n)} if eyes in('shut','sleep') else {(x0,y),(x0,y-1),(x0+1,y-2),(x0+n-1,y-2),(x0+n,y-1),(x0+n,y)}|{(x,y-3) for x in range(x0+2,x0+n-1)}
    for f in(ID,m): line(c,s,f(e))
def mouth_(c,s,M,mouth,y):
    if mouth in('w','tongue'): c.fill(M,s.mouth)
    if mouth=='tongue': c.fill({(30,y+3),(31,y+3),(30,y+4),(31,y+4)},(226,84,104,255))
    if mouth=='open':
        c.fill({(x,y+1) for x in range(24,32)}|{(x,y+2) for x in range(24,32)}|{(x,y+3) for x in range(25,31)}|{(x,y+4) for x in range(26,30)},s.K);c.fill({(x,y+3) for x in range(26,30)}|{(27,y+4),(28,y+4)},(236,110,122,255))
    if mouth=='gulp': c.fill(ell(27.5,y+2.5,3.4,2.9),s.K);c.fill(ell(27.5,y+4,2.2,1.2),(236,110,122,255))
    if mouth=='yawn': c.fill(ell(27.5,y+3,4.4,3.7),s.K);c.fill(ell(27.5,y+4.8,2.8,1.6),(236,110,122,255))
    if mouth=='wavy': c.fill({(x,y+1+(x//2)%2) for x in range(23,33)},s.mouth)
    if mouth=='chew': c.fill({(x,y+1) for x in range(25,31)},s.mouth)
    if mouth=='small': c.fill({(26,y+1),(27,y+2),(28,y+2),(29,y+1)},s.mouth)
def cat_eyes(c,s,eyes='open'):
    if eyes not in('open','left','right'): return closed(c,s,eyes)
    k={'left':-1,'right':1}.get(eyes,0)
    for f in(ID,m):
        e=ell(18.5,21.5,3.2,3.7,2.4);c.fill(f(outline(e)),s.ring);c.fill(f(e),s.eye2 if f is m and s.eye2 else s.eye)
    for x in(17+k,35+k): c.fill({(x+a,y) for a in range(4) for y in range(19,25)}-{(x,24),(x+3,24)},s.K);c.fill({(x,19),(x+1,19),(x,20),(x+1,20)},WH);c.fill({(x+2,23)},s.eye2 if x>28 and s.eye2 else s.eye)
def cat_head(c,s,eyes='open',mouth='w'):
    ear=poly([(9.5,17),(9.5,4.5),(11.5,3),(22,10.5),(20,17)])
    inn=poly([(12,15),(12,8),(18.5,12.5),(17,16)])
    H=ell(27.5,21.8,18.4,12.6,2.35)
    if s.big_ears: ear,inn,H=poly([(9,20),(5.5,4),(8,2.4),(23,11),(20,18)]),poly([(11.5,17),(8.8,7),(19,12.5),(17,16)]),ell(27.5,22,17,12.4,2.25)
    for f in(ID,m): put(c,f(ear),(s.ear2 if f is m and s.ear2 else s.ear),s.K);c.fill(f(inn),s.inn)
    face(c,s,H)
    if s.mask: s.mask(c,H)
    if s.muz: c.fill(ell(24.2,28.6,4.4,3.4)|ell(30.8,28.6,4.4,3.4),s.muz)
    cat_eyes(c,s,eyes)
    c.fill({(26,25),(27,25),(28,25),(29,25),(27,26),(28,26)},s.nose)
    M={(27,27),(28,27),(26,28),(29,28),(25,29),(24,29),(30,29),(31,29),(23,28),(32,28)};mouth_(c,s,M,mouth,27)
    for f in(ID,m): c.fill(f({(9,25),(10,25),(11,25),(12,26),(9,29),(10,29),(11,28),(12,28)}),s.whi)
def fox_head(c,s,eyes='open',mouth='w'):
    ear=poly([(9,18),(8.6,3),(10.5,1.2),(22.5,11),(20,18)]);inn=poly([(12,15),(11.6,7),(18.5,12.5),(17,16)])
    H=ell(27.5,21.6,18.8,12.4,2.1)|poly([(9,24),(6.6,27),(12,31),(20,34)])|m(poly([(9,24),(6.6,27),(12,31),(20,34)]))
    for f in(ID,m):
        put(c,f(ear),s.B,s.K);c.fill(f({p for p in ear if p[1]<8}),s.K2);c.fill(f(inn),s.inn)
    face(c,s,H)
    w={p for p in H if p[1]>=22 and abs(p[0]-27.5)>max(1.2,8.6-(p[1]-20)*1.15) and not(p[1]<26 and abs(p[0]-27.5)<14.5-(p[1]-22)*.3)}
    w|={p for p in H if p[1]>=29}
    c.fill(w,s.W);c.fill({p for p in w if (p[0],p[1]+2) not in H},s.S)
    for f in(ID,m):
        if eyes in('open','left','right'): c.fill(f(ell(18.5,21,2.3,3.1,2.4)),s.K);c.fill(f({(16,18),(15,19)}),s.K)
        c.fill(f({(13,16),(14,15),(15,15)}),s.W)
    k={'left':-1,'right':1}.get(eyes,0)
    if eyes in('open','left','right'):
        for x in(17+k,36+k): c.fill({(x,19),(x+1,19),(x,20),(x+1,20)},WH)
    else: closed(c,s,eyes,16)
    c.fill({(x,26) for x in range(25,31)}|{(x,27) for x in range(25,31)}|{(x,28) for x in range(26,30)},s.K);c.fill({(26,26)},(130,120,130,255))
    mouth_(c,s,{(27,29),(28,29),(26,30),(29,30),(25,31),(24,31),(30,31),(31,31),(23,30),(32,30)},mouth,28)
def coon_head(c,s,eyes='open',mouth='w'):
    ear=ell(13.5,10.5,4.9,5.6,2.2);inn=ell(13.9,11.2,2.7,3.4,2.2);ruff=poly([(9,24),(6.4,27.5),(12,31.5),(20,34)])
    H=ell(27.5,21.6,18.6,12.4,2.15)|ruff|m(ruff)
    for f in(ID,m): put(c,f(ear),s.W,s.K);c.fill(f(inn),s.K2)
    face(c,s,H)
    # antifaz oscuro con borde claro por arriba, franja en la frente y hocico claro
    c.fill({p for f in(ID,m) for p in f(poly([(8,25),(10.5,17),(15,13.5),(22,14.5),(26,19),(26,22),(20,29),(9,29.5)]))}&H,s.W)
    mask={p for f in(ID,m) for p in f(poly([(8,24),(12,18.5),(16,16),(22,16.8),(25.6,21),(24.6,24.6),(20,27),(14,28.6),(8,28)]))}&H
    c.fill(mask,s.M);c.fill({p for p in H if abs(p[0]-27.5)<1.6 and p[1]<21},s.M)
    c.fill(ell(27.5,28.4,6.8,4.4,2.3)&H,s.W);c.fill({p for p in H if p[1]>=30 and abs(p[0]-27.5)<17},s.W)
    c.fill({p for p in H if p[1]>=30 and abs(p[0]-27.5)<17 and (p[0],p[1]+2) not in H},s.S)
    k={'left':-1,'right':1}.get(eyes,0)
    if eyes in('open','left','right'):
        for f in(ID,m): c.fill(f(ell(18.5,21.5,2.7,3.3,2.4)),s.K)
        for x in(17+k,36+k): c.fill({(x,19),(x+1,19),(x,20),(x+1,20)},WH)
        for x in(20+k,37+k): c.g[(x,23)]=s.N
    else: closed(c,s,eyes,16)
    c.fill({(x,25) for x in range(26,30)}|{(x,26) for x in range(25,31)}|{(x,27) for x in range(26,30)},s.K);c.g[(26,26)]=(130,126,140,255)
    mouth_(c,s,{(27,28),(28,28),(26,29),(29,29),(25,30),(24,30),(30,30),(31,30),(23,29),(32,29)},mouth,27)
def capy_head(c,s,eyes='open',mouth='w',fruit=True):
    for f in(ID,m):
        e=ell(13.5,11.5,3.6,3.4);put(c,f(e),s.N,s.K);c.fill(f(ell(13.8,12.2,1.8,1.8)),s.K2)
    H=ell(27.5,22,17.4,12.8,3.4);face(c,s,H)
    mz=ell(27.5,28,12.6,6.6,2.9)&H;c.fill(mz,s.muz);c.fill({p for p in mz if (p[0],p[1]+1) not in mz},s.N)
    for f in(ID,m):
        if eyes in('shut','sleep'): c.fill(f({(x,21) for x in range(14,20)}|{(13,20),(20,20)}),s.K)
        else:
          c.fill(f({(x,y) for x in range(14,20) for y in range(19,23)}-{(14,19),(19,19),(14,22),(19,22)}),s.K)
          c.fill(f({(x,19) for x in range(14,20)}),s.lid);c.fill(f({(x,20) for x in range(14,20)}|{(13,21)}),s.K)
        c.fill(f(ell(23.6,25.4,1.5,1.2)),s.K);c.fill(f(ell(12.6,26,2,1.2)),s.P)
    if eyes not in('shut','sleep'):
        for x in((15,37) if eyes=='left' else (17,39) if eyes=='right' else (16,38)): c.g[(x,21)]=WH
    M=({(27,27),(28,27),(27,28),(28,28),(27,29),(28,29),(26,30),(29,30),(25,30),(30,30),(24,29),(31,29),(23,29),(32,29)});mouth_(c,s,M,mouth,27)
    if fruit: orange(c,s)
def orange(c,s):
    t=ell(27.5,5.6,5.2,3.9,2.2);put(c,t,h('ff9a2e'),s.K);c.fill({p for p in t if (p[0],p[1]+1) not in t or p[0]>31},h('e0701c'));c.fill({(24,4),(25,3),(24,5)},h('ffd08a'))
    c.fill({(27,1),(28,1),(29,0),(30,0),(31,1),(30,1),(29,1)},h('4fae4a'))
    base.mark(c,27,6)  # el capibara lleva el gorro en la mandarina
# ---------- pelajes ----------
def socks(col,y=43): return lambda part,p,z: col if part=='foot' or part=='arm' and p[1]>=y else None
FOX=sp(K='2a1210',K2='3a2020',B='ee7a30',N='c4561f',W='fff6ea',S='e6cfc0',inn='ffd9c0',pat=socks(h('3f2624')),head=fox_head)
CAP=sp(K='2c1a12',K2='6b4630',B='b67c4c',N='8c5a36',W='d3a06c',S='bd8855',muz='9c6840',lid='8c5a36',P='d98a6a',pat=lambda part,p,z:h('7a4e30') if part=='foot' and z=='N' else None,head=capy_head)
COON=sp(K='17141f',K2='4a4654',M='4b4656',B='8f919f',N='6c6e7e',W='f1f0f4',S='c9c8d4',pat=socks(h('47424f'),44),head=coon_head)
def tabby(col):
    def pat(part,p,z):
        x=min(p[0],55-p[0]);y=p[1]
        if part=='arm' and x<14 and (y+ (x//3))%5==0 and y<46: return col
        if part=='foot' and z=='B' and (x+y)%6==0: return col
    def mask(c,H):
        s=set()
        for f in(ID,m): s|=f({(x,y) for x,y0,y1 in((27,10,15),(23,10,14),(22,10,13)) for y in range(y0,y1)}|{(x,y) for y in(18,22) for x in range(9,13)}|{(13,19),(13,23)})
        c.fill(s&H,col)
    return dict(pat=pat,mask=mask)
def cat(**k):
    d=dict(paw=None,tcol=None,ear2=None,K='17131f',ear=k['B'],inn='f0a0a8',nose='e8848c',eye='f2c230',muz=None,pat=None,mask=None,head=cat_head);d['ring']=d['K'];d['mouth']=d['K'];d['whi']=k['N'];d.update(k);return sp(**d)
# brazos girados: color segun la distancia al hombro
BLK,ORG=h('3d3a48'),h('e98a3a')
def tux_mask(c,H): c.fill({p for p in H if p[1]>=26 and abs(p[0]-27.5)<(p[1]-22)*1.5} | {p for p in H if 12<p[1]<27 and abs(p[0]-27.5)<1+(p[1]-13)*.16},h('fbfaf8'))
def sia_mask(c,H): c.fill(ell(27.5,24.5,13.6,8.6,2.2)&H,h('6b4a40'));c.fill(ell(27.5,26,10.6,6.6,2.2)&H,h('533730'))
def cal_mask(c,H):
    c.fill({p for p in H if (p[0]-13)**2/110+(p[1]-13)**2/95<1},ORG);c.fill({p for p in H if (p[0]-43)**2/120+(p[1]-13)**2/110<1},BLK)
def cal_pat(part,p,z):
    x,y=p
    if part=='arm': return ORG if x>30 and y<41 else BLK if x<20 and 37<y<47 else None
    if part=='foot' and x>36 and y<55: return BLK
    if part=='torso' and x<24 and y<42: return ORG
# el atigrado y el atigrado y blanco: de dos gatos de verdad
LT=h('fffaf4');BR,GR,TAN=h('33291f'),h('2f2822'),h('c4a880')
def fur_lines(c,H,col):
    s=set()
    for f in(ID,m): s|=f({(x,y) for x,y0,y1 in((27,9,14),(24,9,15),(23,9,13),(20,10,14),(19,10,13)) for y in range(y0,y1)}|{(x,y) for y in(18,22,26) for x in range(9,13)}|{(13,19),(13,23),(14,19),(13,27)})
    c.fill(s&H,col)
def tab_mask(c,H):
    fur_lines(c,H,BR)
    for f in(ID,m): c.fill(f({(x,16) for x in range(16,21)}|{(15,17),(21,17)}|{(x,27) for x in range(15,20)})&H,h('d9bc8e'))
def duo_mask(c,H):
    c.fill({p for p in H if p[1]<17-abs(p[0]-27.5)*.45+p[0]%3},h('55473a'));fur_lines(c,H,GR)
    for f in(ID,m): c.fill(f({(x,16) for x in range(16,21)}|{(15,17),(21,17)}|{(x,26) for x in range(15,21)}|{(x,27) for x in range(16,20)})&H,TAN)
    # la franja sube por un lado de la nariz y se abre en el hocico
    c.fill({p for p in H if 13<=p[1]<24 and 28<=p[0]<29.5+(p[1]-13)*.28 or p[1]>=22 and abs(p[0]-27.5)<(p[1]-19.5)*1.5},LT)
    c.fill({p for p in H if p[1]>=32 and (p[0],p[1]+2) not in H and abs(p[0]-27.5)<16},h('d6cdca'))
    c.fill(ell(26.2,22.8,2,2.6),h('80664c'));c.fill({(32,26),(33,26),(32,27)},h('b08a5c'))
def white_paws(col,shade,line,whole=False):
    """Rayas y patas blancas; con `whole`, una de delante es blanca entera y el pecho sube por ese lado."""
    def pat(part,p,z):
        x,y=min(p[0],55-p[0]),p[1]
        if part=='foot' or part=='arm' and whole and p[0]>30: return col if z=='B' else shade
        if part=='torso': return (col if z=='B' else shade) if whole and p[0]>21 else None
        if y>=45: return col
        if x<14 and (y+x//3)%4==0: return line
    return pat
def nude_mask(c,H): c.fill({(x,12) for x in range(23,33)}|{(x,14) for x in range(21,35)}|{(x,16) for x in range(25,31)},h('cf9a8c'))
CATS=dict(
 atigrado=cat(K='1e1712',B='a5835a',N='7d6143',W='fffaf4',S='ddd0c0',muz='ecd6b2',inn='d9a48c',nose='b4604e',eye='b9c04a',whi='fff6e6',foot=LT,mask=tab_mask,pat=white_paws(LT,h('d8cec4'),BR)),
 bicolor=cat(K='1a1410',B='917a60',N='6b5845',W='fffaf4',S='d6cdca',ear=h('6b5845'),inn='d8a890',nose='d9835f',eye='a8cc9c',whi='fffaf4',foot=LT,mask=duo_mask,pat=white_paws(LT,h('d2cbce'),GR,True)),
 blanco=cat(K='2a2630',B='fbf9f6',N='d8d2da',W='ffffff',S='e2dde6',inn='f6b0b8',nose='f08c98',eye='5ab4f0',eye2=h('f2c230'),whi='b9b0bc'),
 esfinge=cat(K='3a2226',B='ecbfae',N='cf9a8c',W='f8d9cc',S='e2b5a6',muz='f8d9cc',inn='e88f8c',nose='c8686c',eye='6cc4d8',whi='ecbfae',big_ears=True,mask=nude_mask),
 negro=cat(B='3d3a48',N='292633',W='4b4857',S='3d3a48',inn='8a6478',nose='1a1622',eye='ffd23c',mouth='120f18',whi='8c889c'),
 naranja=cat(K='3a1a10',B='f0963e',N='cf7026',W='fff0dc',S='ecd0ae',muz='fff0dc',eye='8cc84a',whi='fff0dc',**tabby(h('c4601c'))),
 siames=cat(K='2a1a1a',B='f3e4cc',N='d8c0a0',W='fbf2e2',S='e2cfb2',ear='5a3c34',inn='9a6c64',nose='2a1a1a',eye='5ab4f0',mouth='1c1010',whi='f3e4cc',mask=sia_mask,pat=socks(h('5a3c34'),41)),
 esmoquin=cat(B='3d3a48',N='292633',W='fbfaf8',S='cfccd8',inn='c88a98',eye='9ad04c',whi='8c889c',mask=tux_mask,pat=socks(h('fbfaf8'),45)),
 calico=cat(K='2a1a1c',B='fbf7f0',N='d9cfca',W='fffdf8',S='dfd6d0',eye='e8b83c',whi='b8aca8',mask=cal_mask,pat=cal_pat),
 gris=cat(B='9a9ca8',N='75778a',W='e6e6ec',S='c2c3ce',muz='e6e6ec',eye='a4d65a',whi='f4f4f8',**tabby(h('5c5e70'))),
)
CATS['calico'].ear,CATS['calico'].ear2=ORG,BLK
DARKF,DARKS=h('3f2624'),h('5a3c34');TB=dict(naranja=h('c4601c'),gris=h('5c5e70'));SNOW=h('fbfaf8')
COON.mouth=COON.K;FOX.mouth=FOX.K;CAP.mouth=CAP.K
COON.paw=lambda d,r:h('47424f') if d>7 else None
FOX.paw=lambda d,r:DARKF if d>6 else None
CAP.paw=None
CATS['siames'].paw=lambda d,r:DARKS if d>5 else None
CATS['esmoquin'].paw=lambda d,r:SNOW if d>8 else None
CATS['calico'].paw=lambda d,r:(ORG if d<5 else None) if r else (BLK if 4<d<9 else None)
for k in TB: CATS[k].paw=lambda d,r,col=TB[k]: col if 5<=d<6 or 8.5<=d<9.5 else None
COON.tcol=lambda t:COON.M if min(9,int(t*10))%2 else None
FOX.tcol=lambda t:FOX.W if t>.72 else None
CAP.tcol=None
CATS['siames'].tcol=lambda t:DARKS
CATS['calico'].tcol=lambda t:BLK if t>.6 else ORG if t>.3 else None
for k in TB: CATS[k].tcol=lambda t,col=TB[k]: col if int(t*13)%3==2 else None
def banded(col,tip): return lambda t:col if t>tip or int(t*13)%3==2 else None
def body_lines(col): return lambda c,b:c.fill({p for p in b if p[0]%4==0 and (p[0]<12 or p[0]>43)},col)
def side_lines(col): return lambda c,H:c.fill(({(x,y) for x,y1 in((21,14),(24,15),(28,15),(31,14)) for y in range(9,y1)}|{(x,y) for y in(19,23) for x in range(9,14)})&H,col)
TAB,DUO=CATS['atigrado'],CATS['bicolor']
TAB.paw=lambda d,r:LT if d>8 else BR if 3<=d<4 or 5.5<=d<6.5 else None
DUO.paw=lambda d,r:LT if r or d>8 else GR if 3<=d<4 or 5.5<=d<6.5 else None
TAB.tcol,DUO.tcol=banded(BR,.8),banded(GR,.75);TAB.lie=body_lines(BR);TAB.marks=side_lines(BR)
def duo_lie(c,b): body_lines(GR)(c,b);c.fill({p for p in b if p[0]>44},LT)
def duo_marks(c,H):
    c.fill({p for p in H if p[1]<16-abs(p[0]-26)*.3+p[0]%3},h('55473a'));side_lines(GR)(c,H);c.fill({(x,16) for x in range(33,39)}|{(x,26) for x in range(33,38)},TAN)
    c.fill({p for p in H if p[1]>=28+max(0,33-p[0])*.45 or p[0]>39 and p[1]>=16 or p[0]>36 and p[1]>=26},LT);c.fill(ell(44,23.6,2,1.8)&H,h('80664c'))
DUO.lie,DUO.marks=duo_lie,duo_marks
CATS['esfinge'].marks=lambda c,H:c.fill(({(x,12) for x in range(25,35)}|{(x,14) for x in range(27,37)})&H,h('cf9a8c'))
def tubet(pts,rad):
    s={};n=70
    for i in range(n+1):
        t=i/n;P=list(pts)
        while len(P)>1: P=[(a[0]*(1-t)+b[0]*t,a[1]*(1-t)+b[1]*t) for a,b in zip(P,P[1:])]
        x,y=P[0];r=rad(t)
        for a in range(int(x-r)-1,int(x+r)+2):
            for b in range(int(y-r)-1,int(y+r)+2):
                e=(a-x)**2+(b-y)**2
                if e<=r*r and 0<a<55 and b<59 and (a not in s or True) and ((a,b) not in s or s[(a,b)][0]>e): s[(a,b)]=(e,t)
    return {p:t for p,(e,t) in s.items()}
def paint_tail(c,s,T):
    t=set(T);put(c,t,s.B,s.K)
    sh={p for p in t if (p[0]+1,p[1]) not in t or (p[0],p[1]+1) not in t};c.fill(sh,s.N)
    if s.tcol:
        for p,u in T.items():
            k=s.tcol(u)
            if k: c.g[p]=s.S if (s is FOX and p in sh) else k
FT=lambda t:2.6*(1-t)**2+2*8.2*t*(1-t)+1.2*t*t
def tail(c,s,w=0):
    if s is CAP: return
    if s.tail: return s.tail(c,s,w)
    if s in(FOX,COON): T=tubet([(41,54),(53,57),(50+w*.4,44),(48.5+w,33)],FT)
    else: T=tubet([(41,55.5),(55,57),(52.5,45),(44.5-w,40),(51.5+w,32)],lambda t:2.4-.6*t)
    paint_tail(c,s,T)
def recol(s,part,g):
    o_={}
    for p,k in g.items():
        z=CLS[k];col=dict(K=s.K,B=s.B,N=s.N,W=s.W,S=s.S)[z]
        if z in'BN' and s.pat: col=s.pat(part,p,z) or col
        o_[p]=col
    return o_
def setup(s):
    base.K=s.K
    s.T_,s.F_,s.A_=(recol(s,a,b) for a,b in(('torso',TOR),('foot',FEE),('arm',ARM_)))
TOR,FEE,ARM_=o.TORSO,o.FEET,o.ARMS
def torso(c,s):
    t=poly([(15,33.5),(40,33.5),(42,40),(42,51),(38,56),(17,56),(13,51),(13,40)]);put(c,t,s.B,s.K)
    c.fill({p for p in t if p[1]<38 and abs(p[0]-27.5)<13-(p[1]-34)*2},s.N)
    c.fill({(x,y) for x in range(11,45) for y in range(49,53) if (x,y) in t},s.S);c.g.update(s.T_)
def feet(c,s,tap=None):
    for (x,y),k in s.F_.items(): c.g[(x,y-1 if (tap=='L' and x<28)or(tap=='R' and x>=28) else y)]=k
def rest(c,s,side): c.g.update({p:k for p,k in s.A_.items() if (p[0]<28)==(side=='L')})
def arm(c,s,pose,right,dy=0,tx=0):
    p=o.POSE[pose];p=m(p) if right else p;p={(x+tx,y+dy) for x,y in p}
    put(c,p,s.B,s.K);low(c,p,2,s.N)
    px,py=(40 if right else 15)+tx,38.4+dy
    if s.paw:
        for a in p:
            k=s.paw(math.hypot(a[0]-px,a[1]-py),right)
            if k: c.g[a]=k
def head(c,s,dx=0,dy=0,eyes='open',mouth='w',fruit=0,hat=None):
    if eyes=='half' or isinstance(eyes,int):
        a,b=C(),C();head(a,s,dx,dy,'shut',mouth,fruit);head(b,s,dx,dy,'open',mouth,fruit)
        c.g.update(base.eyes_from(a,b,eyes,16 if s is CAP else 18,20 if s is CAP else 21,dx,dy,s.K,s.dark_dizzy));return
    t=C()
    if s is CAP:
        s.head(t,s,'open' if eyes=='happy' else eyes,'w' if mouth=='open' else mouth,False)
    else: s.head(t,s,eyes,mouth)
    if hat: hat(t)
    if s is CAP:
        f=C();orange(f,s);t.g.update({(x,y+fruit):k for (x,y),k in f.g.items()})
    c.g.update({(x+dx,y+dy):k for (x,y),k in t.g.items()})
    if s is not CAP: base.mark(c,27,14,dx,dy)
def fin(c,s,bottom=60):
    for y in range(1,59):
        for x in range(1,55):
            if (x,y) not in c.g and all((x+a,y+b) in c.g for a,b in((1,0),(-1,0),(0,1),(0,-1))): c.g[(x,y)]=s.K
    c.g={p:k for p,k in c.g.items() if 0<=p[0]<56 and 0<=p[1]<bottom};return c
def moved(c,draw,dy):
    t=C();draw(t);c.g.update({(x,y+dy):k for (x,y),k in t.g.items()})
def awake(s,e='open',w=0):
    c=C();tail(c,s,w);c.g.update(s.T_);feet(c,s);rest(c,s,'L');rest(c,s,'R');head(c,s,0,0,e);return fin(c,s)
def dance(s,dx,dy,L,R,tap,notes,w):
    c=C();tail(c,s,w);t=C();torso(t,s)
    for side,pose in(('L',L),('R',R)):
        if pose=='down': rest(t,s,side)
        else: arm(t,s,pose,side=='R')
    k=int(dx/2);c.g.update({(x+k,y):a for (x,y),a in t.g.items()})
    feet(c,s,tap);head(c,s,dx,dy,'happy','open',-dy if s is CAP else 0,phones(s))
    for n in notes:over(c,note(*n),WH)
    return fin(c,s)
RE,CY=(214,48,56,255),(64,190,222,255)
def glasses(c,s,dy):
    fr=C()
    for x0,col,hi in((14,RE,(255,150,150,255)),(32,CY,(190,240,250,255))):
        box={(x,y) for x in range(x0,x0+10) for y in range(17,26)};edge={(x,y) for x,y in box if x in(x0,x0+9) or y in(17,25)}
        fr.fill(outline(box),s.K);fr.fill(box-edge,col);fr.fill(edge,WH);fr.fill({(x0+2,19),(x0+3,19),(x0+2,20)},hi)
    fr.fill({(x,y) for x in range(24,32) for y in(18,21)},s.K);fr.fill({(x,y) for x in range(24,32) for y in(19,20)},WH)
    fr.fill({(x,20) for x in(10,11,12,43,44,45)},s.K)
    c.g.update({(x,y+dy):k for (x,y),k in fr.g.items()})
def watch(s,pose='hold',dy=0,mouth='w',less=0,w=0):
    c=C();tail(c,s,w);torso(c,s);feet(c,s);moved(c,lambda t:base.bucket(t,less),4);arm(c,s,'hold',False)
    if pose=='hold':arm(c,s,'hold',True)
    head(c,s,0,dy,'open',mouth,-dy);glasses(c,s,dy)
    if pose=='eat':
        arm(c,s,'eat',True);k=1 if s is FOX else 0
        put(c,{(27,29+k),(28,29+k),(27,30+k),(28,30+k),(29,29+k)},base.YE,s.K);c.g[(28,29+k)]=WH
    return fin(c,s)
def phones(s):
    def f(c):
        r=c.el(27.5,22,20.6,16.4,0,2.2);i=c.el(27.5,22,18.8,14.4,0,2.2);put(c,{p for p in r-i if p[1]<18},base.VI,s.K)
        for g in(ID,m):
            cup=g(c.el(8,21,2.6,4.4,0,2.5));put(c,cup,base.VI,s.K);low(c,cup,1,base.VS);c.fill(g({(7,18),(7,19)}),base.VL)
    return f
def game(s,dx=0,dy=0,l=0,r=0,eyes='open',tongue=False,music=False,notes=(),tilt=0,w=0):
    c=C();tail(c,s,w);torso(c,s);feet(c,s);moved(c,lambda t:base.pad(t,tilt,0,l,r),4)
    arm(c,s,'hold',False,l,tilt);arm(c,s,'hold',True,r,tilt)
    def hat(t):
        if s is not CAP:
            for f in(ID,m): line(t,s,f({(14,14),(15,14),(16,15),(17,15),(18,16)}))
        if music: phones(s)(t)
    head(c,s,dx,dy,eyes,'tongue' if tongue and s is not CAP else 'w',-dy,hat)
    for n in notes:over(c,note(*n),WH)
    return fin(c,s)
def asleep(s,up,z):
    c=lying(s,'sleep','small',up)
    for t in z:over(c,t,WH)
    return fin(c,s)
def lying(s,eyes,mouth,up):
    c=C();b=ell(27.5,51-up*.5,24.3,8.6,2.4);put(c,b,s.B,s.K);c.fill({p for p in b if p[1]>54},s.N)
    if s is CATS['calico']: c.fill({p for p in b if p[0]<14},BLK);c.fill({p for p in b if p[0]>44},ORG)
    if s in(CATS['naranja'],CATS['gris']): c.fill({p for p in b if p[0]%4==0 and (p[0]<12 or p[0]>43)},TB['gris' if s is CATS['gris'] else 'naranja'])
    if s.lie: s.lie(c,b)
    head(c,s,0,23-up,eyes,mouth)
    paw=s.paw(9.5,False) if s.paw else None;paw=paw if s in(FOX,COON,CATS['siames'],CATS['esmoquin']) else None
    paw=s.foot or paw
    for f in(ID,m):
        w=f(ell(12.5,55,6,2.6,2.4));put(c,w,paw or s.B,s.K);c.fill({p for p in w if p[1]>56},paw or s.N)
    # la cola lo tapa por delante
    if s.lie_tail: s.lie_tail(c,s)
    elif s in(FOX,COON): paint_tail(c,s,tubet([(51,44),(58,58),(34,57),(11,54)],lambda t:2+12*t*(1-t)*.8+1.0*t))
    elif s is not CAP: paint_tail(c,s,tubet([(51,47),(58,58),(40,57.5),(24,56)],lambda t:2.1-.4*t))
    return c
def react(s,lift=0,dx=0,dy=0,eyes='happy',mouth='open',L='down',R='down',kick=(0,0),hearts=()):
    c=C();tail(c,s,-2 if lift else 0);t=C();torso(t,s)
    for side,pose in(('L',L),('R',R)):
        if pose=='down': rest(t,s,side)
        else: arm(t,s,pose,side=='R')
    k=int(dx/2);c.g.update({(x+k,y):a for (x,y),a in t.g.items()})
    for (x,y),a in s.F_.items(): c.g[(x,y+kick[x>=28])]=a
    # el capibara no se ríe: cierra los ojos, a gusto
    head(c,s,dx,dy,'shut' if s is CAP and eyes=='happy' else eyes,mouth,-max(dy,0) if s is CAP else 0)
    return o.finish(fin(c,s,61),lift,hearts)
def step(s,dx=0,dy=0,eyes='open',mouth='w',L='down',R='down',back=None,front=None,phones=None,glasses=None,lift=0):
    c=C();tail(c,s);torso(c,s);feet(c,s)
    if front:c.g.update(item(s,*front))
    for side,pose in(('L',L),('R',R)):
        if pose=='down':rest(c,s,side)
        elif pose!='eat':arm(c,s,pose,side=='R',-lift)
    hat=None if phones is None else lambda t:t.g.update(item(s,'phones',0,phones))
    head(c,s,dx,dy,'shut' if s is CAP and eyes=='happy' else eyes,mouth,-max(dy,0) if s is CAP else 0,hat)
    if R=='eat':arm(c,s,'eat',True)
    if glasses is not None:c.g.update(item(s,'glasses',0,dy+glasses))
    return o.behind(fin(c,s),item(s,*back) if back else {})
def item(s,kind,dx,dy):
    if kind=='phones':t=C();phones(s)(t)
    elif kind=='glasses':t=C();glasses(t,s,0)
    else:return o.item(kind,dx,dy)
    return {(x+dx,y+dy):k for (x,y),k in t.g.items()}
def eating(s,food,eaten,dy=0,up=0,eyes='open',mouth='w'):
    c=C();tail(c,s);torso(c,s);feet(c,s);head(c,s,0,dy,eyes,mouth,-dy if s is CAP else 0);food(c,eaten,-up)
    for right in(False,True): arm(c,s,'hold',right,-up,-2 if right else 2)
    food(c,eaten,-up,True);return fin(c,s)
# ---------- de perfil ----------
def side_mouth(c,s,x,y): c.fill({(x,y),(x-1,y+1),(x-2,y+1),(x-3,y)},s.mouth)
def side_cat(s,c):
    near,far=poly([(9.5,17),(10,4.5),(12,3),(22.5,10.5),(20.5,17)]),poly([(31,13),(39,3),(41,4.5),(43,17)])
    if s.big_ears: near,far=poly([(8.5,20),(5.5,4),(8,2.4),(23.5,11),(20.5,18)]),poly([(31,13),(42,2.4),(44.5,4),(44,18)])
    put(c,far,s.ear2 or (s.ear if s.ear!=s.B else s.N),s.K);put(c,near,s.ear,s.K);c.fill(poly([(12.5,15),(13,8),(19,12.5),(17.5,16)]),s.inn)
    H=ell(26.5,21.8,17.4,12.6,2.35)|ell(41.5,27.2,5.4,4.6);side.skull(c,H,s.B,s.N)
    if s is CATS['negro'] or s.muz: c.fill(ell(41.5,28,5,3.4)&H,s.muz or s.W)
    if s is CATS['siames']: c.fill(ell(40,24.5,8.6,8.4)&H,h('6b4a40'));c.fill(ell(42,26.5,6,5.4)&H,h('533730'))
    if s is CATS['esmoquin']: c.fill({p for p in H if p[1]>=26 and p[0]>58-p[1]},SNOW)
    if s is CATS['calico']: c.fill({p for p in H if (p[0]-13)**2/130+(p[1]-13)**2/95<1},ORG);c.fill({p for p in H if (p[0]-37)**2/70+(p[1]-10)**2/45<1},BLK)
    if s in(CATS['naranja'],CATS['gris']): c.fill({(x,y) for x,y1 in((22,14),(26,15),(30,14)) for y in range(9,y1)}&H|{(x,y) for y in(19,23) for x in range(9,14)}&H,TB['gris' if s is CATS['gris'] else 'naranja'])
    if s.marks: s.marks(c,H)
    side.eye(c,35.5,21,3,3.7,s.eye);c.fill({(45,25),(46,25),(47,25),(46,26)},s.nose);side_mouth(c,s,45,29);c.fill({(37,27),(36,27),(35,26),(37,29),(36,29),(35,30)},s.whi)
def side_fox(s,c):
    put(c,poly([(31,13),(39.5,1.6),(41.5,3),(43,17)]),s.K2,s.K)
    near=poly([(9,18),(9,3),(11,1.2),(23,11),(20.5,18)]);put(c,near,s.B,s.K);c.fill({p for p in near if p[1]<8},s.K2);c.fill(poly([(12,15),(12,7),(19,12.5),(17.5,16)]),s.inn)
    H=ell(26.5,21.6,17.6,12.4,2.2)|poly([(38,17),(50.5,25.5),(50.5,28.5),(46,31.5),(38,34)])|poly([(10,22),(6.6,28),(12,31),(18,33)]);side.skull(c,H,s.B,s.N)
    w=poly([(18,35),(30,28.5),(40,26.6),(52,27.4),(52,30),(40,35)])&H;c.fill(w,s.W);c.fill({p for p in w if (p[0],p[1]+2) not in H},s.S)
    side.eye(c,36,20.5,2.2,3.1);c.fill({(x,y) for x in(48,49,50) for y in(25,26)}|{(49,24),(50,27)},s.K);c.fill({(46,29),(45,29),(44,30),(43,30)},s.mouth)
def side_coon(s,c):
    for x in(38,13.5): e=ell(x,10.5,4.7,5.4,2.2);put(c,e,s.W,s.K);c.fill(ell(x+.4,11.2,2.6,3.3,2.2),s.K2)
    H=ell(26.5,21.6,17.5,12.4,2.15)|ell(42,27,6.6,4.8,2.1)|poly([(10,22),(6.6,28),(12,31),(18,33)]);side.skull(c,H,s.B,s.N)
    c.fill(poly([(25,19),(30,13.5),(38,13),(47,20),(48,24),(28,24)])&H,s.W);c.fill(poly([(24,27),(30,17),(37,15.5),(43,20),(45,24),(38,27.5),(28,29.5)])&H,s.M)
    c.fill({p for p in H if p[1]>=28 and p[0]>24 or p[0]>41 and p[1]>=25},s.W);c.fill({p for p in H if p[0]>24 and (p[0],p[1]+2) not in H},s.S)
    side.eye(c,36,21.5,2.6,3.2);c.fill({(x,y) for x in(46,47,48) for y in(24,25)}|{(47,26)},s.K);side_mouth(c,s,46,29)
def side_capy(s,c):
    for x in(33,16): put(c,ell(x,10.8,3.4,3.2),s.N,s.K);c.fill(ell(x+.3,11.4,1.7,1.7),s.K2)
    H=ell(26.5,22,16.8,12.6,3.2)|ell(40.5,25.6,9,8.6,3);side.skull(c,H,s.B,s.N);mz=ell(43,26,6.6,7.4,2.8)&H;c.fill(mz,s.muz);c.fill({p for p in mz if (p[0],p[1]+2) not in H},s.N)
    c.fill({(x,20) for x in range(30,37)}|{(x,21) for x in range(31,36)}|{(x,22) for x in range(32,35)},s.K);c.fill({(x,19) for x in range(30,37)},s.lid);c.g[(34,21)]=WH
    c.fill({(47,22),(46,22),(46,23)},s.K);side_mouth(c,s,47,29);c.fill(ell(33,26.5,2.2,1.3),s.P);orange(c,s)
def side_tail(s,c,wag):
    if s is CAP: return
    if s.side_tail: return s.side_tail(c,s,wag)
    if s in(FOX,COON): T=tubet([(16,51),(3,56),(5+wag*.4,44),(7+wag,35)],lambda t:FT(t)*.86)
    else: T=tubet([(17,51),(2,54),(4,44),(10+wag,40),(4-wag,33)],lambda t:2.4-.6*t)
    paint_tail(c,s,{p:t for p,t in T.items() if p[0]>0})
def side_look(s):
    foot=s.foot or s.pat and s.pat('foot',(20,50),'B') or s.B
    if s is CAP: foot=h('7a4e30')
    if s in(CATS['naranja'],CATS['gris']): foot=s.B
    if s is CATS['negro']: foot=s.W
    paw=foot if s.foot or s in(FOX,COON,CATS['siames'],CATS['esmoquin'],CATS['negro']) else s.B
    def torso(c,t,dy):
        if s is CATS['calico']: c.fill({p for p in t if p[0]<24 and p[1]<46+dy},ORG)
        if s.lie: s.lie(c,t)
    head_={FOX:side_fox,COON:side_coon,CAP:side_capy}.get(s,s.side or side_cat)
    return dict(fur=s.B,shade=s.N,belly=s.W,foot=foot,paw=paw,limb=s.B,head=partial(head_,s),tail=partial(side_tail,s),torso=torso)
FOOD={FOX:base.drumstick,COON:base.cookie,CAP:base.melon}  # los demás, gatos: pescado
def build(s):
    setup(s);cap=s is CAP
    AW=[awake(s),awake(s,'shut',-1),awake(s,'open',-2),awake(s,'left',-2)]
    SL=[asleep(s,0,[zed(46,14,4)]),asleep(s,1,[zed(43,13,4),zed(48,4,6)])]
    walks=side.both(side_look(s),27,6 if cap else 14)
    if s.eye2:  # hacia la izquierda se le ve el otro ojo
        for f in walks[0]: f.g={p:s.eye2 if k==s.eye else k for p,k in f.g.items()}
    n=lambda *a:a
    if cap: # casi no se inmuta; la mandarina bota
        DA=[dance(s,-1,0,'down','mid','L',[(49,3)],0),dance(s,0,2,'down','down',None,[(50,1)],0),dance(s,1,0,'mid','down','R',[(2,3)],0),dance(s,0,2,'down','down',None,[(1,1)],0),dance(s,0,0,'mid','mid',None,[(1,4),(49,4)],0),dance(s,0,2,'down','down',None,[(1,2),(49,2)],0)]
    else: DA=[dance(s,-2,0,'down','up','L',[(49,3)],1),dance(s,0,1,'mid','mid',None,[(50,1)],-2),dance(s,2,0,'up','down','R',[(2,3)],-4),dance(s,0,1,'mid','mid',None,[(1,1)],-2),dance(s,0,0,'up','up',None,[(1,4),(49,4)],1),dance(s,0,1,'mid','mid',None,[(1,2),(49,2)],-2)]
    WA=[watch(s),watch(s,'hold',1,'gulp',1,-2),watch(s,'eat',1,'w',1),watch(s,'hold',0,'chew',1),watch(s,'hold',1,'chew',1,-1),watch(s,'hold',0,'chew',1),watch(s,'hold',1,'chew',1,-1)]
    GA=[game(s),game(s,l=1),game(s),game(s,r=1),game(s,tongue=True,w=-2),game(s,tongue=True,r=1,w=-2),game(s,-1,0,tongue=True,tilt=-1,w=-3),game(s,1,0,tongue=True,tilt=1),game(s,eyes='shut')]
    GM=[game(s,-1,0,music=True,w=1),game(s,0,1,l=1,music=True,w=-2,notes=[(49,1)]),game(s,1,0,music=True,w=-4),game(s,0,1,r=1,music=True,w=-2,notes=[(1,1)])]
    return [AW,SL,DA,WA,GA,GM]+o.reactions(partial(react,s),lambda *a:fin(lying(s,*a),s),5)+o.idles(partial(react,s),partial(eating,s),s.food or FOOD.get(s,base.fish))+o.transitions(partial(step,s),1 if cap else -1)+[o.cheering(partial(react,s)),o.petted(partial(react,s),5)]+walks+[o.meal(partial(react,s),partial(eating,s),base.cake)]
# carpeta de cada uno en `characters`
FOLDERS=dict(raccoon=COON,fox=FOX,capybara=CAP,cat_black=CATS['negro'],cat_orange=CATS['naranja'],cat_siamese=CATS['siames'],cat_tuxedo=CATS['esmoquin'],cat_calico=CATS['calico'],cat_gray=CATS['gris'],
 cat_tabby=CATS['atigrado'],cat_tabby_white=CATS['bicolor'],cat_white=CATS['blanco'],cat_sphynx=CATS['esfinge'])
def export_all(folders):
    for folder,s in folders.items():
        animations=build(s);i=C();head(i,s);size=46 if s.big_ears else 38 if s in CATS.values() or s is CAP else 44
        export(folder,animations,centered(i,size),size,0 if s is CAP else 1)
if __name__=='__main__': export_all(FOLDERS)
