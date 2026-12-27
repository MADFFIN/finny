use crate::{
    autostart, bubble,
    character::{self, Character},
    config::Config,
    dialogs, game,
    lang::{self, tr},
    media,
    music::Rules,
    party::{self, Costume},
    phrases::{self, Moment},
    position, show_error,
    sprite::Sprite,
    state::{self, Clicks, Reaction, Sound, State, Step, Strokes},
    tray, twitch,
    update::Updater,
    walk,
};
use std::{
    cell::{Cell, OnceCell, RefCell},
    collections::VecDeque,
    error::Error,
    fs,
    hash::{BuildHasher, Hasher, RandomState},
    path::{Path, PathBuf},
    sync::mpsc,
    time::{Duration, Instant},
};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::LibraryLoader::GetModuleHandleW,
        System::SystemInformation::{GetLocalTime, GetTickCount},
        UI::Accessibility::*,
        UI::HiDpi::*,
        UI::Input::KeyboardAndMouse::*,
        UI::Shell::{
            NIM_ADD, NIM_MODIFY, QUNS_ACCEPTS_NOTIFICATIONS, QUNS_RUNNING_D3D_FULL_SCREEN,
            SHQueryUserNotificationState,
        },
        UI::WindowsAndMessaging::*,
    },
    core::{PCWSTR, Result, w},
};

/// Clase de la ventana que recibe el ratón; `installer.nsi` la busca para cerrar Finny.
const CLASS: PCWSTR = w!("Finny");
/// Clase de la ventana que se ve. Lleva «Chrome» porque así OBS, en automático, la captura con
/// el método que respeta la transparencia.
const STAGE_CLASS: PCWSTR = w!("FinnyChrome");

/// Pasa al siguiente fotograma.
const TIMER_FRAME: usize = 1;
/// Mira si toca dormirse o despertar.
const TIMER_IDLE: usize = 2;
/// Vuelve a mirar si hay un juego delante, un rato después de cambiar de ventana.
const TIMER_GAME: usize = 3;
/// Milisegundos hasta cada vez que se vuelve a mirar la ventana de delante. La primera deja
/// margen para no soltar el mando si vuelves enseguida; las demás son para los juegos que tardan
/// en ocupar toda la pantalla.
const GAME_CHECKS_MS: [u32; 4] = [2000, 4000, 9000, 15000];
/// Quita la nube del saludo.
const TIMER_BUBBLE: usize = 4;
/// Toca hacer algo por su cuenta.
const TIMER_ACTION: usize = 5;

/// Deja de bailar porque se lo pidieron en el chat.
const TIMER_DANCE: usize = 6;
const DANCE_MS: u32 = 8000;
/// Mira si ya puede dar las gracias por lo siguiente.
const TIMER_THANKS: usize = 7;
/// Lo mínimo entre dos comandos del chat, para que uno muy rápido no lo vuelva loco.
const REQUEST_GAP: Duration = Duration::from_secs(5);

/// Lo mínimo entre dos paseos.
const WALK_GAP: Duration = Duration::from_secs(3 * 60);

/// Filas del dibujo, desde arriba, donde cuenta como acariciarle la cabeza.
const HEAD_ROWS: i32 = 44;

/// Llega del hilo multimedia cuando cambia lo que suena (`wparam` es un `Sound`).
const WM_SOUND: u32 = WM_APP + 2;
/// Hay una versión nueva descargada y comprobada.
const WM_UPDATE: u32 = WM_APP + 3;
/// El hilo del chat ha dejado algo en `App::notices`.
const WM_CHAT: u32 = WM_APP + 4;

struct App {
    character: RefCell<Character>,
    /// Donde se recuerda el personaje elegido.
    character_file: PathBuf,
    /// Cómo llamar al usuario. Si no existe, aún no se le ha preguntado.
    name_file: PathBuf,
    /// Su cumpleaños, en día y mes. Si no existe, no lo ha puesto.
    birthday_file: PathBuf,
    birthday: Cell<Option<party::Date>>,
    /// Si existe, el usuario ha apagado las actualizaciones.
    updates_off: PathBuf,
    updater: Option<Updater>,
    /// Canal de Twitch cuyo chat lee. Si no existe, no se conecta.
    twitch_file: PathBuf,
    twitch: RefCell<Option<twitch::Reader>>,
    notices: RefCell<Option<mpsc::Receiver<twitch::Notice>>>,
    /// Suscripciones y raids que aún no ha agradecido.
    thanks: RefCell<VecDeque<twitch::Thanks>>,
    /// El usuario acaba de poner el canal: hay que decirle que ya funciona.
    greet_chat: Cell<bool>,
    last_request: Cell<Option<Instant>>,
    /// Baila porque se lo han pedido, aunque no suene nada.
    dance: Cell<bool>,
    /// Una actualización espera a que no moleste.
    update_ready: Cell<bool>,
    last_phrase: Cell<Option<Instant>>,
    last_late: Cell<Option<Instant>>,
    /// Desde cuándo se usa el PC sin descansar.
    in_use_since: Cell<Instant>,
    /// Nube con lo que dice, mientras se ve, y dónde está contando desde la esquina de Finny.
    bubble: RefCell<Option<(POINT, Sprite)>>,
    /// La ventana que se ve, con Finny y su nube juntos para que OBS capture los dos. Deja pasar
    /// el ratón: lo recibe `hwnd`, que está justo debajo y es casi invisible.
    stage: Cell<HWND>,
    /// Hay una ventana abierta preguntando algo.
    asking: Cell<bool>,
    /// Píxeles de pantalla por cada píxel del dibujo.
    scale: Cell<usize>,
    /// El tamaño elegido en el menú. Si no existe, vale el de `finny.toml`.
    size_file: PathBuf,
    language_file: PathBuf,
    sleep_after: Duration,
    state: Cell<State>,
    /// El estado que se ve: tarda en llegar a `state` lo que tarda en sacar o guardar las cosas.
    pose: Cell<State>,
    step: Cell<Option<Step>>,
    /// Lo que hace un momento en vez de la animación de su estado.
    reaction: Cell<Option<Reaction>>,
    clicks: Cell<Clicks>,
    strokes: Cell<Strokes>,
    /// Lo último que hizo por su cuenta.
    last_action: Cell<Option<Reaction>>,
    /// Si existe, el usuario no quiere que pasee.
    walk_off: PathBuf,
    last_walk: Cell<Instant>,
    /// Hasta qué `left` va de paseo. Se vacía al volver a su sitio.
    walk: Cell<Option<i32>>,
    /// El fotograma que se ve, ya ampliado y con el disfraz, y lo que este añade por arriba.
    shown: RefCell<Sprite>,
    above: Cell<usize>,
    /// El disfraz de hoy, si hay fiesta.
    costume: RefCell<Option<Costume>>,
    /// Fotogramas vistos de la animación actual; sigue contando al repetirse.
    frame: Cell<usize>,
    sound: Cell<Sound>,
    games: game::Detector,
    /// Veces que se ha vuelto a mirar la ventana de delante.
    game_checks: Cell<usize>,
    gaming: Cell<bool>,
    /// El juego de delante es de los que tapan a Finny en pantalla completa exclusiva.
    may_hide: Cell<bool>,
    /// Ventana del juego que lo está tapando, para avisar cuando se cierre.
    hidden_by: Cell<Option<HWND>>,
    /// Existe si ya dio ese aviso: solo lo da una vez.
    tip_file: PathBuf,
    hwnd: Cell<HWND>,
    position_file: PathBuf,
    /// Dónde lo dejó el usuario; `None` si nunca lo ha movido.
    saved: Cell<Option<POINT>>,
    /// Punto del recuadro por el que está agarrado mientras se arrastra.
    grab: Cell<Option<POINT>>,
    /// El ratón se ha movido lo bastante para que no sea un simple clic.
    dragging: Cell<bool>,
    /// Mensaje que manda el Explorador al (re)iniciarse.
    taskbar_created: u32,
}

