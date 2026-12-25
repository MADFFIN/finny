use crate::registry;
use serde::Deserialize;
use std::path::Path;
use windows::{
    Win32::{
        Foundation::{CloseHandle, HWND, RECT},
        Graphics::Gdi::{
            GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow,
        },
        System::Diagnostics::ToolHelp::{
            CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
            TH32CS_SNAPPROCESS,
        },
        System::Registry::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE},
        System::Threading::{
            OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
            QueryFullProcessImageNameW,
        },
        UI::WindowsAndMessaging::{
            GWL_STYLE, GetForegroundWindow, GetWindowLongW, GetWindowRect,
            GetWindowThreadProcessId, IsZoomed, WS_CAPTION,
        },
    },
    core::PWSTR,
};

/// La ventana que está delante.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Window {
    /// Nombre del ejecutable, o vacío si Windows no deja verlo.
    pub app: String,
    /// Su carpeta en minúsculas, acabada en `\`, o vacía si el programa está protegido.
    pub folder: String,
    /// Sin barra de título y tapando todo el monitor.
    pub fullscreen: bool,
}

/// Lo que añade el usuario. Vale con o sin «.exe», en mayúsculas o minúsculas.
#[derive(Clone, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Rules {
    apps: Vec<String>,
    not_games: Vec<String>,
}

impl Default for Rules {
    fn default() -> Self {
        Self {
            apps: vec!["java.exe".into(), "javaw.exe".into()],
            not_games: vec![],
        }
    }
}

/// Donde instalan los juegos las tiendas.
const GAME_FOLDERS: &[&str] = &[
    r"\steamapps\common\",
    r"\epic games\",
    r"\riot games\",
    r"\xboxgames\",
    r"\gog games\",
    r"\gog galaxy\games\",
    r"\ubisoft game launcher\games\",
    r"\ea games\",
    r"\origin games\",
    r"\roblox\versions\",
    r"\fivem\",
];

/// Archivos que solo llevan los juegos, junto al ejecutable.
const GAME_FILES: &[&str] = &[
    "UnityPlayer.dll",
    "steam_api64.dll",
    "steam_api.dll",
    r"bin\steam_api64.dll",
    r"bin\steam_api.dll",
];

/// Juegos que no llevan nada que los distinga.
const GAMES: &[&str] = &["League of Legends", "GTA5", "GTA5_Enhanced"];

/// Juegos en los que se ha comprobado que Finny no se ve con pantalla completa exclusiva. Windows
/// no permite saberlo: en Fortnite dice lo mismo y sí se ve.
const HIDES_FINNY: &[&str] = &["VALORANT-Win64-Shipping"];

/// Nunca son juegos, aunque ocupen toda la pantalla, estén en esas carpetas o Windows lo crea.
/// Los navegadores instalados se añaden solos.
const NOT_GAMES: &[&str] = &[
    // Windows
    "explorer",
    "LockApp",
    "LogonUI",
    "SearchHost",
    "ShellExperienceHost",
    "StartMenuExperienceHost",
    "SnippingTool",
    "ScreenClippingHost",
    "ApplicationFrameHost",
    "Photos",
    "mstsc",
    // Navegadores que pueden no estar registrados
    "chrome",
    "chromium",
    "msedge",
    "firefox",
    "opera",
    "brave",
    "vivaldi",
    "arc",
    "zen",
    "librewolf",
    "waterfox",
    "thorium",
    // Vídeo, música y otros que se ponen a pantalla completa
    "vlc",
    "mpv",
    "mpc-hc",
    "mpc-hc64",
    "mpc-be64",
    "PotPlayerMini64",
    "wmplayer",
    "Microsoft.Media.Player",
    "stremio",
    "kodi",
    "Plex",
    "Spotify",
    "Discord",
    "obs64",
    "POWERPNT",
    "Zoom",
    "ms-teams",
    "AnyDesk",
    "TeamViewer",
    "Code",
    // Lanzadores
    "steam",
    "steamwebhelper",
    "EpicGamesLauncher",
    "EpicWebHelper",
    "RiotClientServices",
    "RiotClientUx",
    "RiotClientUxRender",
    "Riot Client",
    "LeagueClient",
    "LeagueClientUx",
    "LeagueClientUxRender",
    "GalaxyClient",
    "Battle.net",
    "EADesktop",
    "EALauncher",
    "upc",
    "UbisoftConnect",
    // Programas que se instalan como si fueran juegos
    "RobloxStudioBeta",
    "UnrealEditor",
    "Unity",
    "wallpaper32",
    "wallpaper64",
    "ui32",
    "VTube Studio",
    "PngTuber Maker",
    "blender",
    "krita",
    "Aseprite",
    "Soundpad",
    "CrosshairX",
    "LosslessScaling",
];

