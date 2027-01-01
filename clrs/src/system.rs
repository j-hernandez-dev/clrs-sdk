//! Lo que hay que pedir a cada sistema.
#![allow(
    unsafe_code,
    reason = "son llamadas al sistema con datos que no salen de aquí"
)]

use std::sync::OnceLock;

/// Lo que se hace al interrumpir el programa.
type Handler = Box<dyn Fn() + Send + Sync>;

static HANDLER: OnceLock<Handler> = OnceLock::new();

/// Empieza a esperar que la persona pulse `Ctrl` + `C`, o que se cierre la terminal.
///
/// Hay que llamarla antes de abrir ningún hilo: en Linux, uno que ya existiera terminaría el programa por su cuenta.
pub fn watch_interrupts() {
    own::watch_interrupts();
}

/// Lo que se hace entonces. Sólo vale lo primero que se pida; sin nada, el programa termina sin más.
pub fn on_interrupt(handler: impl Fn() + Send + Sync + 'static) {
    // Si ya hay algo, se queda.
    let _ = HANDLER.set(Box::new(handler));
}

/// Prepara la terminal para que entienda los colores. Dice si puede.
pub fn enable_colors() -> bool {
    own::enable_colors()
}

/// Un programa que se abrió sin consola usa la de quien lo abrió, si tiene. Dice si hay dónde escribir.
pub fn join_console() -> bool {
    own::join_console()
}

/// Cuántos segundos se adelanta la hora del equipo a la universal en un momento: depende de si entonces era horario de verano.
/// El momento son los segundos desde que empezó 1970. Si el sistema no lo sabe, ninguno.
pub fn local_offset(seconds: i64) -> i64 {
    own::local_offset(seconds).unwrap_or(0)
}

/// Hace lo que se pidió. Dice si había algo que hacer.
fn interrupt() -> bool {
    HANDLER.get().is_some_and(|handler| {
        handler();
        true
    })
}

#[cfg(windows)]
mod own {
    use windows::Win32::Foundation::{FILETIME, SYSTEMTIME};
    use windows::Win32::System::Console::{
        ATTACH_PARENT_PROCESS, AttachConsole, CONSOLE_MODE, ENABLE_VIRTUAL_TERMINAL_PROCESSING,
        GetConsoleMode, GetStdHandle, STD_ERROR_HANDLE, STD_HANDLE, STD_OUTPUT_HANDLE,
        SetConsoleCtrlHandler, SetConsoleMode,
    };
    use windows::Win32::System::Time::{
        FileTimeToSystemTime, SystemTimeToFileTime, SystemTimeToTzSpecificLocalTimeEx,
    };
    use windows::core::BOOL;

    /// Las partes de un segundo en que Windows cuenta el tiempo.
    const TICKS: i64 = 10_000_000;

    /// Los segundos desde que empezó 1601, que es desde donde cuenta, hasta que empezó 1970.
    const BEFORE_1970: i64 = 11_644_473_600;

    unsafe extern "system" fn handle(_: u32) -> BOOL {
        // Si no había nada que hacer, Windows termina el programa.
        super::interrupt().into()
    }

    pub fn watch_interrupts() {
        // Si no se puede, `Ctrl` + `C` lo termina sin más.
        // SAFETY: `handle` existe mientras exista el programa.
        let _ = unsafe { SetConsoleCtrlHandler(Some(handle), true) };
    }

    pub fn enable_colors() -> bool {
        [STD_OUTPUT_HANDLE, STD_ERROR_HANDLE]
            .into_iter()
            .all(|kind| {
                let mut mode = CONSOLE_MODE::default();
                // SAFETY: sólo se pregunta y se cambia el modo de la consola del programa.
                unsafe {
                    let Ok(handle) = GetStdHandle(kind) else {
                        return false;
                    };

                    // Lo que no es una consola no tiene modo, ni colores.
                    GetConsoleMode(handle, &raw mut mode).is_err()
                        || SetConsoleMode(handle, mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING).is_ok()
                }
            })
    }