thread_local! {
    static APP: OnceCell<App> = const { OnceCell::new() };
}

/// Crea la ventana de Finny y atiende sus mensajes hasta que se cierra.
pub fn run(config: Config, root: &Path) -> std::result::Result<(), Box<dyn Error>> {
    let character_file = root.join("character.txt");
    let position_file = root.join("position.txt");
    let character = Character::load_saved(&character_file)?;
    let size_file = root.join("size.txt");
    let birthday_file = root.join("birthday.txt");
    let scale = saved_size(&size_file).unwrap_or(config.scale);
    unsafe {
        let first = &character.animation(State::Awake).frames[0];
        let (width, height) = ((first.width * scale) as i32, (first.height * scale) as i32);
        let saved = position::load(&position_file);
        let app = App {
            character: RefCell::new(character),
            character_file,
            name_file: root.join("name.txt"),
            birthday: Cell::new(party::date(
                &fs::read_to_string(&birthday_file).unwrap_or_default(),
            )),
            birthday_file,
            updater: Updater::new(root, &root.join("updates_off.txt")),
            updates_off: root.join("updates_off.txt"),
            twitch_file: root.join("twitch.txt"),
            twitch: RefCell::new(None),
            notices: RefCell::new(None),
            thanks: RefCell::default(),
            greet_chat: Cell::new(false),
            last_request: Cell::new(None),
            dance: Cell::new(false),
            update_ready: Cell::new(false),
            last_phrase: Cell::new(None),
            last_late: Cell::new(None),
            in_use_since: Cell::new(Instant::now()),
            bubble: RefCell::new(None),
            stage: Cell::default(),
            asking: Cell::new(false),
            scale: Cell::new(scale),
            size_file,
            language_file: root.join("language.txt"),
            sleep_after: config.sleep_after(),
            state: Cell::new(State::Awake),
            pose: Cell::new(State::Awake),
            step: Cell::new(None),
            reaction: Cell::new(None),
            clicks: Cell::default(),
            strokes: Cell::default(),
            last_action: Cell::new(None),
            walk_off: root.join("walk_off.txt"),
            last_walk: Cell::new(Instant::now()),
            walk: Cell::new(None),
            frame: Cell::new(0),
            shown: RefCell::new(Sprite::blank(0, 0)),
            above: Cell::new(0),
            costume: RefCell::new(None),
            sound: Cell::new(Sound::Silence),
            games: game::Detector::new(config.games),
            game_checks: Cell::new(0),
            gaming: Cell::new(false),
            may_hide: Cell::new(false),
            hidden_by: Cell::new(None),
            tip_file: root.join("fullscreen_tip.txt"),
            hwnd: Cell::default(),
            saved: Cell::new(saved),
            position_file,
            grab: Cell::new(None),
            dragging: Cell::new(false),
            taskbar_created: RegisterWindowMessageW(w!("TaskbarCreated")),
        };
        APP.with(|cell| cell.set(app).ok().expect("run se llama una sola vez"));

        // Sin esto Windows reescala la ventana y los píxeles salen borrosos.
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2)?;

        let instance = GetModuleHandleW(None)?.into();
        let class = WNDCLASSW {
            lpfnWndProc: Some(wndproc),
            hInstance: instance,
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            lpszClassName: CLASS,
            ..Default::default()
        };
        let stage_class = WNDCLASSW {
            lpfnWndProc: Some(stage_proc),
            hInstance: instance,
            lpszClassName: STAGE_CLASS,
            ..Default::default()
        };
        if RegisterClassW(&class) == 0 || RegisterClassW(&stage_class) == 0 {
            return Err(windows::core::Error::from_thread().into());
        }

        let start = home(saved, width, height)?;
        let hwnd = CreateWindowExW(
            // NOACTIVATE: nunca roba el foco. TOOLWINDOW: no sale en la barra de tareas ni en Alt+Tab.
            WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
            CLASS,
            w!("Finny"),
            WS_POPUP,
            start.x,
            start.y,
            width,
            height,
            None,
            None,
            Some(instance),
            None,
        )?;
        let stage = CreateWindowExW(
            // TRANSPARENT: deja pasar el ratón. Sin TOOLWINDOW, que la escondería de OBS.
            WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_NOACTIVATE,
            STAGE_CLASS,
            w!("Finny"),
            WS_POPUP,
            0,
            0,
            0,
            0,
            Some(hwnd), // va siempre encima de ella y se cierra con ella
            None,
            Some(instance),
            None,
        )?;
        with_app(|app| {
            app.hwnd.set(hwnd);
            app.stage.set(stage);
            app.gaming.set(game_in_front(app));
            change_costume(app);
            show_frame(hwnd, app, 0);
            schedule_action(hwnd, app, state::next_wait(random()));
            update_state(hwnd, app);
            tray::set_icon(hwnd, app.character.borrow().icon, NIM_ADD);
        });
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        let _ = ShowWindow(stage, SW_SHOWNOACTIVATE);
        watch_sound(hwnd, config.music);
        // Windows avisa en este mismo hilo cada vez que otra ventana pasa delante.
        SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_FOREGROUND,
            None,
            Some(on_foreground),
            0,
            0,
            WINEVENT_OUTOFCONTEXT,
        );
        with_app(|app| {
            read_chat(hwnd, app);
            let updated = app.updater.as_ref().is_some_and(|updater| {
                let hwnd = hwnd.0 as usize;
                updater.watch(move || {
                    let hwnd = HWND(hwnd as *mut _);
                    let _ = PostMessageW(Some(hwnd), WM_UPDATE, WPARAM(0), LPARAM(0));
                });
                updater.just_updated()
            });
            if updated {
                say(hwnd, app, tr("¡Me he actualizado!", "I'm up to date!"));
            } else {
                welcome(hwnd, app);
            }
        });

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
            DispatchMessageW(&msg);
        }
        Ok(())
    }
}

/// Cambia de personaje al momento y lo recuerda para la próxima vez.
unsafe fn switch_character(
    hwnd: HWND,
    app: &App,
    id: &str,
) -> std::result::Result<(), Box<dyn Error>> {
    let character = Character::load(id)?;
    unsafe {
        tray::set_icon(hwnd, character.icon, NIM_MODIFY);
        app.character.replace(character);
        app.reaction.set(None);
        show_frame(hwnd, app, 0);
        // Puede tener otro tamaño: que siga entero en su sitio.
        go_home(hwnd, app)?;
    }
    fs::write(&app.character_file, id)
        .map_err(|e| format!("{}: {e}", tr("No puedo recordarlo", "I can't remember it")).into())
}

/// Saluda. La primera vez pregunta antes el nombre y la mascota.
unsafe fn welcome(hwnd: HWND, app: &App) {
    unsafe {
        if !app.name_file.exists() {
            say(hwnd, app, tr("¡Hola! Soy Finny", "Hi! I'm Finny"));
            let name = ask(app, || dialogs::ask_name(hwnd, "")).unwrap_or_default();
            if !IsWindow(Some(hwnd)).as_bool() {
                return; // se ha cerrado Finny, no la pregunta: que la repita la próxima vez
            }
            // Cerrar la ventana también es una respuesta: no se vuelve a preguntar.
            save_name(app, &name);
            let hello = tr("¡Encantado", "Nice to meet you");
            let question = tr("¿Qué mascota quieres?", "Which pet do you want?");
            let heading = if name.is_empty() {
                format!("{hello}! {question}")
            } else {
                format!("{hello}, {name}! {question}")
            };
            choose_character(hwnd, app, &heading);
        }
        greet(hwnd, app);
    }
}

