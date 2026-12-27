"""Los iconos del paquete de la Microsoft Store, en `store/Assets`. Salen del mismo dibujo que `finny.ico`."""
import os
from app_icon import art,resize
from base import C,save

DIR=os.path.join(os.path.dirname(__file__),'../../store/Assets')
def icon(name,size,drawn=None):
    # `drawn` deja aire alrededor: el dibujo mide eso y va centrado
    drawn=drawn or size;c=C();gap=(size-drawn)//2;px=resize(G,drawn)
    c.g={(gap+i%drawn,gap+i//drawn):p for i,p in enumerate(px)}
    save(os.path.join(DIR,name+'.png'),[c],size,size)
if __name__=='__main__':
    os.makedirs(DIR,exist_ok=True);G=art()
    for scale in(100,200):
        icon(f'StoreLogo.scale-{scale}',scale//2)
        icon(f'Square44x44Logo.scale-{scale}',44*scale//100)
        icon(f'Square150x150Logo.scale-{scale}',150*scale//100,96*scale//100)
    for n in(16,24,32,48,256):
        # sin placa: Windows no pone un cuadro de color detrás
        for plate in('','_altform-unplated'): icon(f'Square44x44Logo.targetsize-{n}{plate}',n)