/// Reconoce los juegos sin tener que configurarlo.
pub struct Detector {
    rules: Rules,
    browsers: Vec<String>,
}

impl Detector {
    pub fn new(rules: Rules) -> Self {
        Self {
            rules,
            browsers: installed_browsers(),
        }
    }

    pub fn is_game(&self, window: &Window) -> bool {
        self.decide(window, known_to_windows)
    }

    /// `known` dice si Windows tiene un programa en su lista de juegos.
    fn decide(&self, window: &Window, known: impl FnOnce(&str) -> bool) -> bool {
        let app = bare(&window.app);
        let is_in = |list: &[String]| list.iter().any(|name| bare(name) == app);
        if is_in(&self.rules.apps) {
            return true;
        }
        let excluded = is_in(&self.rules.not_games)
            || is_in(&self.browsers)
            || NOT_GAMES.iter().any(|name| bare(name) == app)
            || app.ends_with(".scr"); // salvapantallas
        if excluded {
            return false;
        }
        window.fullscreen
            || GAME_FOLDERS.iter().any(|dir| window.folder.contains(dir))
            || app.ends_with("-shipping") // así acaban los juegos hechos con Unreal
            || GAMES.iter().any(|name| bare(name) == app)
            || (!window.folder.is_empty() && has_game_files(&window.folder))
            || (!app.is_empty() && known(&app))
    }
}

pub fn hides_finny(window: &Window) -> bool {
    let app = bare(&window.app);
    HIDES_FINNY.iter().any(|name| bare(name) == app)
}

fn bare(name: &str) -> String {
    let name = name.trim().to_lowercase();
    name.strip_suffix(".exe").unwrap_or(&name).to_string()
}

/// Busca lo que dejan Unity, Steam y Epic junto al juego. Vale en cualquier carpeta y disco, y
/// solo mira la del programa que está delante.
fn has_game_files(folder: &str) -> bool {
    let folder = Path::new(folder);
    GAME_FILES.iter().any(|file| folder.join(file).is_file())
        // Epic la pone en la carpeta principal del juego, que puede estar varias por encima.
        || folder.ancestors().any(|dir| dir.join(".egstore").exists())
}

/// Nombre del ejecutable de una ruta.
fn file_name(path: &str) -> &str {
    path.rsplit('\\').next().unwrap_or(path)
}

/// La lista de juegos que lleva Windows para la barra de juegos. Se lee cada vez: un juego
/// recién instalado aparece en ella al abrirlo.
fn known_to_windows(app: &str) -> bool {
    const LIST: &str = r"System\GameConfigStore\Children";
    registry::children(HKEY_CURRENT_USER, LIST)
        .iter()
        .filter_map(|id| {
            let entry = format!(r"{LIST}\{id}");
            registry::text(HKEY_CURRENT_USER, &entry, "MatchedExeFullPath")
        })
        .any(|path| bare(file_name(&path)) == app)
}

/// Los navegadores se apuntan aquí para poder elegirlos como predeterminados.
fn installed_browsers() -> Vec<String> {
    const LIST: &str = r"SOFTWARE\Clients\StartMenuInternet";
    let mut browsers = Vec::new();
    for root in [HKEY_LOCAL_MACHINE, HKEY_CURRENT_USER] {
        for id in registry::children(root, LIST) {
            let key = format!(r"{LIST}\{id}\shell\open\command");
            let command = registry::text(root, &key, "").unwrap_or_default();
            browsers.extend(command_app(&command));
        }
    }
    browsers
}