unsafe fn greet(hwnd: HWND, app: &App) {
    let hour = unsafe { GetLocalTime() }.wHour;
    let hello = app.costume.borrow().as_ref().map(|c| c.party.hello());
    let text = phrases::greeting(hour, &load_name(app), hello, random());
    unsafe {
        // Aunque suene algo: si no, quien pase el día con música no vería el pastel.
        let free =
            !app.gaming.get() && app.state.get() != State::Asleep && app.reaction.get().is_none();
        if is_birthday(app) && free {
            react(hwnd, app, Reaction::Eating);
        }
        say(hwnd, app, &text);
    }
}

fn is_birthday(app: &App) -> bool {
    let costume = app.costume.borrow();
    costume.as_ref().is_some_and(|c| c.party.is_birthday())
}

fn load_name(app: &App) -> String {
    let text = fs::read_to_string(&app.name_file).unwrap_or_default();
    let line = text.lines().next().unwrap_or_default().trim();
    line.chars().take(dialogs::MAX_NAME).collect()
}

fn save_name(app: &App, name: &str) {
    if let Err(error) = fs::write(&app.name_file, name) {
        show_error(&format!(
            "{}: {error}",
            tr("No puedo recordar el nombre", "I can't remember the name")
        ));
    }
}

/// Dice algo propio del momento, si toca. Devuelve si lo ha dicho.
unsafe fn chat(hwnd: HWND, app: &App, moment: Moment) -> bool {
    let random = random();
    let since = app.last_phrase.get().map(|last| last.elapsed());
    if app.gaming.get() || !moment.speaks(since, random) {
        return false;
    }
    if !moment.is_answer() {
        app.last_phrase.set(Some(Instant::now()));
    }
    let text = match &*app.costume.borrow() {
        // La mitad de los clics. Con otros bits: los bajos deciden si habla y los altos, qué dice.
        Some(costume) if moment == Moment::Click && random & 1 << 16 != 0 => {
            costume.party.phrase(random >> 32)
        }
        // Come pastel, no lo de siempre.
        Some(costume) if moment == Moment::Eating && costume.party.is_birthday() => {
            costume.party.phrase(random >> 32)
        }
        _ => moment.phrase(app.character.borrow().id, random),
    };
    unsafe { say(hwnd, app, text) };
    true
}

/// Avisos de descanso. Se miran al hacer algo por su cuenta: no necesitan otro temporizador.
unsafe fn advise(hwnd: HWND, app: &App) {
    unsafe {
        let long = |since: Instant| since.elapsed() >= phrases::LONG_USE;
        if phrases::is_late(GetLocalTime().wHour) && app.last_late.get().is_none_or(long) {
            if chat(hwnd, app, Moment::Late) {
                app.last_late.set(Some(Instant::now()));
            }
        } else if long(app.in_use_since.get()) && chat(hwnd, app, Moment::Rest) {
            app.in_use_since.set(Instant::now());
        }
    }
}

/// Se actualiza si hay algo descargado y no interrumpe nada.
fn try_update(app: &App) {
    let busy = app.asking.get() || app.grab.get().is_some();
    if busy || !state::can_restart(app.state.get()) || !app.update_ready.take() {
        return;
    }
    if let Some(Err(error)) = app.updater.as_ref().map(Updater::install) {
        eprintln!("no se pudo actualizar: {error}");
    }
}

/// Las opciones apagadas son un archivo vacío junto a los demás ajustes.
fn toggle(off_file: &Path) {
    let result = if off_file.exists() {
        fs::remove_file(off_file)
    } else {
        fs::write(off_file, "")
    };
    if let Err(error) = result {
        show_error(&format!(
            "{}: {error}",
            tr("No puedo guardar el cambio", "I can't save the change")
        ));
    }
}

/// Enseña un texto en una nube durante unos segundos, salvo si hay un juego delante.
unsafe fn say(hwnd: HWND, app: &App, text: &str) {
    if !app.gaming.get() {
        unsafe { say_anyway(hwnd, app, text) };
    }
}

/// Como `say`, pero también con un juego delante.
unsafe fn say_anyway(hwnd: HWND, app: &App, text: &str) {
    unsafe {
        hide_bubble(hwnd, app);
        let mut finny = RECT::default();
        if GetWindowRect(hwnd, &mut finny).is_err() {
            return;
        }
        let corner = (finny.left, finny.top);
        // Pegada a la cabeza, no al hueco que deja el recuadro para saltar.
        let character = app.character.borrow();
        let headroom = match &*app.costume.borrow() {
            Some(costume) => costume.headroom(character.small_hat),
            None => character.animation(State::Awake).headroom() as i32,
        };
        finny.top += headroom * app.scale.get() as i32;
        let area = monitor_area(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST));
        match bubble::compose(finny, area, text, bubble_scale(app)) {
            Ok((place, cloud)) => {
                let place = POINT {
                    x: place.x - corner.0,
                    y: place.y - corner.1,
                };
                app.bubble.replace(Some((place, cloud)));
                SetTimer(Some(hwnd), TIMER_BUBBLE, 5000, None);
                paint_stage(hwnd, app);
            }
            Err(error) => eprintln!("no se pudo saludar: {error}"),
        }
    }
}

unsafe fn hide_bubble(hwnd: HWND, app: &App) {
    if app.bubble.take().is_some() {
        unsafe {
            let _ = KillTimer(Some(hwnd), TIMER_BUBBLE);
            paint_stage(hwnd, app);
        }
    }
}

fn bubble_scale(app: &App) -> usize {
    app.scale.get().clamp(2, 4)
}

/// Dibuja a Finny y su nube en la ventana que se ve.
unsafe fn paint_stage(hwnd: HWND, app: &App) {
    let mut finny = RECT::default();
    if unsafe { GetWindowRect(hwnd, &mut finny) }.is_err() {
        return;
    }
    let shown = app.shown.borrow();
    let bubble = app.bubble.borrow();
    // El hueco para la nube está siempre, a los cuatro lados: si la ventana cambiara de tamaño
    // al hablar, Finny daría un salto en OBS.
    let (mut wide, mut high) = bubble::usual_size(bubble_scale(app));
    if let Some((_, cloud)) = &*bubble {
        (wide, high) = (wide.max(cloud.width), high.max(cloud.height));
    }
    let above = app.above.get();
    let (left, top) = (wide.saturating_sub(shown.width), high);
    let mut stage = Sprite::blank(shown.width + 2 * left, shown.height - above + 2 * top);
    stage.put(&shown, left as i32, top as i32 - above as i32);
    if let Some((place, cloud)) = &*bubble {
        let x = (left as i32 + place.x).clamp(0, (stage.width - cloud.width) as i32);
        let y = (top as i32 + place.y).clamp(0, (stage.height - cloud.height) as i32);
        stage.put(cloud, x, y);
    }
    let corner = POINT {
        x: finny.left - left as i32,
        y: finny.top - top as i32,
    };
    if let Err(error) = unsafe { draw(app.stage.get(), &stage, Some(corner), 255) } {
        eprintln!("no se pudo dibujar: {error}");
    }
}

