use serde::Deserialize;
use windows::{
    Win32::{
        Foundation::{CloseHandle, HWND, RECT},
        Graphics::Gdi::{
            GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow,
        },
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
#[derive(Clone, Debug, PartialEq)]
pub struct Window {
    /// Nombre del ejecutable, o vacío si Windows no deja verlo.
    pub app: String,
    /// Sin barra de título y tapando todo el monitor.
    pub fullscreen: bool,
}

/// Programas que son o no son juegos. Vale con o sin «.exe», en mayúsculas o minúsculas.
#[derive(Clone, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Rules {
    apps: Vec<String>,
    not_games: Vec<String>,
}

impl Default for Rules {
    fn default() -> Self {
        let list = |names: &[&str]| names.iter().map(|name| name.to_string()).collect();
        Self {
            apps: list(&["java.exe", "javaw.exe"]),
            not_games: list(&[
                // Windows
                "explorer.exe",
                "LockApp.exe",
                "SearchHost.exe",
                "ShellExperienceHost.exe",
                "StartMenuExperienceHost.exe",
                "SnippingTool.exe",
                "ScreenClippingHost.exe",
                "ApplicationFrameHost.exe",
                // Navegadores
                "chrome.exe",
                "msedge.exe",
                "opera.exe",
                "firefox.exe",
                "brave.exe",
                "vivaldi.exe",
                // Vídeo, música y otros que se ponen a pantalla completa
                "vlc.exe",
                "mpv.exe",
                "mpc-hc64.exe",
                "Microsoft.Media.Player.exe",
                "Spotify.exe",
                "Discord.exe",
                "obs64.exe",
                "POWERPNT.EXE",
            ]),
        }
    }
}

impl Rules {
    pub fn is_game(&self, window: &Window) -> bool {
        let is_in = |list: &[String]| list.iter().any(|name| bare(name) == bare(&window.app));
        is_in(&self.apps) || (window.fullscreen && !is_in(&self.not_games))
    }
}

fn bare(name: &str) -> String {
    let name = name.trim().to_lowercase();
    name.strip_suffix(".exe").unwrap_or(&name).to_string()
}

/// Mira qué ventana está delante. No lee nada de su contenido.
pub fn foreground() -> Option<Window> {
    unsafe {
        let hwnd = GetForegroundWindow();
        (!hwnd.is_invalid()).then(|| Window {
            app: app_name(hwnd).unwrap_or_default(),
            fullscreen: is_fullscreen(hwnd),
        })
    }
}

unsafe fn app_name(hwnd: HWND) -> Option<String> {
    unsafe {
        let mut pid = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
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
        let path = String::from_utf16_lossy(&path[..length as usize]);
        path.rsplit('\\').next().map(str::to_string)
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

    fn is_game(app: &str, fullscreen: bool) -> bool {
        Rules::default().is_game(&Window {
            app: app.into(),
            fullscreen,
        })
    }

    #[test]
    fn listed_games_count_even_in_a_window() {
        assert!(is_game("javaw.exe", false));
        assert!(is_game("Java.EXE", false));
        assert!(!is_game("Code.exe", false));
    }

    #[test]
    fn fullscreen_counts_unless_excluded() {
        assert!(is_game("eldenring.exe", true));
        assert!(!is_game("chrome.exe", true));
        assert!(!is_game("explorer.exe", true));
        assert!(!is_game("eldenring.exe", false));
    }

    #[test]
    fn names_work_without_the_extension() {
        let rules: Rules = toml::from_str("apps = ['Terraria']").unwrap();
        let window = |app: &str| Window {
            app: app.into(),
            fullscreen: false,
        };
        assert!(rules.is_game(&window("Terraria.exe")));
        assert!(!rules.is_game(&window("TerrariaServer.exe")));
        // Un proceso protegido sin nombre no debe coincidir con nada de la lista.
        assert!(!rules.is_game(&window("")));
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