/// El programa de una orden como `"C:\...\firefox.exe" -osint`.
fn command_app(command: &str) -> Option<String> {
    let path = match command.trim().strip_prefix('"') {
        Some(quoted) => quoted.split('"').next()?,
        None => command.trim(),
    };
    let app = bare(file_name(path));
    (!app.is_empty()).then_some(app)
}

/// Mira qué ventana está delante. No lee nada de su contenido.
pub fn foreground() -> Option<Window> {
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_invalid() {
            return None;
        }
        let mut pid = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        let path = process_path(pid).or_else(|| process_name(pid));
        let path = path.unwrap_or_default();
        let app = file_name(&path);
        Some(Window {
            app: app.into(),
            folder: path[..path.len() - app.len()].to_lowercase(),
            fullscreen: is_fullscreen(hwnd),
        })
    }
}

unsafe fn process_path(pid: u32) -> Option<String> {
    unsafe {
        // El permiso mínimo: solo deja consultar datos básicos del proceso.
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut path = [0u16; 1024];
        let mut length = path.len() as u32;
        let result = QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            PWSTR(path.as_mut_ptr()),
            &mut length,
        );
        let _ = CloseHandle(process);
        result.ok()?;
        Some(String::from_utf16_lossy(&path[..length as usize]))
    }
}

/// Solo el nombre, de la lista de programas abiertos: sirve si el antitrampas protege el juego.
unsafe fn process_name(pid: u32) -> Option<String> {
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).ok()?;
        let mut entry = PROCESSENTRY32W {
            dwSize: size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut found = None;
        let mut next = Process32FirstW(snapshot, &mut entry);
        while next.is_ok() {
            if entry.th32ProcessID == pid {
                let name = &entry.szExeFile;
                let length = name.iter().position(|&c| c == 0).unwrap_or(name.len());
                found = Some(String::from_utf16_lossy(&name[..length]));
                break;
            }
            next = Process32NextW(snapshot, &mut entry);
        }
        let _ = CloseHandle(snapshot);
        found
    }
}

unsafe fn is_fullscreen(hwnd: HWND) -> bool {
    unsafe {
        // Con la barra de tareas oculta, una ventana maximizada también tapa todo el monitor.
        let has_caption = GetWindowLongW(hwnd, GWL_STYLE) as u32 & WS_CAPTION.0 == WS_CAPTION.0;
        if has_caption || IsZoomed(hwnd).as_bool() {
            return false;
        }
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let mut window = RECT::default();
        let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        GetMonitorInfoW(monitor, &mut info).as_bool()
            && GetWindowRect(hwnd, &mut window).is_ok()
            && covers(window, info.rcMonitor)
    }
}

