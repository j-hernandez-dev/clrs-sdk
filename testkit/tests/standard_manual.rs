//! Lo que dice `docs/libraries/standard.md`: las funciones que hay, sus parámetros y el resultado de sus ejemplos.

use std::fmt::Write;
use std::{fs, io};

use catalog::{Library, help_for};
use clrs_vm::{Console, Environment};
use clrsc::{CompileOptions, Sources, compile};

/// Lo que usan los ejemplos y no dicen de dónde sale.
const START: &str = "n = 3\nm = 2\n";

struct NoFiles;

impl Sources for NoFiles {
    fn find(&self, _path: &str) -> Option<String> {
        None
    }

    fn read(&self, _path: &str) -> io::Result<String> {
        Err(io::ErrorKind::NotFound.into())
    }
}

#[derive(Default)]
struct Written(String);

impl Console for Written {
    fn write_line(&mut self, line: &str) -> io::Result<()> {
        writeln!(self.0, "{line}").map_err(io::Error::other)
    }

    fn read_line(&mut self) -> io::Result<Option<String>> {
        Ok(None)
    }
}

/// Lo que escribe un programa.
fn run(source: &str) -> String {
    let program = compile("/p/a.clrs", source, &NoFiles, CompileOptions::default())
        .unwrap_or_else(|failure| panic!("no compila: {failure:?}\n{source}"));
    let mut written = Written::default();

    if let Err(error) = clrs_vm::run(&program, Environment::new(&mut written)) {
        panic!("{}\n{source}", error.message);
    }
    written.0
}

fn manual() -> String {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../docs/libraries/standard.md");

    fs::read_to_string(path).unwrap().replace("\r\n", "\n")
}

/// Las partes de un texto que van entre dos marcas.
fn between<'a>(text: &'a str, start: &'a str, end: &'a str) -> impl Iterator<Item = &'a str> {
    text.split(start)
        .skip(1)
        .filter_map(move |rest| Some(rest.split_once(end)?.0))
}

#[test]
fn the_tables_have_every_function_with_its_parameters() {
    let manual = manual();
    let mut listed: Vec<_> = manual
        .lines()
        .filter(|line| line.starts_with("| `"))
        .filter_map(|line| line.split('|').nth(1))
        .flat_map(|cell| cell.split('`').skip(1).step_by(2))
        .collect();
    let functions = Library::Standard.functions();
    let mut signatures: Vec<_> = functions
        .iter()
        .map(|function| {
            let parameters: Vec<_> = function.parameters.iter().map(|one| one.name).collect();

            format!("{}({})", function.name, parameters.join(", "))
        })
        .collect();

    listed.sort_unstable();
    signatures.sort_unstable();
    assert_eq!(listed, signatures);
    assert!(manual.contains(&format!("Son {}.", functions.len())));
}

#[test]
fn every_example_does_what_it_says() {
    let manual = manual();
    let mut checked = 0;

    for example in between(&manual, "```clrs\n", "```") {
        let include = "incluir \"clrs.lib.std\"\n";
        let example = example.replace(include, "");
        let mut lines = String::new();
        let mut expected = String::new();

        for line in example.lines() {
            writeln!(lines, "{line}").unwrap();

            let Some((code, result)) = line.split_once("  // ") else {
                continue;
            };

            if !code.starts_with("escribir ") {
                // Lo que se guarda en una variable se escribe después. Si no dice un valor, lo explica.
                let (Some((name, _)), true) = (
                    code.split_once(" = "),
                    result
                        .trim()
                        .starts_with(|first: char| first.is_ascii_digit()),
                ) else {
                    continue;
                };

                writeln!(lines, "escribir {name}").unwrap();
            }
            writeln!(expected, "{}", result.trim()).unwrap();
            checked += 1;
        }

        let written = run(&format!("{include}{START}{lines}"));

        if !expected.is_empty() {
            assert_eq!(written, expected, "{example}");
        }
    }
    assert!(checked >= 4, "sólo {checked}");
}

/// Las llamadas que un texto pone de ejemplo y lo que dice que dan: `Formatear(2.5, 2)` es `"2.50"`, o es 3.
fn mentioned(text: &str) -> Vec<(&str, &str)> {
    ["` es ", "` da "]
        .iter()
        .flat_map(|link| text.match_indices(link))
        .filter_map(|(at, link)| {
            let (_, call) = text[..at].rsplit_once('`')?;
            let (name, arguments) = call.split_once('(')?;
            let rest = &text[at + link.len()..];
            let value = rest.strip_prefix('`').map_or_else(
                || {
                    rest.split(|one: char| !one.is_ascii_digit())
                        .next()
                        .unwrap_or_default()
                },
                |quoted| quoted.split('`').next().unwrap_or_default(),
            );
            // Con el nombre de un parámetro habla de cualquier valor.
            let is_example = Library::of(name) == Some(Library::Standard)
                && !arguments.starts_with(|first: char| first.is_ascii_lowercase());

            (is_example && !value.is_empty()).then_some((call, value))
        })
        .collect()
}

#[test]
fn every_value_it_mentions_is_right() {
    const FUNCTIONS: &str = "Doble(x)\n    retornar 2 * x\nSumar(a, b)\n    retornar a + b\n";

    let manual = manual();
    let helps: Vec<_> = Library::Standard
        .functions()
        .iter()
        .filter_map(|function| help_for(function.name))
        .collect();
    let in_helps = helps.iter().flat_map(|help| mentioned(&help.documentation));
    let examples: Vec<_> = mentioned(&manual).into_iter().chain(in_helps).collect();

    for (call, value) in &examples {
        assert_eq!(
            run(&format!(
                "incluir \"clrs.lib.std\"\n{FUNCTIONS}escribir [{call}]"
            )),
            run(&format!("escribir [{value}]")),
            "`{call}` es `{value}`"
        );
    }
    assert!(examples.len() >= 15, "{examples:#?}");
}
