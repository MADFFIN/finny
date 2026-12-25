# Finny

Una mascota de escritorio en pixel art para Windows, por M4DFFIN.

![Panda](characters/panda/icon.png) ![Ajolote](characters/axolotl/icon.png) ![Capibara](characters/capybara/icon.png) ![Mapache](characters/raccoon/icon.png) ![Zorro](characters/fox/icon.png) ![Gato naranja](characters/cat_orange/icon.png)

Baila con tu música, ve vídeos con gafas 3D, juega cuando juegas y se duerme si te vas. Hay 11 mascotas.

## Instalar

1. Descarga `Finny-Setup.exe` desde [Descargas](https://github.com/MADFFIN/finny-descargas/releases/latest) y ábrelo. No pide permisos de administrador.
2. Si Windows avisa de que protegió tu PC, es porque el programa no está firmado: **Más información → Ejecutar de todas formas**.

Para actualizar, instala la versión nueva encima: conserva tu mascota y tus ajustes. Se desinstala desde la Configuración de Windows.

## Usar

- **Clic:** se pone contenta. Con muchos seguidos se marea.
- **Arrastrar:** la cambia de sitio.
- **Icono junto al reloj:** elegir mascota, cambiar tu nombre, arrancar con Windows o salir.

## Privacidad

No captura la pantalla, no graba audio y no se conecta a internet. Solo mira qué programa tienes delante, qué se está reproduciendo según Windows y cuánto llevas sin tocar el PC. Todo se queda en tu PC.

## Compilar

Con [Rust](https://rustup.rs) y [NSIS](https://nsis.sourceforge.io):

```powershell
powershell -ExecutionPolicy Bypass -File dist.ps1
```