/// Mientras `question` espera respuesta, el icono de la bandeja no abre el menú.
fn ask<T>(app: &App, question: impl FnOnce() -> T) -> T {
    app.asking.set(true);
    let answer = question();
    app.asking.set(false);
    answer
}

unsafe fn choose_character(hwnd: HWND, app: &App, heading: &str) {
    let entries = character::list();
    let current = app.character.borrow().id;
    let chosen = unsafe {
        let scale = dialogs::preview_scale(hwnd);
        let previews: Vec<_> = entries
            .iter()
            .map(|entry| character::preview(entry.id, scale))
            .collect();
        ask(app, || {
            dialogs::pick_character(hwnd, heading, &entries, &previews, current)
        })
    };
    let Some(entry) = chosen.map(|index| &entries[index]) else {
        return;
    };
    if entry.id != current
        && let Err(error) = unsafe { switch_character(hwnd, app, entry.id) }
    {
        show_error(&format!(
            "{} «{}»: {error}",
            tr("Problema con", "Problem with"),
            entry.name
        ));
    }
}

/// Abre el menú de la bandeja y hace lo que se elija.
unsafe fn open_menu(hwnd: HWND, app: &App) {
    unsafe {
        if app.asking.get() {
            let _ = SetForegroundWindow(GetLastActivePopup(hwnd));
            return;
        }
        let autostart = autostart::is_enabled();
        let options = tray::Options {
            twitch: app.twitch.borrow().is_some(),
            size: app.scale.get(),
            walk: !app.walk_off.exists(),
            autostart,
            updates: app.updater.as_ref().map(|_| !app.updates_off.exists()),
        };
        match tray::show_menu(hwnd, options) {
            Ok(Some(tray::Choice::Character)) => choose_character(
                hwnd,
                app,
                tr("¿Qué mascota quieres?", "Which pet do you want?"),
            ),
            Ok(Some(tray::Choice::Name)) => {
                let current = load_name(app);
                if let Some(name) = ask(app, || dialogs::ask_name(hwnd, &current)) {
                    save_name(app, &name);
                    greet(hwnd, app);
                }
            }
            Ok(Some(tray::Choice::Birthday)) => choose_birthday(hwnd, app),
            Ok(Some(tray::Choice::Twitch)) => choose_channel(hwnd, app),
            Ok(Some(tray::Choice::Autostart)) => {
                if let Err(error) = autostart::set(!autostart) {
                    show_error(&format!(
                        "{}: {error}",
                        tr(
                            "No puedo cambiar el arranque",
                            "I can't change the startup setting"
                        )
                    ));
                }
            }
            Ok(Some(tray::Choice::Size(scale))) => {
                if let Err(error) = resize(hwnd, app, scale) {
                    let problem = tr("No puedo cambiar el tamaño", "I can't change the size");
                    show_error(&format!("{problem}: {error}"));
                }
            }
            Ok(Some(tray::Choice::Language(english))) => {
                if let Err(error) = lang::save(&app.language_file, english) {
                    let problem = tr(
                        "No puedo recordar el idioma",
                        "I can't remember the language",
                    );
                    show_error(&format!("{problem}: {error}"));
                }
                greet(hwnd, app);
            }
            Ok(Some(tray::Choice::Walk)) => toggle(&app.walk_off),
            Ok(Some(tray::Choice::Updates)) => toggle(&app.updates_off),
            Ok(Some(tray::Choice::Exit)) => {
                let _ = DestroyWindow(hwnd);
            }
            Ok(None) | Err(_) => {}
        }
    }
}

/// Pregunta el cumpleaños y lo recuerda; vacío, lo olvida.
unsafe fn choose_birthday(hwnd: HWND, app: &App) {
    let current = fs::read_to_string(&app.birthday_file).unwrap_or_default();
    let Some(text) = ask(app, || unsafe {
        dialogs::ask_birthday(hwnd, current.trim())
    }) else {
        return;
    };
    let birthday = party::date(&text);
    if birthday.is_none() && !text.is_empty() {
        show_error(tr(
            "No entiendo esa fecha. Escribe el día y el mes, como 25/12.",
            "I don't understand that date. Type the day and the month, like 25/12.",
        ));
        return;
    }
    let saved = match birthday {
        Some((month, day)) => fs::write(&app.birthday_file, format!("{day}/{month}")),
        None if app.birthday_file.exists() => fs::remove_file(&app.birthday_file),
        None => Ok(()),
    };
    if let Err(error) = saved {
        show_error(&format!(
            "{}: {error}",
            tr("No puedo recordar la fecha", "I can't remember the date")
        ));
        return;
    }
    app.birthday.set(birthday);
    unsafe {
        change_costume(app);
        show_frame(hwnd, app, app.frame.get());
        if is_birthday(app) {
            greet(hwnd, app);
        } else if let Some(date) = birthday {
            let noted = tr("¡Apuntado!", "Got it!");
            say(hwnd, app, &format!("{noted} {}", party::spell(date)));
        }
    }
}

/// Pregunta el canal y empieza a leerlo; vacío, deja de leer.
unsafe fn choose_channel(hwnd: HWND, app: &App) {
    let current = fs::read_to_string(&app.twitch_file).unwrap_or_default();
    let Some(text) = ask(app, || unsafe {
        dialogs::ask_channel(hwnd, current.trim())
    }) else {
        return;
    };
    let channel = twitch::channel(&text);
    if channel.is_none() && !text.is_empty() {
        show_error(tr(
            "Eso no parece un canal de Twitch. Escribe solo su nombre.",
            "That doesn't look like a Twitch channel. Type only its name.",
        ));
        return;
    }
    let saved = match &channel {
        Some(channel) => fs::write(&app.twitch_file, channel),
        None if app.twitch_file.exists() => fs::remove_file(&app.twitch_file),
        None => Ok(()),
    };
    if let Err(error) = saved {
        show_error(&format!(
            "{}: {error}",
            tr("No puedo recordar el canal", "I can't remember the channel")
        ));
        return;
    }
    app.greet_chat.set(channel.is_some());
    read_chat(hwnd, app);
}

/// Se conecta al chat del canal guardado, si hay uno, y deja el que leía.
fn read_chat(hwnd: HWND, app: &App) {
    let text = fs::read_to_string(&app.twitch_file).unwrap_or_default();
    let hwnd = hwnd.0 as usize;
    let reader = twitch::channel(&text).map(|channel| {
        let (sender, receiver) = mpsc::channel();
        app.notices.replace(Some(receiver));
        twitch::watch(channel, move |notice| {
            // Falla si ya se lee otro canal: este aviso sobra.
            let _ = sender.send(notice);
            let hwnd = HWND(hwnd as *mut _);
            let _ = unsafe { PostMessageW(Some(hwnd), WM_CHAT, WPARAM(0), LPARAM(0)) };
        })
    });
    app.twitch.replace(reader);
}

/// Atiende lo que ha dejado el hilo del chat.
unsafe fn read_notices(hwnd: HWND, app: &App) {
    let next = || app.notices.borrow().as_ref()?.try_recv().ok();
    while let Some(notice) = next() {
        unsafe {
            match notice {
                twitch::Notice::Joined if app.greet_chat.take() => say(
                    hwnd,
                    app,
                    tr("¡Ya leo tu chat!", "I can read your chat now!"),
                ),
                twitch::Notice::Joined => {}
                twitch::Notice::Request(request) => obey(hwnd, app, request),
                twitch::Notice::Thanks(thanks) => {
                    app.thanks.borrow_mut().push_back(thanks);
                    thank(hwnd, app);
                }
            }
        }
    }
}

