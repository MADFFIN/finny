"""Los perros. Usan el cuerpo y las animaciones de `animals.py`; aquí están su cabeza, sus colas y sus razas."""
import math
import base,side
from base import ell,low,m,outline,poly
from animals import ID,LT,WH,closed,export_all,face,h,mouth_,paint_tail,put,socks,sp,tubet

# ---------- cabezas ----------
def head(c,s,eyes='open',mouth='w'):
    H=ell(27.5,21.8,s.rx,12.6,s.sq)
    if s.ears=='up':
        for f in(ID,m): put(c,f(poly([(10,17),(10.5,5),(13,3.4),(22,10.5),(20,17)])),s.ear,s.K);c.fill(f(poly([(13,15),(13.2,8),(18.8,12.5),(17,16)])),s.inn)
    face(c,s,H)
    if s.mask: s.mask(c,H)
    if s.muz: c.fill(ell(27.5,28.4,7.6,5.2)&H|{p for p in H if p[1]>=32 and abs(p[0]-27.5)<8},s.muz)
    if s.ears!='up':
        ear=poly([(16,9.5),(12,9),(8,13),(6.4,22),(7,29),(10,31.5),(13,28.5),(13.8,20),(17,13)]) if s.ears=='drop' else poly([(19.5,9),(12,8),(7.6,12),(8,20),(10.5,21.5),(15,16)])
        for f in(ID,m): put(c,f(ear),s.ear,s.K);low(c,f(ear),2 if s.ears=='drop' else 1,s.earn)
    if eyes in('open','left','right'):
        k={'left':-1,'right':1}.get(eyes,0)
        for f in(ID,m):
            e=f(ell(18.5,21.5,3.2 if s.ears=='fold' else 2.7,3.4,2.4))
            if s.eye: c.fill(outline(e),s.K)
            c.fill(e,s.eye or s.K)
        for x in(17+k,36+k):
            if s.eye: c.fill({(x+a,y) for a in range(3) for y in range(20,25)},s.K)
            c.fill({(x,19),(x+1,19),(x,20),(x+1,20)},WH)
    else: closed(c,s,eyes,16)
    c.fill({(x,24) for x in range(26,30)}|{(x,y) for x in range(25,31) for y in(25,26)}|{(27,27),(28,27)},s.nose);c.g[(26,25)]=h('8a8490')
    mouth_(c,s,{(27,28),(28,28),(26,29),(29,29),(25,30),(24,30),(30,30),(31,30),(23,29),(32,29)},mouth,28)
def side_head(s,c):
    pug=s.ears=='fold'
    if s.ears=='up':
        put(c,poly([(31,13),(38.5,3.4),(40.5,5),(42,17)]),s.earn,s.K);put(c,poly([(10,17),(11,5),(13,3.4),(22.5,10.5),(20.5,17)]),s.ear,s.K);c.fill(poly([(13,15),(13.6,8.5),(19,12.5),(17.5,16)]),s.inn)
    H=ell(26,21.8,16.8,12.6,s.sq)|(ell(40,26.5,6,6) if pug else ell(41.5,27.2,6.8 if s.ears=='up' else 7.6,5.2,2.2));side.skull(c,H,s.B,s.N)
    if s.marks: s.marks(c,H)
    if s.muz: c.fill({p for p in ell(44,29.4,9,4.6)&H if p[0]>34},s.muz)
    if not pug: side.eye(c,35,20.5,2.4,3.3,s.eye)
    else: side.eye(c,34.5,21,2.9,3.4)
    x=43 if pug else 45 if s.ears=='up' else 47;c.fill({(x+a,y) for a in range(4) for y in(24,25)}|{(x+1,26),(x+2,26)},s.nose);side_mouth(c,s,x,29)
    if s.ears!='up':
        e=poly([(13,10),(20,9.5),(22.5,14),(22,25),(18.5,31),(14,31),(11,26),(11,16)]) if s.ears=='drop' else poly([(13,9.5),(22,9),(23,13),(17,20.5),(13.5,20),(11,14)])
        put(c,e,s.ear,s.K);low(c,e,2 if s.ears=='drop' else 1,s.earn)
