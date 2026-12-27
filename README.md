# Finny

Una mascota de escritorio en pixel art para Windows, por M4DFFIN.

![Las 11 mascotas de Finny](docs/mascotas.png)

Baila con tu música, ve vídeos con gafas 3D, juega cuando juegas y se duerme si te vas. Y se disfraza en tu cumpleaños, Año Nuevo, San Valentín, Pascua, Halloween, Día de Muertos y Navidad. Hay 11 mascotas.

## Instalar

1. Descarga `Finny-Setup.exe` desde [la última versión](https://github.com/MADFFIN/finny/releases/latest) y ábrelo. No pide permisos de administrador.
2. Si Windows avisa de que protegió tu PC, es porque el programa no está firmado: **Más información → Ejecutar de todas formas**.

Se actualiza solo y conserva tu mascota y tus ajustes. Si tienes la 0.1.0, instala la nueva encima una vez; desde la 0.2.0 ya es automático. Se desinstala desde la Configuración de Windows.

## Usar

- **Clic:** se pone contenta. Con muchos seguidos se marea.
- **Pasarle el ratón por la cabeza:** se deja acariciar.
- **Arrastrar:** la cambia de sitio.
- **Paseo:** cada pocos minutos, si está tranquila, camina un poco y vuelve a donde la dejaste, sin acercarse al ratón. Se quita con **Pasear** en el menú.
- **Icono junto al reloj:** elegir mascota, tamaño o idioma (español o inglés), cambiar tu nombre, poner tu cumpleaños, que pasee o no, arrancar con Windows, actualizar automáticamente o salir.

## Para streamers

En el icono junto al reloj, elige **Chat de Twitch…** y escribe tu canal. No hace falta iniciar sesión. Tu chat podrá usar:

| Comando | En inglés | Qué hace Finny |
|---|---|---|
| `!baila` | `!dance` | Baila unos segundos |
| `!saluda` | `!wave` | Saluda |
| `!salta` | `!jump` | Da un salto |
| `!come` | `!eat` | Come algo |
| `!estirate` | `!stretch` | Se estira |

Espera unos segundos entre un comando y otro, y no hace caso si está ocupado.

También da las gracias, con el nombre, por las suscripciones y los regalos, y saluda cuando llega una raid. Lo hace aunque estés jugando.

Para que lo vean tus espectadores, añádelo en OBS con **Captura de ventana** y elige Finny. Sus nubes con texto también salen.

## Privacidad

No captura la pantalla y no graba audio. Solo mira qué programa tienes delante, qué se está reproduciendo según Windows y cuánto llevas sin tocar el PC. Todo se queda en tu PC.

Si no activas el chat de Twitch, solo se conecta a internet para buscar versiones nuevas en esta página de GitHub, una vez al día. No envía tu nombre ni lo que haces; GitHub ve tu dirección IP, como al visitar cualquier web. Puedes apagarlo en el icono junto al reloj, con **Actualizar automáticamente**.

Con el chat de Twitch activado, se conecta también a Twitch para leer los mensajes públicos de tu canal, como un espectador sin cuenta. No escribe en el chat, no guarda los mensajes ni enseña lo que dice la gente. Lo único que enseña es el nombre de quien se suscribe, regala o llega con una raid, y no lo guarda.

Todos los detalles, también en inglés: [política de privacidad](PRIVACIDAD.md).

## Compilar

Con [Rust](https://rustup.rs) y [NSIS](https://nsis.sourceforge.io):

```powershell
powershell -ExecutionPolicy Bypass -File dist.ps1
```

Después, `store.ps1` crea el paquete para la Microsoft Store. Necesita el SDK de Windows.

Cada cambio se compila también en [GitHub Actions](https://github.com/MADFFIN/finny/actions).

## Code signing policy

Las versiones publicadas todavía no están firmadas. Vamos a pedir la firma gratuita para proyectos de código abierto de [SignPath Foundation](https://signpath.org).

*Releases are not signed yet. We are applying for free open source code signing from SignPath Foundation.*

- **Committers, reviewers and approvers:** [M4DFFIN](https://github.com/MADFFIN)
- **Privacy policy:** [Privacidad](#privacidad)

## Licencia

Finny es software libre, con la licencia [GPL-3.0 o posterior](LICENSE), dibujos incluidos. Las librerías que lleva dentro y NSIS, que crea el instalador, tienen las suyas: [licencias de terceros](LICENCIAS-DE-TERCEROS.txt).
