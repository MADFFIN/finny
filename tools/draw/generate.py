"""Dibuja los PNG de todos los personajes en `characters`, los de las fiestas en `parties` y los del instalador: py tools/draw/generate.py

Solo necesita Python. Un personaje nuevo necesita además su `character.toml`; copia el de otro.
"""
import subprocess,sys
from pathlib import Path

for name in('panda','axolotl','animals','dogs','parties','app_icon'):  # en procesos separados: `axolotl` cambia los colores del panda
    subprocess.run([sys.executable,'-B',str(Path(__file__).with_name(name+'.py'))],check=True)
    print(name,'listo')
