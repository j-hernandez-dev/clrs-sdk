//! El icono de un programa que se exporta, visto sin ejecutarlo.
//!
//! El ejecutable tiene que llevarlo antes de abrirse, así que sale de las rutas escritas en `EstablecerIconoAplicacion`: un texto, o
//! una variable a la que sólo se le da uno. La que se calcula al ejecutar no se puede saber.

use std::fs;
use std::path::Path;

use bytecode::{Constant, Function, Instruction, Operand, Program, Register};
use catalog::gui::SET_ICON;
use clrs::package::Icons;
use windowing::AppIcon;

/// Las imágenes que elige un programa como icono.
#[derive(Default)]
pub struct Look {
    /// Las que se pueden usar, con el archivo que nombra el programa, en el orden en que están escritas.
    icons: Vec<(String, AppIcon)>,
    /// Las que no.
    pub unusable: Vec<String>,
    /// Si alguna ruta se calcula al ejecutarlo.
    pub is_computed: bool,
}

impl Look {
    /// Las busca y las abre. Sus rutas parten de `folder`, la carpeta del programa.
    pub fn of(program: &Program, folder: &Path) -> Self {
        let mut look = Self::default();

        for file in written_files(program) {
            match file {
                Written::Nothing => {}
                Written::Computed => look.is_computed = true,
                Written::File(file) => {
                    let is_known = look.icons.iter().any(|(known, _)| known == file)
                        || look.unusable.iter().any(|known| known == file);

                    if is_known {
                        continue;
                    }

                    let icon = fs::read(folder.join(file))
                        .ok()
                        .and_then(|content| AppIcon::read(&content));

                    match icon {
                        Some(icon) => look.icons.push((file.to_owned(), icon)),
                        None => look.unusable.push(file.to_owned()),
                    }
                }
            }
        }
        look
    }

    /// El del ejecutable: el primero que se puede usar.
    pub fn first(&self) -> Option<&(String, AppIcon)> {
        self.icons.first()
    }

    /// Las que el ejecutable lleva dentro, para que no haya que entregar los archivos.
    pub fn carried(&self) -> Icons {
        self.icons
            .iter()
            .filter_map(|(file, icon)| Some((file.clone(), icon.to_png()?.into())))
            .collect()
    }
}

/// Lo que hay escrito en una llamada.
enum Written<'a> {
    File(&'a str),
    /// NULO: el icono de CLRS.
    Nothing,
    Computed,
}

fn written_files(program: &Program) -> Vec<Written<'_>> {
    let is_wanted = |id: usize| program.library.get(id).map(String::as_str) == Some(SET_ICON);

    program
        .functions
        .iter()
        .flat_map(|function| {
            function.code.iter().enumerate().filter_map(
                move |(at, instruction)| match instruction {
                    Instruction::CallLibrary {
                        function: id,
                        first,
                        ..
                    }
                    | Instruction::CallLibraryFrom {
                        function: id,
                        first,
                        ..
                    } if is_wanted(usize::from(id.0)) => Some(read(program, function, at, *first)),
                    _ => None,
                },
            )
        })
        .collect()
}

/// Lo que recibe la llamada que está en `call`: se guarda en su registro justo antes.
fn read<'a>(
    program: &'a Program,
    function: &'a Function,
    call: usize,
    argument: Register,
) -> Written<'a> {
    let before = call.checked_sub(1).map(|at| &function.code[at]);
    let constant = match before {
        Some(Instruction::Copy { target, source }) if *target == argument => {
            if source.is_constant() {
                constant_of(function, *source)
            } else {
                only_value(function, source.as_register())
            }
        }
        Some(Instruction::LoadConstant { target, constant }) if *target == argument => {
            function.constants.get(constant.0 as usize)
        }
        // Una variable del programa principal, que es la primera función.
        Some(Instruction::LoadOuter { target, slot, .. }) if *target == argument => {
            u8::try_from(slot.0)
                .ok()
                .and_then(|slot| only_value(&program.functions[0], Register(slot)))
        }
        _ => None,
    };

    match constant {
        Some(Constant::Text(text)) => Written::File(&program.texts[text.0 as usize]),
        Some(Constant::Null) => Written::Nothing,
        _ => Written::Computed,
    }
}

fn constant_of(function: &Function, source: Operand) -> Option<&Constant> {
    source
        .is_constant()
        .then(|| function.constants.get(source.index()))
        .flatten()
}

/// La constante que tiene una variable, si sólo se le da una.
fn only_value(function: &Function, variable: Register) -> Option<&Constant> {
    let mut values = function
        .code
        .iter()
        .filter_map(|instruction| match instruction {
            Instruction::Copy { target, source } if *target == variable => {
                Some(constant_of(function, *source))
            }
            _ => None,
        });
    let first = values.next()??;

    values.next().is_none().then_some(first)
}

#[cfg(test)]
mod tests {
    use clrs::disk::Disk;
    use clrsc::CompileOptions;

    use super::*;

    /// Lo que se sabe de cada llamada: el archivo, `-` si es NULO o `?` si se calcula.
    fn written(source: &str) -> Vec<String> {
        let source = format!("incluir \"clrs.lib.gui\"\n{source}");
        let program = clrsc::compile("/p/a.clrs", &source, &Disk, CompileOptions::default())
            .expect("no tiene errores");

        written_files(&program)
            .into_iter()
            .map(|file| match file {
                Written::File(file) => file.to_owned(),
                Written::Nothing => "-".to_owned(),
                Written::Computed => "?".to_owned(),
            })
            .collect()
    }

    #[test]
    fn the_path_is_found_where_it_is_written() {
        for (source, expected) in [
            (
                "EstablecerIconoAplicacion(\"logo.png\")\n",
                &["logo.png"][..],
            ),
            (
                "ICONO = \"a.svg\"\nPrincipal()\n    EstablecerIconoAplicacion(ICONO)\n",
                &["a.svg"],
            ),
            (
                "Principal()\n    ruta = \"a.ico\"\n    EstablecerIconoAplicacion(ruta)\n    \
                 EstablecerIconoAplicacion(NULO)\n",
                &["a.ico", "-"],
            ),
            ("EstablecerTema(\"claro\")\n", &[]),
        ] {
            assert_eq!(written(source), expected, "{source}");
        }
    }

    #[test]
    fn a_computed_path_is_not_guessed() {
        for source in [
            "EstablecerIconoAplicacion(\"logo\" + \".png\")\n",
            "Poner(ruta)\n    EstablecerIconoAplicacion(ruta)\nPoner(\"a.png\")\n",
            "ruta = \"a.png\"\nruta = \"b.png\"\nEstablecerIconoAplicacion(ruta)\n",
        ] {
            assert_eq!(written(source), ["?"], "{source}");
        }
    }
}
