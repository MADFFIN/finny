# Finny by M4DFFIN: diseño de la primera versión

Aprobado el 2026-12-24.

## Qué es

Una mascota de escritorio en pixel art que reacciona a lo que pasa en el PC. El primer personaje es un panda propio, que no copia el logo del canal M4DFFIN. Su diseño definitivo sale de una imagen elegida por el usuario (24-12-2026); las demás poses mantienen esa cabeza, barriga y colores.

**Prioridades:** pocos recursos (va a estar abierto mientras se juega), privacidad y no estorbar.

**No hace:** capturar la pantalla, grabar audio, robar el foco, bloquear clics fuera del personaje ni inyectarse en juegos.

## Comportamiento

| Tema | Decisión |
|---|---|
| Posición inicial | Inferior derecha del monitor principal |
| Arrastrar | Sí, y recuerda la posición. Si ese monitor ya no está, vuelve a la inicial |
| Tamaño | Sprites de 56×60 a escala ×2, siempre entera. Configurable |
| Estados | Por orden: jugando (con cascos si suena música), bailando con música, viendo un vídeo si se reproduce otra cosa, dormido tras 5 minutos inactivo y, si no, despierto |
| Tiempo para dormirse | 5 minutos, configurable |
| Navegador | Prudente: solo baila con señales claras de música. Listas ampliables en la configuración |
| Personajes | Panda (el inicial), ajolote, capibara, mapache, zorro, diez gatos (atigrado, bicolor, blanco, calicó, esfinge, esmoquin, gris, naranja, negro y siamés) y cinco perros (carlino, dálmata, golden, husky y shiba). Se eligen en una ventana que los enseña dibujados, desde la bandeja, y se recuerda en `character.txt` |
| Bienvenida | La primera vez pregunta el nombre y la mascota. Cerrar las ventanas vale como respuesta. El nombre se guarda en `name.txt`, solo en el PC, y se cambia desde la bandeja |
| Saludo | Al abrirse, una nube dice «¡Hola, nombre!» 5 segundos. No recibe clics ni foco, se quita al arrastrar a Finny y no sale con un juego delante |
| Salir | Icono en la bandeja del sistema |
| Arranque con Windows | Opcional, desde el menú de la bandeja. Usa la clave `Run` del usuario, sin permisos de administrador |
| Abrirlo dos veces | La segunda copia se cierra sola |

## Formas de construirlo

- **Win32 con el crate `windows` (elegida):** mínima memoria y control total de foco y clics. A cambio, más código de ventana, `unsafe` y solo Windows.
- **winit y dibujo por software:** API más cómoda, pero los clics por píxel y la bandeja necesitan código aparte.
- **Tauri:** ya conocido, pero mantiene procesos de WebView2 para dibujar un sprite.

## Arquitectura

- **Ventana:** `UpdateLayeredWindow`; solo se redibuja al cambiar de fotograma. Los píxeles con alfa 0 dejan pasar los clics.
- **Estado:** una función pura que decide según música e inactividad. Ahí se añadirán juegos y vídeos.
- **Ventanas:** diálogos de Win32 con botones dibujados por Finny; no hacen falta mientras están cerradas. La nube es otra ventana transparente, con el texto en píxeles sin suavizar.
- **Música:** eventos de `GlobalSystemMediaTransportControlsSessionManager`.
- **Inactividad:** `GetLastInputInfo` con un temporizador calculado para el momento de dormirse. Dormido, se consulta una vez por segundo.
- **Reacciones:** se ven un momento por encima del estado. Un clic lo pone contento, cinco seguidos lo marean, al arrastrarlo patalea y aterriza al soltarlo, y al volver después de dormirse se despereza. No gastan nada cuando no hay ninguna.
- **Acciones:** despierto y tranquilo, cada 20-60 segundos hace algo al azar sin repetir lo anterior: mira a los lados, saluda, se estira, salta o come lo suyo. Un clic, un arrastre o un cambio de estado lo interrumpen.
- **Transiciones:** antes de bailar, ver un vídeo o jugar, saca lo que usa; al acabar lo guarda, con los mismos fotogramas al revés. De un estado a otro solo saca o guarda lo que cambia (`next_step` en `state.rs`) y siempre termina el gesto empezado. Un silencio de menos de un segundo, como el de entre canciones, no cuenta.
- **Frases:** en la nubecita, según el momento (`phrases.rs`). Como mucho una cada 10 minutos, salvo las de los clics, que salen a veces. Nunca durante un juego.
- **Actualizaciones:** solo si lo puso el instalador. Al minuto de abrirse y a diario mira el último Release de GitHub; si es más nuevo, descarga `Finny-Setup.exe`, comprueba su SHA-256 y lo ejecuta en silencio cuando no hay juego ni vídeo. El instalador cierra Finny, lo sustituye y lo abre. Si falla, lo intenta al día siguiente. Se apagan desde la bandeja (`updates_off.txt`).
- **Chat de Twitch:** apagado hasta que se escribe un canal en la bandeja (`twitch.txt`). Lee el chat por WebSocket, sin cuenta, y solo busca los comandos de `COMMANDS` en `twitch.rs`. Hace como mucho uno cada 5 segundos y nunca enseña texto del chat. Con las actualizaciones, son sus únicas conexiones a internet.
- **Publicar una versión:** subir `version` en `Cargo.toml`, ejecutar `dist.ps1` y crear el Release `vX.Y.Z` con `Finny-Setup.exe`, con ese nombre exacto.
- **Fotogramas:** 56×68, con 8 filas libres por arriba para saltar. En memoria van sin ampliar; se amplían al dibujarlos.
- **Personajes:** una carpeta por personaje en `characters/`, con sus PNG, su `icon.png` y un `character.toml` con el nombre que sale en el selector. `build.rs` los mete en el `.exe`: quien recibe Finny no tiene los PNG sueltos ni puede cambiarlos. Para añadir uno basta con copiar su carpeta y compilar, sin tocar código. Si el elegido falla al arrancar, sale el panda.
- **Dibujos:** los genera `py tools/draw/generate.py`, sin dependencias. Retoca los scripts y no los PNG, porque al generar se sobrescriben.
- **Distribución:** `dist.ps1` compila, copia todo a `dist/` y crea `Finny.zip` para compartir, sin nombre ni ajustes personales, y `Finny-Setup.exe` con NSIS (`installer.nsi`). Se instala en `%LOCALAPPDATA%\Programs\Finny`, solo para el usuario, y se publica en Releases de este repositorio. `build.rs` mete también en el `.exe` el icono `finny.ico`, que dibuja `tools/draw/app_icon.py`. El `.exe` incluye el runtime de C++. Al actualizar conserva `finny.toml` y lo que recuerda Finny.

