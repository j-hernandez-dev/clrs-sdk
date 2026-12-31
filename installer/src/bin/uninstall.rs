//! El desinstalador de CLRS SDK. Se instala con él.
#![windows_subsystem = "windows"]

use std::process::ExitCode;

#[cfg(windows)]
fn main() -> ExitCode {
    installer::installation::uninstall(std::env::args_os().skip(1))
}

#[cfg(not(windows))]
fn main() -> ExitCode {
    eprintln!("{}", installer::ONLY_WINDOWS);
    ExitCode::FAILURE
}