/// Da las gracias por lo primero de la cola, también jugando: es cuando se está en directo.
/// Si está ocupado o hablando, lo deja para dentro de un momento.
unsafe fn thank(hwnd: HWND, app: &App) {
    let busy = app.bubble.borrow().is_some()
        || app.reaction.get().is_some()
        || app.step.get().is_some()
        || app.grab.get().is_some();
    let next = if busy {
        None
    } else {
        app.thanks.borrow_mut().pop_front()
    };
    unsafe {
        if let Some(thanks) = next {
            react(hwnd, app, thanks.reaction());
            say_anyway(hwnd, app, &thanks.text());
        }
        if app.thanks.borrow().is_empty() {
            let _ = KillTimer(Some(hwnd), TIMER_THANKS);
        } else {
            SetTimer(Some(hwnd), TIMER_THANKS, 500, None);
        }
    }
}

/// Hace lo que le piden en el chat, si no está ocupado con otra cosa.
unsafe fn obey(hwnd: HWND, app: &App, request: twitch::Request) {
    let recent = |last: Instant| last.elapsed() < REQUEST_GAP;
    let busy = app.reaction.get().is_some()
        || app.step.get().is_some()
        || app.dance.get()
        || app.grab.get().is_some();
    if busy || app.last_request.get().is_some_and(recent) {
        return;
    }
    app.last_request.set(Some(Instant::now()));
    unsafe {
        match request {
            twitch::Request::Dance => {
                app.dance.set(true);
                SetTimer(Some(hwnd), TIMER_DANCE, DANCE_MS, None);
                update_state(hwnd, app);
            }
            twitch::Request::Do(reaction) => {
                react(hwnd, app, reaction);
                if reaction == Reaction::Waving {
                    say(hwnd, app, tr("¡Hola, chat!", "Hi, chat!"));
                }
            }
        }
    }
}

/// Sitio de Finny: donde lo dejó el usuario o, si ese monitor ya no está, la esquina.
unsafe fn home(saved: Option<POINT>, width: i32, height: i32) -> Result<POINT> {
    if let Some(p) = saved {
        let rect = RECT {
            left: p.x,
            top: p.y,
            right: p.x + width,
            bottom: p.y + height,
        };
        let monitor = unsafe { MonitorFromRect(&rect, MONITOR_DEFAULTTONULL) };
        if !monitor.is_invalid() {
            return Ok(position::clamp(rect, unsafe { monitor_area(monitor) }));
        }
    }
    unsafe { bottom_right(width, height) }
}

unsafe fn monitor_area(monitor: HMONITOR) -> RECT {
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    let _ = unsafe { GetMonitorInfoW(monitor, &mut info) };
    info.rcMonitor
}

unsafe fn move_to(hwnd: HWND, app: &App, p: POINT) {
    let flags = SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE;
    unsafe {
        let _ = SetWindowPos(hwnd, None, p.x, p.y, 0, 0, flags);
        paint_stage(hwnd, app);
    }
}

unsafe fn go_home(hwnd: HWND, app: &App) -> Result<()> {
    unsafe {
        let mut rect = RECT::default();
        GetWindowRect(hwnd, &mut rect)?;
        let (width, height) = (rect.right - rect.left, rect.bottom - rect.top);
        // Se acabó el paseo.
        app.walk.set(None);
        if app.reaction.get().is_some_and(Reaction::is_walking) {
            app.reaction.set(None);
        }
        move_to(hwnd, app, home(app.saved.get(), width, height)?);
        Ok(())
    }
}

/// Al soltarlo: que quede entero en un monitor y, si se ha movido, recordar el sitio.
unsafe fn drop_here(hwnd: HWND, app: &App) -> Result<()> {
    unsafe {
        let mut rect = RECT::default();
        GetWindowRect(hwnd, &mut rect)?;
        let monitor = MonitorFromRect(&rect, MONITOR_DEFAULTTONEAREST);
        let p = position::clamp(rect, monitor_area(monitor));
        move_to(hwnd, app, p);
        // Un clic sin arrastrar no debe fijar la posición.
        let (width, height) = (rect.right - rect.left, rect.bottom - rect.top);
        if p != home(app.saved.get(), width, height)? {
            app.saved.set(Some(p));
            if let Err(error) = position::save(&app.position_file, p) {
                eprintln!("no se pudo guardar la posición: {error}");
            }
        }
        Ok(())
    }
}

/// Esquina inferior derecha del monitor principal, sin tapar una barra de tareas fija.
unsafe fn bottom_right(width: i32, height: i32) -> Result<POINT> {
    let mut area = RECT::default();
    unsafe {
        SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some(&raw mut area as _),
            Default::default(),
        )?
    };
    Ok(POINT {
        x: area.right - width,
        y: area.bottom - height,
    })
}

/// El tamaño guardado en `file`, si hay uno válido.
fn saved_size(file: &Path) -> Option<usize> {
    let size = fs::read_to_string(file).ok()?.trim().parse().ok()?;
    (1..=16).contains(&size).then_some(size)
}

/// Cambia el tamaño sin mover los pies del sitio y lo recuerda para la próxima vez.
unsafe fn resize(hwnd: HWND, app: &App, scale: usize) -> std::result::Result<(), Box<dyn Error>> {
    if scale == app.scale.get() {
        return Ok(());
    }
    unsafe {
        let (mut old, mut new) = (RECT::default(), RECT::default());
        if app.walk.get().is_some() {
            go_home(hwnd, app)?; // si no, se recordaría el sitio al que ha ido de paseo
        }
        GetWindowRect(hwnd, &mut old)?;
        hide_bubble(hwnd, app);
        app.scale.set(scale);
        show_frame(hwnd, app, app.frame.get());
        if app.saved.get().is_some() {
            GetWindowRect(hwnd, &mut new)?;
            let grown = new.right - new.left - (old.right - old.left);
            let p = POINT {
                x: old.left - grown / 2,
                y: old.bottom - (new.bottom - new.top),
            };
            move_to(hwnd, app, p);
            drop_here(hwnd, app)?;
        } else {
            go_home(hwnd, app)?;
        }
    }
    Ok(fs::write(&app.size_file, scale.to_string())?)
}

/// Se pone el disfraz de hoy o se lo quita. Devuelve si hay que felicitar: ha empezado el
/// cumpleaños, u otra fiesta con el disfraz puesto.
unsafe fn change_costume(app: &App) -> bool {
    let today = unsafe { GetLocalTime() };
    let party = party::on(today.wYear, today.wMonth, today.wDay, app.birthday.get());
    let before = app.costume.borrow().as_ref().map(|costume| costume.party);
    if party == before {
        return false;
    }
    let frames = app.character.borrow().cheering.frames.len();
    let costume = party.map(|party| Costume::load(party, frames)).transpose();
    app.costume.replace(costume.unwrap_or_else(|error| {
        eprintln!("no se pudo disfrazar: {error}");
        None
    }));
    party.is_some_and(|party| party.is_birthday() || before.is_some())
}