def side_mouth(c,s,x,y): c.fill({(x,y),(x-1,y+1),(x-2,y+1),(x-3,y)},s.mouth)
# ---------- colas: de frente, tumbado y de perfil ----------
def curl(c,s,x,y,stem,r=5.4):
    """Una rosca, con la punta en el centro."""
    disc=ell(x,y,r,r,2);t=disc|stem;put(c,t,s.B,s.K);c.fill({p for p in t if (p[0]+1,p[1]) not in t or (p[0],p[1]+1) not in t},s.N)
    k=1 if x>28 else -1
    c.fill({(round(x+k*math.cos(a)*q),round(y+math.sin(a)*q)) for i in range(60) for a,q in[(1.9+i*.085,r*.62-i*.022)]},s.K);c.fill({(round(x),round(y)),(round(x+k),round(y))},s.W)
def curl_tail(c,s,w): curl(c,s,49+w*.3,33,side.limb(41,52,49.5,36,2.8))
def curl_lie(c,s): curl(c,s,49,42.5,poly([(46,47),(46,43),(52,43),(52,47)]),4.6)
def curl_side(c,s,wag): curl(c,s,9+wag*.5,33.5,side.limb(18,48,8.5,36,2.8))
PLUME=lambda t:(2.6*(1-t)**2+16.4*t*(1-t)+1.2*t*t)*.85
def plume_tail(c,s,w): paint_tail(c,s,tubet([(41,54),(54,57),(51+w*.6,44),(50+w,33)],PLUME))
def plume_lie(c,s): paint_tail(c,s,tubet([(51,44),(58,57),(46,58),(31,54.5)],lambda t:2+7*t*(1-t)+.4*t))
def plume_side(c,s,wag): paint_tail(c,s,{p:t for p,t in tubet([(17,50),(3,54),(6+wag*.4,42),(6+wag,33)],PLUME).items() if p[0]>0})
def dotted(c,s,T):
    """Cola con pintas por dentro: si llegan al borde, parece cortada."""
    paint_tail(c,s,T);c.fill({(x,y) for (x,y),t in T.items() if int(t*14) in(3,8) and all(q in T for q in((x-1,y),(x+1,y),(x,y-1),(x,y+1)))},INK)
def thin_tail(c,s,w): dotted(c,s,tubet([(41,55),(54,56),(51,44),(52+w*.6,33)],lambda t:2.3-.8*t))
def thin_side(c,s,wag): dotted(c,s,{p:t for p,t in tubet([(17,50),(7,52),(8,42),(5+wag,32)],lambda t:2.3-.8*t).items() if p[0]>0})
TAILS=dict(curl=dict(tail=curl_tail,lie_tail=curl_lie,side_tail=curl_side),plume=dict(tail=plume_tail,lie_tail=plume_lie,side_tail=plume_side),thin=dict(tail=thin_tail,side_tail=thin_side))
# ---------- razas ----------
def dog(tail,**k):
    d=dict(K='241814',ear=k['B'],earn=k['N'],inn='f0b0a4',nose='1c1418',muz=None,eye=None,mask=None,pat=None,paw=None,tcol=None,rx=17.6,sq=2.35,ears='drop',head=head,side=side_head,food=base.bone,**TAILS[tail]);d['mouth']=d['K'];d.update(k);return sp(**d)
def tip(col,d): return lambda a,right:col if a>d else None
CREAM,SLATE,INK=h('fff1dc'),h('5c6474'),h('2c2830')
def shiba_mask(c,H):
    c.fill({p for p in H if p[1]>=25 and abs(p[0]-27.5)>5},CREAM)
    for f in(ID,m): c.fill(f(ell(18.5,15.6,1.9,1.3)),CREAM)
