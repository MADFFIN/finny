use windows::{
    Win32::{Foundation::*, UI::Shell::*, UI::WindowsAndMessaging::*},
    core::{Result, w},
};

/// Mensaje que recibe la ventana cuando se usa el ratón sobre el icono.
pub const WM_TRAY: u32 = WM_APP + 1;

/// Pone el icono en la bandeja. `png` es el sprite del personaje sin escalar.
pub unsafe fn add(hwnd: HWND, png: &[u8]) {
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
        let _ = Shell_NotifyIconW(NIM_ADD, &data);
        // Windows se queda una copia del icono.
        let _ = DestroyIcon(icon);
    }
}

pub unsafe fn remove(hwnd: HWND) {
    let _ = unsafe { Shell_NotifyIconW(NIM_DELETE, &id(hwnd)) };
}

/// Abre el menú junto al ratón. Devuelve `true` si se eligió «Salir».
pub unsafe fn exit_chosen(hwnd: HWND) -> Result<bool> {
    unsafe {
        let menu = CreatePopupMenu()?;
        AppendMenuW(menu, MF_STRING, 1, w!("Salir"))?;
        let mut cursor = POINT::default();
        GetCursorPos(&mut cursor)?;
        // Windows exige el foco para que el menú se cierre al hacer clic fuera.
        let _ = SetForegroundWindow(hwnd);
        let flags = TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON;
        let chosen = TrackPopupMenu(menu, flags, cursor.x, cursor.y, None, hwnd, None);
        DestroyMenu(menu)?;
        Ok(chosen.0 == 1)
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
