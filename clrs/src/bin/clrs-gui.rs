//! La base de los ejecutables que usan ventanas. En Windows no abre una consola.
#![windows_subsystem = "windows"]

use std::process::ExitCode;

use clrs::exported::{Base, run_own};
use windowing::SystemScreen;

fn main() -> ExitCode {
    run_own(&Base {
        screen: Some(&SystemScreen::default()),
        today: windowing::today(),
        notices: &[
            include_str!("../../notices/base.txt"),
            include_str!("../../notices/gui.txt"),
        ],
    })
}
