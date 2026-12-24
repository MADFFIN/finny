use crate::{
    autostart,
    character::{self, Character},
    config::Config,
    game, media,
    music::Rules,
    position, show_error,
    sprite::Sprite,
    state::{self, Sound, State},
    tray,
};
use std::{
    cell::{Cell, OnceCell, RefCell},
    error::Error,
    fs,
    path::{Path, PathBuf},
    time::Duration,
};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::LibraryLoader::GetModuleHandleW,
        System::SystemInformation::GetTickCount,
        UI::Accessibility::*,
        UI::HiDpi::*,
        UI::Input::KeyboardAndMouse::*,
        UI::Shell::{NIM_ADD, NIM_MODIFY},
        UI::WindowsAndMessaging::*,
    },
    core::{Result, w},
};

/// Pasa al siguiente fotograma.
const TIMER_FRAME: usize = 1;
/// Mira si toca dormirse o despertar.
const TIMER_IDLE: usize = 2;
/// Vuelve a mirar si hay un juego delante, un rato después de cambiar de ventana.
const TIMER_GAME: usize = 3;

/// Llega del hilo multimedia cuando cambia lo que suena (`wparam` es un `Sound`).
const WM_SOUND: u32 = WM_APP + 2;

struct App {
    character: RefCell<Character>,
    /// Carpeta con todos los personajes.
    characters: PathBuf,
    /// Donde se recuerda el personaje elegido.
    character_file: PathBuf,
    scale: usize,
    sleep_after: Duration,
    state: Cell<State>,
    frame: Cell<usize>,
    sound: Cell<Sound>,
    games: game::Rules,
    gaming: Cell<bool>,
    hwnd: Cell<HWND>,
    position_file: PathBuf,
    /// Dónde lo dejó el usuario; `None` si nunca lo ha movido.
    saved: Cell<Option<POINT>>,
    /// Punto del recuadro por el que está agarrado mientras se arrastra.
    grab: Cell<Option<POINT>>,
    /// Mensaje que manda el Explorador al (re)iniciarse.
    taskbar_created: u32,
}

thread_local! {
    static APP: OnceCell<App> = const { OnceCell::new() };
}

