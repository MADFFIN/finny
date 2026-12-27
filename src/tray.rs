use crate::lang::{is_english, tr};
use windows::{
    Win32::{Foundation::*, UI::Shell::*, UI::WindowsAndMessaging::*},
    core::{HSTRING, Result, w},
};

/// Mensaje que recibe la ventana cuando se usa el ratón sobre el icono.
pub const WM_TRAY: u32 = WM_APP + 1;

/// Pone el icono en la bandeja (`NIM_ADD`) o cambia el que ya está (`NIM_MODIFY`).
pub unsafe fn set_icon(hwnd: HWND, png: &[u8], action: NOTIFY_ICON_MESSAGE) {
    unsafe {
        let size = GetSystemMetrics(SM_CXSMICON);
        let icon = CreateIconFromResourceEx(png, true, 0x0003_0000, size, size, LR_DEFAULTCOLOR)
            .or_else(|_| LoadIconW(None, IDI_APPLICATION))
            .unwrap_or_default();
        let mut data = NOTIFYICONDATAW {
            uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
            uCallbackMessage: WM_TRAY,
            hIcon: icon,
            ..id(hwnd)
        };
        let tip = w!("Finny by M4DFFIN");
        data.szTip[..tip.len()].copy_from_slice(tip.as_wide());
        // Si el Explorador aún no está listo falla, pero al arrancar avisa con `TaskbarCreated`.
        let _ = Shell_NotifyIconW(action, &data);
        // Windows se queda una copia del icono.
        let _ = DestroyIcon(icon);
    }
}

pub unsafe fn remove(hwnd: HWND) {
    let _ = unsafe { Shell_NotifyIconW(NIM_DELETE, &id(hwnd)) };
}

pub enum Choice {
    Character,
    Name,
    Birthday,
    Twitch,
    /// Píxeles de pantalla por cada píxel del dibujo.
    Size(usize),
    /// Si es en inglés.
    Language(bool),
    Walk,
    Autostart,
    Updates,
    Exit,
}

/// Tamaños que se ofrecen; en `finny.toml` se puede poner otro.
const SIZES: [(usize, &str, &str); 4] = [
    (1, "Pequeño", "Small"),
    (2, "Mediano", "Medium"),
    (3, "Grande", "Large"),
    (4, "Muy grande", "Extra large"),
];

/// Lo que está activado en el menú.
pub struct Options {
    /// Está leyendo un chat.
    pub twitch: bool,
    /// Como en `Choice::Size`.
    pub size: usize,
    pub walk: bool,
    pub autostart: bool,
    /// `None` si esta copia no se actualiza sola: no sale en el menú.
    pub updates: Option<bool>,
}

/// Abre el menú junto al ratón. Devuelve `None` si se cierra sin elegir nada.
pub unsafe fn show_menu(hwnd: HWND, options: Options) -> Result<Option<Choice>> {
    unsafe {
        let menu = CreatePopupMenu()?;
        let check = |on| MF_STRING | if on { MF_CHECKED } else { MF_UNCHECKED };
        let add = |menu, flags, id, spanish, english| {
            AppendMenuW(menu, flags, id, &HSTRING::from(tr(spanish, english)))
        };
        add(menu, MF_STRING, 1, "Elegir mascota…", "Choose pet…")?;
        add(menu, MF_STRING, 2, "Cambiar nombre…", "Change name…")?;
        add(menu, MF_STRING, 7, "Mi cumpleaños…", "My birthday…")?;
        let twitch = check(options.twitch);
        add(menu, twitch, 6, "Chat de Twitch…", "Twitch chat…")?;
        AppendMenuW(menu, MF_SEPARATOR, 0, None)?;
        // Los submenús se destruyen con el menú.
        let sizes = CreatePopupMenu()?;
        for (size, spanish, english) in SIZES {
            add(
                sizes,
                check(size == options.size),
                10 + size,
                spanish,
                english,
            )?;
        }
        add(menu, MF_POPUP, sizes.0 as usize, "Tamaño", "Size")?;
        let languages = CreatePopupMenu()?;
        let english = is_english();
        add(languages, check(!english), 20, "Español", "Español")?;
        add(languages, check(english), 21, "English", "English")?;
        let title = "Idioma / Language"; // que lo encuentre quien no entienda el otro
        add(menu, MF_POPUP, languages.0 as usize, title, title)?;
        add(menu, check(options.walk), 8, "Pasear", "Go for walks")?;
        let autostart = check(options.autostart);
        add(
            menu,
            autostart,
            3,
            "Arrancar con Windows",
            "Start with Windows",
        )?;
        if let Some(updates) = options.updates {
            let (spanish, english) = ("Actualizar automáticamente", "Update automatically");
            add(menu, check(updates), 4, spanish, english)?;
        }
        AppendMenuW(menu, MF_SEPARATOR, 0, None)?;
        let version = concat!("Finny ", env!("CARGO_PKG_VERSION"));
        add(menu, MF_GRAYED, 0, version, version)?;
        add(menu, MF_STRING, 5, "Salir", "Quit")?;
        let mut cursor = POINT::default();
        GetCursorPos(&mut cursor)?;
        // Windows exige el foco para que el menú se cierre al hacer clic fuera.
        let _ = SetForegroundWindow(hwnd);
        let flags = TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON;
        let chosen = TrackPopupMenu(menu, flags, cursor.x, cursor.y, None, hwnd, None);
        DestroyMenu(menu)?;
        Ok(match chosen.0 {
            1 => Some(Choice::Character),
            2 => Some(Choice::Name),
            3 => Some(Choice::Autostart),
            4 => Some(Choice::Updates),
            5 => Some(Choice::Exit),
            6 => Some(Choice::Twitch),
            7 => Some(Choice::Birthday),
            8 => Some(Choice::Walk),
            size @ 11..=14 => Some(Choice::Size(size as usize - 10)),
            20 => Some(Choice::Language(false)),
            21 => Some(Choice::Language(true)),
            _ => None,
        })
    }
}

fn id(hwnd: HWND) -> NOTIFYICONDATAW {
    NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: 1,
        ..Default::default()
    }
}