def shiba_side(c,H): c.fill({p for p in H if p[1]>=26},CREAM);c.fill(ell(35.5,14.6,1.9,1.3),CREAM)
SHIBA=dog('curl',B='e8a052',N='c47c38',W='fff1dc',S='e6cfae',muz='fff1dc',ears='up',foot=CREAM,mask=shiba_mask,marks=shiba_side,pat=socks(CREAM,46),paw=tip(CREAM,8.5))
def husky_mask(c,H):
    c.fill({p for p in H if p[1]>=17 and not(p[1]<21 and abs(p[0]-27.5)>13)},LT)
    c.fill({p for p in H if abs(p[0]-27.5)<1.6 and p[1]<23 or abs(p[0]-27.5)>15.4 and p[1]<28},SLATE)
    for f in(ID,m): c.fill(f(ell(18.5,15,2.6,2)),LT)
def husky_side(c,H): c.fill({p for p in H if p[1]>=17+max(0,30-p[0])*.9 and p[0]>18 and not(p[0]>39 and p[1]<21)},LT);c.fill(ell(35.5,14.8,2.6,1.8),LT)
HUSKY=dog('curl',K='171820',B='5c6474',N='444b5a',W='fffaf4',S='d2d4de',ears='up',eye='6cc8f4',foot=LT,mask=husky_mask,marks=husky_side,pat=socks(LT,44),paw=tip(LT,7.5))
GOLDEN=dog('plume',K='3a2012',B='ecb964',N='cc9444',W='fbe2ae',S='e4c080',ear='d09a48',earn='b27c34',muz='fbe2ae')
def spots(*at): return {p for x,y,r in at for p in ell(x,y,r,r,2.6)}
FACE,BODY=spots((20.5,12.5,2),(32.5,11.5,1.6),(37.5,15.5,1.6),(26.5,17.5,1.2),(16.5,29.5,1.6),(37.5,30.5,1.5)),spots((7.5,38.5,1.6),(11.5,43.5,1.2),(46.5,38.5,1.6),(43.5,44.5,1.2),(15.5,53.5,1.6),(39.5,54.5,1.6))
SIDE=spots((26.5,12.5,1.8),(33.5,14,1.4),(27.5,20,1.4),(30.5,28.5,1.7));LIE=spots((6.5,49,1.6),(47.5,47.5,1.7),(50,53,1.3),(17.5,44,1.4),(19,50,1.4),(25,37,1.3),(15.5,38.5,1.5),(35.5,49.5,1.5))
DALMATIAN=dog('thin',K='1c1820',B='fbf9f6',N='d8d2da',W='ffffff',S='e2dde6',ear='2c2830',earn='1f1c24',mask=lambda c,H:c.fill(FACE&H,INK),marks=lambda c,H:c.fill(SIDE&H,INK),lie=lambda c,b:c.fill(LIE&b,INK),
    pat=lambda part,p,z:INK if p in BODY else None,paw=lambda d,right:INK if 4<=d<5.5 else None,dark_dizzy=True)
def pug_mask(c,H):
    for f in(ID,m): c.fill(f(ell(18.5,22,5,4.8))&H,h('5a4438'))
    c.fill(ell(27.5,28,9.6,6,2.4)&H,h('43332c'));c.fill({(x,13) for x in range(23,33)}|{(x,15) for x in range(25,31)}|{(22,14),(33,14)},h('b8935e'))
def pug_side(c,H): c.fill(ell(34.5,21.5,4.8,4.8)&H,h('5a4438'));c.fill({p for p in ell(41.5,27.5,7.5,6.4,2.3)&H},h('43332c'));c.fill({(x,13) for x in range(29,37)}|{(x,15) for x in range(31,37)},h('b8935e'))
PUG=dog('curl',K='231812',B='e4c492',N='c49f6c',W='f3dcb4',S='d8b988',ear='43332c',earn='30241f',mouth='150e0c',mask=pug_mask,marks=pug_side,ears='fold',rx=18.4,sq=2.6)
if __name__=='__main__': export_all(dict(dog_shiba=SHIBA,dog_husky=HUSKY,dog_golden=GOLDEN,dog_dalmatian=DALMATIAN,dog_pug=PUG))
