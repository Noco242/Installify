//! Adminrechte: prüfen und Installify bei Bedarf einmalig als Administrator
//! neu starten. Danach laufen alle Installationen ohne weitere UAC-Abfrage.

/// Kommandozeilenschalter, mit dem sich die neu gestartete Instanz erkennt.
pub const ELEVATED_FLAG: &str = "--elevated";
/// Die neue Instanz wartet, bis die alte beendet ist (sonst hielte die
/// Einzelinstanz-Sperre sie für ein zweites Installify und beendete sie).
pub const WAIT_PID_PREFIX: &str = "--wait-pid=";

/// Wartet höchstens `timeout`, bis der Prozess `pid` beendet ist.
#[cfg(windows)]
pub fn wait_for_exit(pid: u32, timeout: std::time::Duration) {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{
        OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject,
    };
    // SAFETY: Handle wird nur bei Erfolg benutzt und wieder geschlossen.
    unsafe {
        let handle = OpenProcess(PROCESS_SYNCHRONIZE, 0, pid);
        if handle.is_null() {
            return;
        }
        WaitForSingleObject(handle, timeout.as_millis() as u32);
        CloseHandle(handle);
    }
}

#[cfg(not(windows))]
pub fn wait_for_exit(_pid: u32, _timeout: std::time::Duration) {}

#[cfg(windows)]
pub fn is_elevated() -> bool {
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::Security::{
        GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation,
    };
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

    // SAFETY: Standardaufrufe der Win32-API mit gültigen Zeigern auf lokale Variablen.
    unsafe {
        let mut token: HANDLE = std::ptr::null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return false;
        }
        let mut elevation = TOKEN_ELEVATION { TokenIsElevated: 0 };
        let mut size = 0u32;
        let ok = GetTokenInformation(
            token,
            TokenElevation,
            (&mut elevation as *mut TOKEN_ELEVATION).cast(),
            std::mem::size_of::<TOKEN_ELEVATION>() as u32,
            &mut size,
        );
        CloseHandle(token);
        ok != 0 && elevation.TokenIsElevated != 0
    }
}

#[cfg(not(windows))]
pub fn is_elevated() -> bool {
    false
}

/// Startet Installify als Administrator neu. Gibt `false` zurück, wenn der
/// Benutzer die UAC-Abfrage abgelehnt hat.
#[cfg(windows)]
pub fn relaunch_elevated() -> bool {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    fn wide(s: &std::ffi::OsStr) -> Vec<u16> {
        s.encode_wide().chain(std::iter::once(0)).collect()
    }

    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    let verb = wide("runas".as_ref());
    let file = wide(exe.as_os_str());
    let params = format!("{ELEVATED_FLAG} {WAIT_PID_PREFIX}{}", std::process::id());
    let params = wide(params.as_ref());
    // SAFETY: Alle Zeichenketten sind nullterminiert und leben bis nach dem Aufruf.
    let result = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            file.as_ptr(),
            params.as_ptr(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    // Laut Dokumentation bedeutet ein Wert > 32 Erfolg.
    result as isize > 32
}

#[cfg(not(windows))]
pub fn relaunch_elevated() -> bool {
    false
}