/// Crea la ventana de Finny y atiende sus mensajes hasta que se cierra.
pub fn run(config: Config, root: &Path) -> std::result::Result<(), Box<dyn Error>> {
    let characters = root.join("characters");
    let character_file = root.join("character.txt");
    let position_file = root.join("position.txt");
    let character = Character::load_saved(&characters, &character_file, config.scale)?;
    unsafe {
        let first = &character.animation(State::Awake).frames[0];
        let (width, height) = (first.width as i32, first.height as i32);
        let saved = position::load(&position_file);
        let app = App {
            character: RefCell::new(character),
            characters,
            character_file,
            scale: config.scale,
            sleep_after: config.sleep_after(),
            state: Cell::new(State::Awake),
            frame: Cell::new(0),
            sound: Cell::new(Sound::Silence),
            games: config.games,
            gaming: Cell::new(false),
            hwnd: Cell::default(),
            saved: Cell::new(saved),
            position_file,
            grab: Cell::new(None),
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
            lpszClassName: w!("Finny"),
            ..Default::default()
        };
        if RegisterClassW(&class) == 0 {
            return Err(windows::core::Error::from_thread().into());
        }

        let start = home(saved, width, height)?;
        let hwnd = CreateWindowExW(
            // NOACTIVATE: nunca roba el foco. TOOLWINDOW: no sale en la barra de tareas ni en Alt+Tab.
            WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
            w!("Finny"),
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
        with_app(|app| {
            app.hwnd.set(hwnd);
            app.gaming.set(game_in_front(app));
            show_frame(hwnd, app, 0);
            update_state(hwnd, app);
            tray::set_icon(hwnd, &app.character.borrow().icon, NIM_ADD);
        });
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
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
    let character = Character::load(&app.characters.join(id), app.scale)?;
    unsafe {
        tray::set_icon(hwnd, &character.icon, NIM_MODIFY);
        app.character.replace(character);
        show_frame(hwnd, app, 0);
        // Puede tener otro tamaño: que siga entero en su sitio.
        go_home(hwnd, app)?;
    }
    fs::write(&app.character_file, id).map_err(|e| format!("No puedo recordarlo: {e}").into())
}

/// Abre el menú de la bandeja y hace lo que se elija.
unsafe fn open_menu(hwnd: HWND, app: &App) {
    unsafe {
        let characters = character::list(&app.characters);
        let current = app.character.borrow().id.clone();
        let autostart = autostart::is_enabled();
        match tray::show_menu(hwnd, &characters, &current, autostart) {
            Ok(Some(tray::Choice::Character(index))) => {
                let Some(entry) = characters.get(index).filter(|c| c.id != current) else {
                    return;
                };
                if let Err(error) = switch_character(hwnd, app, &entry.id) {
                    show_error(&format!("Problema con «{}»: {error}", entry.name));
                }
            }
            Ok(Some(tray::Choice::Autostart)) => {
                if let Err(error) = autostart::set(!autostart) {
                    show_error(&format!("No puedo cambiar el arranque: {error}"));
                }
            }
            Ok(Some(tray::Choice::Exit)) => {
                let _ = DestroyWindow(hwnd);
            }
            Ok(None) | Err(_) => {}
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

unsafe fn move_to(hwnd: HWND, p: POINT) {
    let flags = SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE;
    let _ = unsafe { SetWindowPos(hwnd, None, p.x, p.y, 0, 0, flags) };
}

unsafe fn go_home(hwnd: HWND, app: &App) -> Result<()> {
    unsafe {
        let mut rect = RECT::default();
        GetWindowRect(hwnd, &mut rect)?;
        let (width, height) = (rect.right - rect.left, rect.bottom - rect.top);
        move_to(hwnd, home(app.saved.get(), width, height)?);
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
        move_to(hwnd, p);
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

/// Dibuja un fotograma de la animación actual y programa el siguiente.
unsafe fn show_frame(hwnd: HWND, app: &App, index: usize) {
    let character = app.character.borrow();
    let animation = character.animation(app.state.get());
    let index = index % animation.frames.len();
    app.frame.set(index);
    unsafe {
        if let Err(error) = draw(hwnd, &animation.frames[index]) {
            eprintln!("no se pudo dibujar: {error}");
        }
        if animation.frames.len() > 1 {
            SetTimer(Some(hwnd), TIMER_FRAME, animation.durations_ms[index], None);
        } else {
            let _ = KillTimer(Some(hwnd), TIMER_FRAME);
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
    game::foreground().is_some_and(|window| app.games.is_game(&window))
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
            // Dos segundos de margen: para no soltar el mando si vuelves enseguida, y porque
            // un juego puede tardar en ocupar toda la pantalla.
            SetTimer(Some(hwnd), TIMER_GAME, 2000, None);
        }
    });
}

unsafe fn update_state(hwnd: HWND, app: &App) {
    unsafe {
        let idle = idle_time();
        let state = state::decide(app.gaming.get(), app.sound.get(), idle, app.sleep_after);
        if state != app.state.replace(state) {
            show_frame(hwnd, app, 0);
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

unsafe fn draw(hwnd: HWND, sprite: &Sprite) -> Result<()> {
    unsafe {
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: sprite.width as i32,
                biHeight: -(sprite.height as i32), // negativo: la primera fila es la de arriba
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits = std::ptr::null_mut();
        let bitmap = CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut bits, None, 0)?;
        std::ptr::copy_nonoverlapping(sprite.pixels.as_ptr(), bits.cast(), sprite.pixels.len());

        let dc = CreateCompatibleDC(None);
        let previous = SelectObject(dc, bitmap.into());
        let result = UpdateLayeredWindow(
            hwnd,
            None,
            None,
            Some(&SIZE {
                cx: sprite.width as i32,
                cy: sprite.height as i32,
            }),
            Some(dc),
            Some(&POINT::default()),
            COLORREF(0),
            Some(&BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                SourceConstantAlpha: 255,
                AlphaFormat: AC_SRC_ALPHA as u8,
                ..Default::default()
            }),
            ULW_ALPHA,
        );
        SelectObject(dc, previous);
        let _ = DeleteDC(dc);
        let _ = DeleteObject(bitmap.into());
        result
    }
}

fn with_app(f: impl FnOnce(&App)) {
    APP.with(|app| {
        if let Some(app) = app.get() {
            f(app)
        }
    });
}

extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_TIMER => with_app(|app| match wparam.0 {
                TIMER_FRAME => show_frame(hwnd, app, app.frame.get() + 1),
                TIMER_IDLE => update_state(hwnd, app),
                TIMER_GAME => {
                    let _ = KillTimer(Some(hwnd), TIMER_GAME);
                    app.gaming.set(game_in_front(app));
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
            WM_LBUTTONDOWN => with_app(|app| {
                app.grab.set(Some(POINT {
                    x: lparam.0 as i16 as i32,
                    y: (lparam.0 >> 16) as i16 as i32,
                }));
                SetCapture(hwnd);
            }),
            WM_MOUSEMOVE => with_app(|app| {
                let mut cursor = POINT::default();
                if let Some(grab) = app.grab.get()
                    && GetCursorPos(&mut cursor).is_ok()
                {
                    move_to(
                        hwnd,
                        POINT {
                            x: cursor.x - grab.x,
                            y: cursor.y - grab.y,
                        },
                    );
                }
            }),
            WM_LBUTTONUP => {
                let _ = ReleaseCapture();
            }
            // Llega al soltar y también si Windows interrumpe el arrastre.
            WM_CAPTURECHANGED => with_app(|app| {
                if app.grab.take().is_some() {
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
                        tray::set_icon(hwnd, &app.character.borrow().icon, NIM_ADD);
                    }
                });
                return DefWindowProcW(hwnd, msg, wparam, lparam);
            }
        }
        LRESULT(0)
    }
}