fn covers(window: RECT, monitor: RECT) -> bool {
    window.left <= monitor.left
        && window.top <= monitor.top
        && window.right >= monitor.right
        && window.bottom >= monitor.bottom
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Con «rarito» como único navegador instalado y Valorant en la lista de Windows.
    fn is_game_in(rules: Rules, app: &str, folder: &str, fullscreen: bool) -> bool {
        let detector = Detector {
            rules,
            browsers: vec!["rarito".into()],
        };
        let window = Window {
            app: app.into(),
            folder: folder.into(),
            fullscreen,
        };
        detector.decide(&window, |app| {
            ["valorant-win64-shipping", "robloxstudiobeta"].contains(&app)
        })
    }

    fn is_game(app: &str, fullscreen: bool) -> bool {
        is_game_in(Rules::default(), app, "", fullscreen)
    }

    #[test]
    fn known_games_count_even_in_a_window() {
        assert!(is_game("javaw.exe", false));
        assert!(is_game("Java.EXE", false));
        assert!(is_game("VALORANT-Win64-Shipping.exe", false));
        assert!(!is_game("notepad.exe", false));
        assert!(!is_game("RobloxStudioBeta.exe", false));
    }

    #[test]
    fn fullscreen_counts_unless_excluded() {
        assert!(is_game("eldenring.exe", true));
        assert!(!is_game("eldenring.exe", false));
        for app in ["chrome.exe", "explorer.exe", "Rarito.exe", "burbujas.scr"] {
            assert!(!is_game(app, true), "{app}");
        }
    }

    #[test]
    fn games_are_recognized_by_their_folder() {
        let inside = |app, folder| is_game_in(Rules::default(), app, folder, false);
        assert!(inside(
            "PEAK.exe",
            r"d:\steamlibrary\steamapps\common\peak\"
        ));
        assert!(inside("Nuevo.exe", r"c:\riot games\nuevo\live\"));
        assert!(!inside("steam.exe", r"c:\program files (x86)\steam\"));
        let client = r"c:\riot games\riot client\";
        assert!(!inside("RiotClientServices.exe", client));
        let wallpaper = r"c:\steam\steamapps\common\wallpaper_engine\";
        assert!(!inside("wallpaper64.exe", wallpaper));
    }

    #[test]
    fn some_games_are_recognized_by_their_name_anywhere() {
        for app in [
            "FortniteClient-Win64-Shipping.exe",
            "League of Legends.exe",
            "GTA5.exe",
        ] {
            assert!(is_game(app, false), "{app}");
        }
    }

    #[test]
    fn only_checked_games_hide_finny() {
        let hides = |app: &str| {
            hides_finny(&Window {
                app: app.into(),
                ..Default::default()
            })
        };
        assert!(hides("VALORANT-Win64-Shipping.exe"));
        assert!(!hides("FortniteClient-Win64-Shipping.exe"));
        assert!(!hides(""));
    }

    #[test]
    fn games_are_recognized_by_their_files_anywhere() {
        let root = std::env::temp_dir().join(format!("finny-juegos-{}", std::process::id()));
        let game = root.join(r"Casero\bin\win64");
        std::fs::create_dir_all(game.join("bin")).unwrap();
        let folder = format!(r"{}\", game.display());
        let inside = |app| is_game_in(Rules::default(), app, &folder, false);
        let mut wrong = vec![];
        for mark in [
            game.join("UnityPlayer.dll"),
            game.join("steam_api64.dll"),
            game.join(r"bin\steam_api.dll"),
            root.join(r"Casero\.egstore"),
        ] {
            let before = inside("Casero.exe");
            std::fs::write(&mark, "").unwrap();
            if before || !inside("Casero.exe") || inside("VTube Studio.exe") {
                wrong.push(mark.clone());
            }
            std::fs::remove_file(&mark).unwrap();
        }
        std::fs::remove_dir_all(&root).unwrap();
        assert!(wrong.is_empty(), "{wrong:?}");
    }

    #[test]
    fn the_user_has_the_last_word() {
        let rules = "apps = ['Terraria', 'chrome']\nnot_games = ['valorant-win64-shipping.exe']";
        let rules: Rules = toml::from_str(rules).unwrap();
        let is_game = |app, fullscreen| is_game_in(rules.clone(), app, "", fullscreen);
        assert!(is_game("Terraria.exe", false));
        assert!(!is_game("TerrariaServer.exe", false));
        assert!(is_game("chrome.exe", false));
        assert!(!is_game("VALORANT-Win64-Shipping.exe", true));
        // Un proceso sin nombre no debe coincidir con nada de la lista.
        assert!(!is_game("", false));
    }

    #[test]
    fn finds_the_browser_in_its_command() {
        let app = |command| command_app(command).unwrap_or_default();
        assert_eq!(
            app(r#""C:\Program Files\Zen Browser\zen.exe" -osint"#),
            "zen"
        );
        assert_eq!(app(r"C:\Program Files\Firefox\firefox.exe"), "firefox");
        assert_eq!(app(""), "");
    }

    #[test]
    fn finds_the_name_of_a_running_program() {
        let name = unsafe { process_name(std::process::id()) }.unwrap();
        let path = unsafe { process_path(std::process::id()) }.unwrap();
        assert_eq!(name.to_lowercase(), file_name(&path).to_lowercase());
    }

    #[test]
    fn fullscreen_needs_the_whole_monitor() {
        let rect = |left, top, right, bottom| RECT {
            left,
            top,
            right,
            bottom,
        };
        let monitor = rect(2560, 0, 4480, 1080);
        assert!(covers(monitor, monitor));
        assert!(!covers(rect(2560, 0, 4480, 1040), monitor));
        assert!(!covers(rect(0, 0, 2560, 1440), monitor));
    }
}
