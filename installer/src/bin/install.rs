//! El instalador de CLRS SDK.
#![windows_subsystem = "windows"]

use std::process::ExitCode;

#[cfg(windows)]
fn main() -> ExitCode {
    /// Lo que se instala. Lo prepara `pack`.
    const PACKAGE: &[u8] = include_bytes!(env!("CLRS_SDK_PACKAGE"));

    installer::installation::install(PACKAGE, std::env::args_os().skip(1))
}

#[cfg(not(windows))]
fn main() -> ExitCode {
    eprintln!("{}", installer::ONLY_WINDOWS);
    ExitCode::FAILURE
}
