//! `clrs exportar`.
//!
//! El ejecutable es una copia de CLRS VM con el programa dentro. Hay dos bases, que están junto a `clrs`: la de los programas
//! con ventanas pesa mucho más, y los demás no la necesitan. Su icono es el que elige el programa: ver `look`.

use std::env::consts::EXE_SUFFIX;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use bytecode::{Instruction, Program};
use catalog::Library;
use clrs::faults::{Purpose, show_problem};
use clrs::package::{Package, attach};
use clrs::portable::{set_icon, show_console};
use clrs::style::Style;

use super::compile::prepare_to_deliver;
use super::look::Look;
use super::{create, short, size_text};
use crate::FAILURE;

/// Crea un ejecutable.
pub fn start(path: &Path, output: Option<PathBuf>) -> ExitCode {
    let Some((source, program)) = prepare_to_deliver(path, "exporta") else {
        return ExitCode::from(FAILURE);
    };
    let output = output.map_or_else(
        || {
            source
                .path
                .with_extension(EXE_SUFFIX.trim_start_matches('.'))
        },
        with_suffix,
    );
    let look = Look::of(&program, source.path.parent().unwrap_or(Path::new("")));
    let created = if output == source.path {
        Err(
            "El ejecutable no puede llamarse como el programa. Indica otro nombre con «--salida»."
                .to_owned(),
        )
    } else {
        let package = Package {
            program,
            icons: look.carried(),
        };

        build(&package, &look).and_then(|bytes| {
            create(&output, &bytes, true)?;
            Ok((bytes.len(), package.program))
        })
    };

    match created {
        Ok((size, program)) => {
            show_created(&output, size, &program, &look);
            ExitCode::SUCCESS
        }
        Err(problem) => {
            show_problem(Purpose::Build, &source.name(), &problem);
            ExitCode::from(FAILURE)
        }
    }
}

/// En Windows un ejecutable tiene que terminar en `.exe`. Lo demás del nombre se deja como está.
fn with_suffix(path: PathBuf) -> PathBuf {
    let has_suffix = path.to_string_lossy().to_lowercase().ends_with(EXE_SUFFIX);

    if has_suffix {
        return path;
    }

    let mut path = path.into_os_string();

    path.push(EXE_SUFFIX);
    path.into()
}

fn build(package: &Package, look: &Look) -> Result<Vec<u8>, String> {
    let program = &package.program;
    let has_windows = uses_windows(program);
    let name = format!(
        "clrs-{}{EXE_SUFFIX}",
        if has_windows { "gui" } else { "console" }
    );
    let mut bytes = std::env::current_exe()
        .map(|own| own.with_file_name(&name))
        .and_then(fs::read)
        .map_err(|error| {
            format!(
                "No se pudo leer {name}, que va junto a clrs: {error}. Vuelve a instalar CLRS SDK."
            )
        })?;

    if has_windows
        && has(program, |instruction| {
            matches!(instruction, Instruction::Read { .. })
        })
    {
        show_console(&mut bytes);
    }
    if cfg!(windows)
        && let Some((_, icon)) = look.first()
    {
        let is_changed = icon
            .to_ico()
            .is_some_and(|icon| set_icon(&mut bytes, &icon));

        // La base la hizo el SDK, así que se entiende.
        if !is_changed {
            return Err(format!(
                "No se pudo cambiar el icono de {name}. Vuelve a instalar CLRS SDK."
            ));
        }
    }
    attach(&mut bytes, package);
    Ok(bytes)
}

fn uses_windows(program: &Program) -> bool {
    program
        .library
        .iter()
        .any(|name| Library::of(name) == Some(Library::Gui))
}

fn has(program: &Program, is_wanted: impl Fn(&Instruction) -> bool) -> bool {
    program
        .functions
        .iter()
        .flat_map(|function| &function.code)
        .any(is_wanted)
}

fn show_created(path: &Path, size: usize, program: &Program, look: &Look) {
    let style = Style::output();
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let system = if cfg!(windows) { "Windows" } else { "Linux" };

    println!(
        "{}",
        style.success(&format!("Se creó {} ({}).", short(path), size_text(size)))
    );
    println!("  Funciona en {system} de 64 bits sin instalar nada.");
    if cfg!(windows)
        && uses_windows(program)
        && has(program, |instruction| {
            matches!(instruction, Instruction::Write { .. })
        })
        && !has(program, |instruction| {
            matches!(instruction, Instruction::Read { .. })
        })
    {
        println!("  Lo que muestra con «escribir» sólo se ve si se abre desde una terminal.");
    }
    show_look(look, style);
    println!(
        "{}",
        style.soft(&format!(
            "  Lleva dentro las licencias de lo que usa: {name} --licencias"
        ))
    );
}

/// Dice de dónde sale el icono, o por qué no es el que se pidió.
fn show_look(look: &Look, style: Style) {
    let owner = if cfg!(windows) {
        "Su icono"
    } else {
        // Un ejecutable de Linux no tiene ninguno.
        "El icono de sus ventanas"
    };

    if let Some((file, _)) = look.first() {
        println!("  {owner} es {file}, y lo lleva dentro.");
    }
    for file in &look.unusable {
        println!(
            "{}",
            style.alert(&format!(
                "  «{file}» no se puede usar como icono: no existe, o no es una imagen PNG, JPEG, GIF, BMP, ICO o SVG."
            ))
        );
    }
    if look.is_computed && look.first().is_none() {
        println!(
            "  Lleva el icono de CLRS: la ruta del suyo se calcula al ejecutarlo. Para que lo lleve, escríbela en \
             EstablecerIconoAplicacion."
        );
    }
}