/// Dibuja un fotograma de la animación actual y programa el siguiente.
unsafe fn show_frame(hwnd: HWND, app: &App, mut index: usize) {
    let character = app.character.borrow();
    let costume = app.costume.borrow();
    let reaction_of = |reaction| match reaction {
        Reaction::Happy if costume.is_some() => &character.cheering,
        Reaction::Eating if costume.as_ref().is_some_and(|c| c.party.is_birthday()) => {
            &character.cake
        }
        _ => character.reaction(reaction),
    };
    if let Some(reaction) = app.reaction.get() {
        let reacting = reaction_of(reaction);
        let end = reaction.rounds().map(|n| n * reacting.frames.len());
        // Sigue mientras lo sigan acariciando.
        let petting =
            reaction == Reaction::Petted && app.strokes.get().petting(unsafe { GetTickCount() });
        if end.is_some_and(|end| index >= end) && !petting {
            app.reaction.set(None);
            index = 0;
        }
    }
    if let Some(goal) = app.walk.get()
        && unsafe { walk_on(hwnd, app, goal) }
    {
        index = 0;
    }
    let mut back = false;
    let animation = if let Some(reaction) = app.reaction.get() {
        reaction_of(reaction)
    } else {
        loop {
            let Some(step) = app.step.get() else {
                app.step
                    .set(state::next_step(app.pose.get(), app.state.get()));
                if app.step.get().is_none() {
                    break character.animation(app.pose.get());
                }
                index = 0;
                continue;
            };
            match character.transition(step.item) {
                Some(animation) if index < animation.frames.len() => {
                    back = step.back;
                    break animation;
                }
                _ => {
                    app.pose.set(step.to);
                    app.step.set(None);
                    index = 0;
                    // Habla al acabar: la nube taparía lo que saca por encima de la cabeza.
                    let moment = match step.to {
                        State::Dancing => Some(Moment::Music),
                        State::Watching => Some(Moment::Video),
                        _ => None,
                    };
                    if let Some(moment) = moment
                        && step.to == app.state.get()
                    {
                        unsafe { chat(hwnd, app, moment) };
                    }
                }
            }
        }
    };
    app.frame.set(index);
    let mut index = index % animation.frames.len();
    let mut duration_ms = animation.durations_ms[index];
    if back {
        index = animation.frames.len() - 1 - index;
        duration_ms = animation.durations_ms[index] * 7 / 10;
    }
    let frame = &animation.frames[index];
    let scale = app.scale.get();
    unsafe {
        let sprite = Sprite::scaled(&frame.pixels, frame.width, scale);
        // Con 0 no recibiría el ratón.
        if let Err(error) = draw(hwnd, &sprite, None, 1) {
            eprintln!("no se pudo dibujar: {error}");
        }
        let (sprite, above) = match &*costume {
            Some(costume) => {
                let falling = std::ptr::eq(animation, &character.cheering).then_some(index);
                let head = animation.heads[index];
                let (dressed, above) = costume.dress(frame, head, character.small_hat, falling);
                let sprite = Sprite::scaled(&dressed.pixels, dressed.width, scale);
                (sprite, above * scale)
            }
            None => (sprite, 0),
        };
        app.shown.replace(sprite);
        app.above.set(above);
        paint_stage(hwnd, app);
        // Algunos juegos también se ponen siempre encima, y a veces bastante después de abrirse:
        // vuelve a subir cada vez que se repite la animación.
        if index == 0 && app.gaming.get() {
            let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
            let _ = SetWindowPos(hwnd, Some(HWND_TOPMOST), 0, 0, 0, 0, flags);
            note_hidden(app);
        }
        if animation.frames.len() > 1 {
            SetTimer(Some(hwnd), TIMER_FRAME, duration_ms, None);
        } else {
            let _ = KillTimer(Some(hwnd), TIMER_FRAME);
        }
    }
}

unsafe fn react(hwnd: HWND, app: &App, reaction: Reaction) {
    app.reaction.set(Some(reaction));
    // Reacciona con las manos vacías: después vuelve a sacar lo que usaba.
    app.pose.set(State::Awake);
    app.step.set(None);
    unsafe { show_frame(hwnd, app, 0) };
}

/// Solo hace cosas por su cuenta si está despierto: en otro estado no gasta ni el temporizador.
unsafe fn schedule_action(hwnd: HWND, app: &App, wait_ms: u32) {
    unsafe {
        if app.state.get() == State::Awake {
            SetTimer(Some(hwnd), TIMER_ACTION, wait_ms, None);
        } else {
            let _ = KillTimer(Some(hwnd), TIMER_ACTION);
        }
    }
}

/// Sale a pasear si ya toca y no molesta. Devuelve si ha salido.
unsafe fn start_walk(hwnd: HWND, app: &App) -> bool {
    let busy = app.walk.get().is_some()
        || app.bubble.borrow().is_some()
        || app.asking.get()
        || app.grab.get().is_some();
    if busy || app.last_walk.get().elapsed() < WALK_GAP || app.walk_off.exists() {
        return false;
    }
    let (mut finny, mut mouse) = (RECT::default(), POINT::default());
    unsafe {
        // Con algo a pantalla completa, Windows no acepta avisos.
        let quiet = SHQueryUserNotificationState().is_ok_and(|s| s != QUNS_ACCEPTS_NOTIFICATIONS);
        if quiet || GetWindowRect(hwnd, &mut finny).is_err() || GetCursorPos(&mut mouse).is_err() {
            return false;
        }
        let area = monitor_area(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST));
        let pace = walk::PACE * app.scale.get() as i32;
        let Some(goal) = walk::goal(finny, area, mouse, pace, random()) else {
            return false;
        };
        app.walk.set(Some(goal));
        app.last_walk.set(Instant::now());
        react(hwnd, app, toward(goal - finny.left));
    }
    true
}

fn toward(distance: i32) -> Reaction {
    if distance < 0 {
        Reaction::WalkingLeft
    } else {
        Reaction::WalkingRight
    }
}

/// Da un paso hacia `goal`. Al llegar, o si se cruza el ratón, se para a mirar, y en cuanto no
/// tiene nada que hacer vuelve a su sitio. Devuelve si empieza otra animación.
unsafe fn walk_on(hwnd: HWND, app: &App, goal: i32) -> bool {
    let before = app.reaction.get();
    let walking = before.is_some_and(Reaction::is_walking);
    // Con algo en las manos no camina: lo que lleva no sale en esos dibujos.
    let free = before.is_none() && app.pose.get() == State::Awake && app.step.get().is_none();
    if !(walking || free) || app.grab.get().is_some() {
        return false;
    }
    let (mut finny, mut mouse) = (RECT::default(), POINT::default());
    unsafe {
        if GetWindowRect(hwnd, &mut finny).is_err() || GetCursorPos(&mut mouse).is_err() {
            return false;
        }
        let (width, height) = (finny.right - finny.left, finny.bottom - finny.top);
        let Ok(home) = home(app.saved.get(), width, height) else {
            return false;
        };
        let goal = if walking && app.state.get() == State::Awake {
            goal
        } else {
            home.x
        };
        let pace = walk::PACE * app.scale.get() as i32;
        let step = (goal - finny.left).clamp(-pace, pace);
        finny.left += step;
        finny.right += step;
        app.walk.set(Some(goal));
        if step == 0 && goal == home.x {
            app.walk.set(None);
            app.reaction.set(None);
        } else if step == 0 || walk::near(mouse, finny, width / 4) {
            app.walk.set(Some(home.x));
            if walking {
                app.reaction.set(Some(Reaction::Looking));
            } // si no, sigue como estaba hasta que se aparte el ratón
        } else {
            let flags = SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE;
            let _ = SetWindowPos(hwnd, None, finny.left, finny.top, 0, 0, flags);
            app.reaction.set(Some(toward(step)));
        }
    }
    app.reaction.get() != before
}