    pub fn local_offset(seconds: i64) -> Option<i64> {
        let moment = u64::try_from(seconds.checked_add(BEFORE_1970)?.checked_mul(TICKS)?).ok()?;
        let moment = FILETIME {
            dwLowDateTime: u32::try_from(moment & u64::from(u32::MAX)).ok()?,
            dwHighDateTime: u32::try_from(moment >> 32).ok()?,
        };
        let (mut universal, mut local) = (SYSTEMTIME::default(), SYSTEMTIME::default());
        let mut shown = FILETIME::default();

        // SAFETY: todos los datos existen mientras duran las llamadas, que sólo calculan. Sin una zona, usan la del equipo.
        unsafe {
            FileTimeToSystemTime(&raw const moment, &raw mut universal).ok()?;
            SystemTimeToTzSpecificLocalTimeEx(None, &raw const universal, &raw mut local).ok()?;
            SystemTimeToFileTime(&raw const local, &raw mut shown).ok()?;
        }

        let ticks =
            |time: FILETIME| i64::from(time.dwHighDateTime) << 32 | i64::from(time.dwLowDateTime);

        Some((ticks(shown) - ticks(moment)) / TICKS)
    }

    pub fn join_console() -> bool {
        has_handle(STD_ERROR_HANDLE)
            // SAFETY: sólo se une a una consola que ya existe.
            || (unsafe { AttachConsole(ATTACH_PARENT_PROCESS) }.is_ok()
                && has_handle(STD_ERROR_HANDLE))
    }

    fn has_handle(kind: STD_HANDLE) -> bool {
        // SAFETY: sólo pregunta.
        unsafe { GetStdHandle(kind) }.is_ok_and(|handle| !handle.is_invalid())
    }
}

#[cfg(test)]
mod tests {
    use super::local_offset;

    #[test]
    fn local_time_is_near_the_universal() {
        // En 1970, en 2026 y en 2100. Hay sitios que se adelantan 14 horas, y otros que se atrasan 12.
        for moment in [0, 1_798_728_624, 4_107_542_400] {
            let offset = local_offset(moment);

            assert!((-12 * 3600..=14 * 3600).contains(&offset), "{offset}");
            assert_eq!(offset % 60, 0, "{offset}");
        }
        // Lo que el sistema no puede saber no es un error.
        assert_eq!(local_offset(i64::MAX), 0);
        assert_eq!(local_offset(i64::MIN), 0);
    }
}

#[cfg(not(windows))]
mod own {
    use std::mem::MaybeUninit;
    use std::ptr;
    use std::thread;

    /// Las que llegan al pulsar `Ctrl` + `C`, al pedir que termine y al cerrar la terminal.
    const SIGNALS: [i32; 3] = [libc::SIGINT, libc::SIGTERM, libc::SIGHUP];

    pub fn local_offset(seconds: i64) -> Option<i64> {
        let mut local = MaybeUninit::<libc::tm>::uninit();

        // SAFETY: los dos datos existen mientras dura la llamada, que sólo calcula. Si da algo, llenó el segundo.
        unsafe {
            let is_known = !libc::localtime_r(&raw const seconds, local.as_mut_ptr()).is_null();

            is_known.then(|| local.assume_init().tm_gmtoff)
        }
    }

    pub fn watch_interrupts() {
        let mut signals = MaybeUninit::uninit();
        // SAFETY: `sigemptyset` prepara el conjunto antes de que se use.
        let signals = unsafe {
            libc::sigemptyset(signals.as_mut_ptr());
            for signal in SIGNALS {
                libc::sigaddset(signals.as_mut_ptr(), signal);
            }
            signals.assume_init()
        };

        // Ningún hilo las atiende por su cuenta: las espera uno, que puede hacer cualquier cosa.
        // SAFETY: el conjunto está preparado, y no se pide el anterior.
        unsafe { libc::pthread_sigmask(libc::SIG_BLOCK, &raw const signals, ptr::null_mut()) };

        let watcher = thread::Builder::new()
            .name("interrupciones".to_owned())
            .spawn(move || {
                loop {
                    let mut signal = 0;

                    // SAFETY: los dos datos existen mientras dura la llamada.
                    let has_arrived =
                        unsafe { libc::sigwait(&raw const signals, &raw mut signal) } == 0;

                    if has_arrived && !super::interrupt() {
                        // El código de siempre de un programa que termina por una señal.
                        std::process::exit(128 + signal);
                    }
                }
            });

        if watcher.is_err() {
            // Sin nadie que las espere, que hagan lo de siempre.
            // SAFETY: el conjunto está preparado.
            unsafe {
                libc::pthread_sigmask(libc::SIG_UNBLOCK, &raw const signals, ptr::null_mut());
            }
        }
    }

    pub const fn enable_colors() -> bool {
        true
    }

    pub const fn join_console() -> bool {
        true
    }
}