## Regla de la música

Medido en Chrome el 2026-12-24: YouTube Music envía el álbum; YouTube normal lo deja vacío. Se aplica a cualquier aplicación que esté sonando, en este orden:

1. Spotify de escritorio: música.
2. Trae álbum: música.
3. El título tiene una palabra de `not_music_words`: no es música.
4. Canal «- Topic», «- Tema», VEVO o de la lista `channels`: música.
5. El título tiene una palabra de `title_words`: música.
6. Lo demás: no es música.

Spotify Web: el usuario confirmó que baila; no se registraron sus datos.

Sin medir: canales «Topic», anuncios e incógnito.

## Regla de los juegos

Windows avisa cuando cambia la ventana que está delante (`SetWinEventHook`). Solo se leen el nombre y la carpeta del ejecutable y el tamaño y estilo de la ventana. Si el antitrampas no deja abrir el proceso, el nombre sale de la lista de programas abiertos. Se decide en este orden (`game.rs`):

1. Está en `apps`, de los ajustes: es un juego. Por defecto, `java.exe` y `javaw.exe` por Minecraft.
2. Está en `not_games`, es un navegador instalado (`StartMenuInternet` en el registro) o está en `NOT_GAMES`: no lo es.
3. Es un juego si ocupa todo el monitor sin barra de título, si está en la carpeta de una tienda (Steam, Epic, Riot...), si lleva las marcas de un juego (el nombre `...-Shipping.exe` de Unreal, o los archivos de Unity, Steam o Epic en su carpeta), si es uno de los pocos que se conocen por su nombre o si Windows lo tiene en su lista de juegos (`HKCU\System\GameConfigStore`).

Se vuelve a mirar a los 2, 6, 15 y 30 segundos, hasta que resulta ser un juego: algunos tardan en ocupar la pantalla. Al salir, Finny espera 2 segundos antes de soltar el mando.

## Navegadores

Chrome y Opera GX envían título, artista y álbum. Edge no envía el álbum: ahí YouTube Music solo se reconoce por el título o el canal. Firefox está sin probar.

## Etapas

1. Finny quieto en la esquina, con fondo transparente.
2. Arrastrar, recordar la posición e icono de bandeja.
3. Animaciones y sueño.
4. Spotify, con un modo diagnóstico que muestra lo que envía cada aplicación.
5. Navegador: medir YouTube, YouTube Music y Spotify Web, y después fijar la regla.
6. Medición final en reposo, bailando y con un juego abierto.

Objetivo: menos de 20 MB de RAM y cerca del 0 % de CPU en reposo. Se mide en cada etapa.

## Límites conocidos

- Con un juego delante vuelve a ponerse encima en cada vuelta de la animación. Aun así, no se ve sobre juegos en pantalla completa exclusiva.
- Encima de un juego sin bordes puede añadir latencia o quitar FPS. Hay que medirlo.
- Los botones de un mando no suelen contar como actividad: fuera de un juego reconocido, Finny puede dormirse.
- Chromium marca todo como música y no envía la web de origen. Se perderán canciones sin álbum ni palabras clave, y algún vídeo puede colarse.

## Medición final (2026-12-24, versión release)

| Situación | CPU |
|---|---|
| Despierto | 16 ms en 30 s |
| Bailando | 16 ms en 30 s |
| Dormido | 31 ms en 78 s |
| Con Minecraft en primer plano | 16 ms en 80 s |

- RAM: unos 21 MB en total, de los que unos 3 MB son solo de Finny; el resto son sobre todo DLL compartidas de Windows. Supera por poco el objetivo de 20 MB.
- Sueño: se durmió a los 300,3 s de inactividad y despertó 0,94 s después de volver.
- FPS en Minecraft: el usuario no notó diferencia. No se midió con precisión.
- Con vídeo o jugando: 0 ms de CPU en 30 y 20 s; entre 22 y 23 MB de RAM en total.
- Tras 16 cambios de personaje: misma memoria propia (5,9 MB) y ningún objeto gráfico perdido. Abrir el menú sube la RAM total a unos 27 MB.