unsafe fn act(hwnd: HWND, app: &App) {
    try_update(app);
    let (action, wait) = state::next_action(app.last_action.get(), random());
    unsafe {
        schedule_action(hwnd, app, wait);
        let calm = app.state.get() == State::Awake && app.reaction.get().is_none();
        if calm && !start_walk(hwnd, app) {
            app.last_action.set(Some(action));
            react(hwnd, app, action);
            if action == Reaction::Eating {
                chat(hwnd, app, Moment::Eating);
            } else {
                advise(hwnd, app);
            }
        }
    }
}

/// Las claves de `RandomState` son distintas cada vez: basta para elegir sin añadir otra librería.
fn random() -> u64 {
    RandomState::new().build_hasher().finish()
}

/// Un clic sin arrastrarlo.
unsafe fn clicked(hwnd: HWND, app: &App) {
    let mut clicks = app.clicks.get();
    let reaction = clicks.add(unsafe { GetMessageTime() } as u32);
    app.clicks.set(clicks);
    // Un clic no corta lo que ya está haciendo, salvo para marearse.
    let busy = match app.reaction.get() {
        Some(Reaction::Happy) => reaction == Reaction::Happy,
        Some(Reaction::Dizzy | Reaction::Dragged | Reaction::Waking) => true,
        _ => false,
    };
    if !busy {
        let moment = if reaction == Reaction::Dizzy {
            Moment::Dizzy
        } else {
            Moment::Click
        };
        unsafe {
            react(hwnd, app, reaction);
            chat(hwnd, app, moment);
        }
    }
}

/// El ratón pasa por encima sin pulsar nada.
unsafe fn stroked(hwnd: HWND, app: &App, x: i32, y: i32) {
    let scale = app.scale.get() as i32;
    // Jugando se mueve mucho el ratón sin pensar en Finny.
    if y >= HEAD_ROWS * scale || app.gaming.get() {
        return;
    }
    let now = unsafe { GetMessageTime() } as u32;
    let mut strokes = app.strokes.get();
    strokes.add(now, x, 6 * scale);
    app.strokes.set(strokes);
    if !strokes.petting(now) {
        return;
    }
    unsafe {
        update_state(hwnd, app); // si dormía, que despierte antes
        let busy = |reaction: Reaction| reaction.is_answer() || reaction == Reaction::Waking;
        if !app.reaction.get().is_some_and(busy) {
            react(hwnd, app, Reaction::Petted);
            chat(hwnd, app, Moment::Petted);
        }
    }
}

/// Escucha lo que suena en su propio hilo, para que una aplicación lenta no congele a Finny.
fn watch_sound(hwnd: HWND, rules: Rules) {
    let hwnd = hwnd.0 as usize; // `HWND` no puede pasar a otro hilo, pero `PostMessageW` sí lo admite
    std::thread::spawn(move || {
        let mut last = Sound::Silence;
        let mut on_change = |sessions: &[_]| {
            let mut sound = media::current_sound(sessions, &rules);
            if sound == Sound::Silence && last != Sound::Silence {
                // Entre una canción y otra hay un silencio breve: que no guarde las cosas.
                std::thread::sleep(Duration::from_secs(1));
                sound = media::current_sound(sessions, &rules);
            }
            if sound == Sound::Video && last != Sound::Video {
                // El álbum llega unas décimas después que el título: puede acabar siendo música.
                std::thread::sleep(Duration::from_millis(500));
                sound = media::current_sound(sessions, &rules);
            }
            if sound != last {
                last = sound;
                let hwnd = HWND(hwnd as *mut _);
                let _ = unsafe {
                    PostMessageW(Some(hwnd), WM_SOUND, WPARAM(sound as usize), LPARAM(0))
                };
            }
        };
        // Recién iniciada la sesión, el servicio multimedia puede no estar listo.
        while let Err(error) = media::watch(&mut on_change) {
            eprintln!("sin datos de lo que suena: {error}");
            std::thread::sleep(Duration::from_secs(30));
        }
    });
}

fn game_in_front(app: &App) -> bool {
    game::foreground().is_some_and(|window| {
        app.may_hide.set(game::hides_finny(&window));
        app.games.is_game(&window)
    })
}

/// Recuerda el juego que está tapando a Finny, si es de los que lo hacen.
unsafe fn note_hidden(app: &App) {
    if !app.may_hide.get() || app.hidden_by.get().is_some() || app.tip_file.exists() {
        return;
    }
    unsafe {
        if SHQueryUserNotificationState().is_ok_and(|s| s == QUNS_RUNNING_D3D_FULL_SCREEN) {
            app.hidden_by.set(Some(GetForegroundWindow()));
        }
    }
}

/// Al cerrarse ese juego, dice cómo verlo la próxima vez.
unsafe fn give_tip(hwnd: HWND, app: &App) {
    let closed = |game| !unsafe { IsWindow(Some(game)) }.as_bool();
    if app.gaming.get() || !app.hidden_by.get().is_some_and(closed) {
        return;
    }
    app.hidden_by.set(None);
    let tip = tr(
        "¿No me viste? Usa pantalla completa en ventana",
        "Didn't see me? Try windowed fullscreen",
    );
    unsafe { say(hwnd, app, tip) };
    if let Err(error) = fs::write(&app.tip_file, "") {
        eprintln!("no se pudo recordar el aviso: {error}");
    }
}

extern "system" fn on_foreground(
    _: HWINEVENTHOOK,
    _: u32,
    _: HWND,
    _: i32,
    _: i32,
    _: u32,
    _: u32,
) {
    with_app(|app| {
        let hwnd = app.hwnd.get();
        unsafe {
            if game_in_front(app) {
                app.gaming.set(true);
                update_state(hwnd, app);
            }
            app.game_checks.set(0);
            SetTimer(Some(hwnd), TIMER_GAME, GAME_CHECKS_MS[0], None);
        }
    });
}

unsafe fn update_state(hwnd: HWND, app: &App) {
    unsafe {
        let idle = idle_time();
        let sound = if app.dance.get() {
            Sound::Music
        } else {
            app.sound.get()
        };
        // También el saludo de una raid y el pastel: al abrirse, el vídeo o la música que ya
        // sonaba llega justo después de felicitar y lo cortaba.
        let must_end = |reaction: Reaction| {
            reaction.is_answer()
                || reaction == Reaction::Waving
                || reaction.is_walking() // vuelve a su sitio antes de sacar nada
                || reaction == Reaction::Eating && is_birthday(app)
        };
        let state = state::decide(app.gaming.get(), sound, idle, app.sleep_after);
        let before = app.state.replace(state);
        if state != before {
            schedule_action(hwnd, app, state::next_wait(random()));
            if app.gaming.get() && app.walk.get().is_some() {
                let _ = go_home(hwnd, app); // sin cruzar el juego
            }
            if before == State::Asleep && state == State::Awake {
                react(hwnd, app, Reaction::Waking);
            } else if !app.reaction.get().is_some_and(must_end) {
                app.reaction.set(None);
                // Si está sacando o guardando algo, antes lo termina.
                if app.step.get().is_none() {
                    show_frame(hwnd, app, 0);
                }
            } // si no, el estado nuevo se verá al acabar la reacción
            if before == State::Asleep {
                app.in_use_since.set(Instant::now());
            }
            if before == State::Asleep && state == State::Awake {
                // Puede que a medianoche no estuviera delante.
                if is_birthday(app) {
                    greet(hwnd, app);
                } else {
                    chat(hwnd, app, Moment::Waking);
                }
            }
            try_update(app);
        }
        match state::next_check(state, idle, app.sleep_after) {
            Some(wait) => {
                SetTimer(Some(hwnd), TIMER_IDLE, wait.as_millis() as u32, None);
            }
            None => {
                let _ = KillTimer(Some(hwnd), TIMER_IDLE);
            }
        }
    }
}

/// Tiempo desde la última vez que se usó el teclado o el ratón.
unsafe fn idle_time() -> Duration {
    let mut info = LASTINPUTINFO {
        cbSize: size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    unsafe {
        if !GetLastInputInfo(&mut info).as_bool() {
            return Duration::ZERO;
        }
        // Los dos contadores vuelven a cero cada 49 días; la resta con desborde sigue siendo correcta.
        Duration::from_millis(GetTickCount().wrapping_sub(info.dwTime) as u64)
    }
}

/// Pone `sprite` como contenido de una ventana transparente, con su mismo tamaño, y si hay
/// `corner` la lleva allí. `alpha` va de 0, invisible, a 255.
unsafe fn draw(hwnd: HWND, sprite: &Sprite, corner: Option<POINT>, alpha: u8) -> Result<()> {
    let corner = corner.as_ref().map(std::ptr::from_ref);
    unsafe {
        sprite.with_dc(|dc| {
            UpdateLayeredWindow(
                hwnd,
                None,
                corner,
                Some(&SIZE {
                    cx: sprite.width as i32,
                    cy: sprite.height as i32,
                }),
                Some(dc),
                Some(&POINT::default()),
                COLORREF(0),
                Some(&BLENDFUNCTION {
                    BlendOp: AC_SRC_OVER as u8,
                    SourceConstantAlpha: alpha,
                    AlphaFormat: AC_SRC_ALPHA as u8,
                    ..Default::default()
                }),
                ULW_ALPHA,
            )
        })
    }
}

fn with_app(f: impl FnOnce(&App)) {
    APP.with(|app| {
        if let Some(app) = app.get() {
            f(app)
        }
    });
}

/// La ventana que se ve no atiende nada; si le piden cerrarse, se cierra Finny.
extern "system" fn stage_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe {
        if msg == WM_CLOSE {
            with_app(|app| {
                let _ = PostMessageW(Some(app.hwnd.get()), WM_CLOSE, WPARAM(0), LPARAM(0));
            });
            return LRESULT(0);
        }
        DefWindowProcW(hwnd, msg, wparam, lparam)
    }
}

extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_TIMER => with_app(|app| match wparam.0 {
                TIMER_FRAME => {
                    // Aquí para que cambie a medianoche aunque Finny lleve días abierto.
                    if change_costume(app) {
                        greet(hwnd, app);
                    }
                    show_frame(hwnd, app, app.frame.get() + 1);
                }
                TIMER_IDLE => update_state(hwnd, app),
                TIMER_GAME => {
                    let checks = app.game_checks.get() + 1;
                    app.game_checks.set(checks);
                    app.gaming.set(game_in_front(app));
                    give_tip(hwnd, app);
                    match GAME_CHECKS_MS.get(checks) {
                        Some(&wait) if !app.gaming.get() => {
                            SetTimer(Some(hwnd), TIMER_GAME, wait, None);
                        }
                        _ => {
                            let _ = KillTimer(Some(hwnd), TIMER_GAME);
                        }
                    }
                    update_state(hwnd, app);
                }
                TIMER_BUBBLE => hide_bubble(hwnd, app),
                TIMER_ACTION => act(hwnd, app),
                TIMER_THANKS => thank(hwnd, app),
                TIMER_DANCE => {
                    let _ = KillTimer(Some(hwnd), TIMER_DANCE);
                    app.dance.set(false);
                    update_state(hwnd, app);
                }
                _ => {}
            }),
            WM_SOUND => with_app(|app| {
                app.sound.set(match wparam.0 {
                    x if x == Sound::Music as usize => Sound::Music,
                    x if x == Sound::Video as usize => Sound::Video,
                    _ => Sound::Silence,
                });
                update_state(hwnd, app);
            }),
            WM_UPDATE => with_app(|app| {
                app.update_ready.set(true);
                try_update(app);
            }),
            WM_CHAT => with_app(|app| read_notices(hwnd, app)),
            // Con el PC suspendido no se está usando.
            WM_POWERBROADCAST if wparam.0 as u32 == PBT_APMRESUMEAUTOMATIC => {
                with_app(|app| app.in_use_since.set(Instant::now()));
            }
            WM_LBUTTONDOWN => with_app(|app| {
                update_state(hwnd, app); // si dormía, que despierte ya
                app.dragging.set(false);
                app.grab.set(Some(POINT {
                    x: lparam.0 as i16 as i32,
                    y: (lparam.0 >> 16) as i16 as i32,
                }));
                SetCapture(hwnd);
            }),
            WM_MOUSEMOVE => with_app(|app| {
                if app.grab.get().is_none() {
                    let (x, y) = (lparam.0 as i16, (lparam.0 >> 16) as i16);
                    stroked(hwnd, app, x as i32, y as i32);
                    return;
                }
                let mut cursor = POINT::default();
                if let Some(grab) = app.grab.get()
                    && GetCursorPos(&mut cursor).is_ok()
                {
                    let p = POINT {
                        x: cursor.x - grab.x,
                        y: cursor.y - grab.y,
                    };
                    if !app.dragging.get() {
                        let mut rect = RECT::default();
                        let _ = GetWindowRect(hwnd, &mut rect);
                        // Un clic con el pulso regular no es arrastrar.
                        if (p.x - rect.left).abs() < GetSystemMetrics(SM_CXDRAG)
                            && (p.y - rect.top).abs() < GetSystemMetrics(SM_CYDRAG)
                        {
                            return;
                        }
                        app.dragging.set(true);
                        app.walk.set(None); // su sitio será donde lo suelte
                        hide_bubble(hwnd, app); // no lo sigue
                        react(hwnd, app, Reaction::Dragged);
                    }
                    move_to(hwnd, app, p);
                }
            }),
            WM_LBUTTONUP => with_app(|app| {
                if app.grab.get().is_some() && !app.dragging.get() {
                    clicked(hwnd, app);
                }
                let _ = ReleaseCapture();
            }),
            // Llega al soltar y también si Windows interrumpe el arrastre.
            WM_CAPTURECHANGED => with_app(|app| {
                if app.grab.take().is_some() && app.dragging.take() {
                    react(hwnd, app, Reaction::Landing);
                    let _ = drop_here(hwnd, app);
                }
            }),
            // Cambió la resolución, los monitores o el área de trabajo.
            WM_DISPLAYCHANGE | WM_SETTINGCHANGE => with_app(|app| {
                if app.grab.get().is_none() {
                    let _ = go_home(hwnd, app);
                }
            }),
            // El tamaño va en píxeles enteros: no se adapta a la escala de cada monitor.
            WM_DPICHANGED => {}
            tray::WM_TRAY => {
                if matches!(lparam.0 as u32, WM_LBUTTONUP | WM_RBUTTONUP) {
                    with_app(|app| open_menu(hwnd, app));
                }
            }
            WM_DESTROY => {
                tray::remove(hwnd);
                PostQuitMessage(0);
            }
            _ => {
                with_app(|app| {
                    if msg == app.taskbar_created {
                        tray::set_icon(hwnd, app.character.borrow().icon, NIM_ADD);
                    }
                });
                return DefWindowProcW(hwnd, msg, wparam, lparam);
            }
        }
        LRESULT(0)
    }
}
