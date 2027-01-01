//! Lo que dicen los documentos de `clrs.lib.gui`: los componentes que hay, qué admite cada uno y cuánto vale al crearlo.

use std::{fs, io};

use catalog::gui::{COMMON_EVENTS, COMMON_PROPERTIES, COMPONENTS, Component, Event, Property};
use catalog::{Accepts, Library, number_text};
use clrs_vm::gui::{Datum, Model, Outcome, Problem};
use clrsc::{CompileOptions, Sources, compile};

struct NoFiles;

impl Sources for NoFiles {
    fn find(&self, _path: &str) -> Option<String> {
        None
    }

    fn read(&self, _path: &str) -> io::Result<String> {
        Err(io::ErrorKind::NotFound.into())
    }
}

fn document(name: &str) -> String {
    let path = format!("{}/../docs/libraries/{name}.md", env!("CARGO_MANIFEST_DIR"));

    fs::read_to_string(path).unwrap().replace("\r\n", "\n")
}

/// La parte que empieza en un título, hasta el siguiente del mismo nivel o de uno mayor.
fn section<'a>(text: &'a str, title: &str) -> &'a str {
    let (_, rest) = text
        .split_once(&format!("\n{title}\n"))
        .unwrap_or_else(|| panic!("falta «{title}»"));
    let end = ["\n## ", "\n### "]
        .iter()
        .filter_map(|next| rest.find(next))
        .min();

    &rest[..end.unwrap_or(rest.len())]
}

/// Las filas de las tablas cuya primera columna se llama así, sin las comillas de su primera casilla.
fn rows<'a>(text: &'a str, heading: &str) -> Vec<Vec<&'a str>> {
    let mut is_inside = false;
    let mut found = Vec::new();

    for line in text.lines() {
        if line.starts_with(&format!("| {heading} |")) {
            is_inside = true;
        } else if !line.starts_with('|') {
            is_inside = false;
        } else if is_inside && !line.starts_with("| ---") {
            found.push(
                line.trim_matches('|')
                    .split(" | ")
                    .map(|cell| cell.trim().trim_matches('`'))
                    .collect(),
            );
        }
    }
    found
}

fn check_properties(name: &str, text: &str, properties: &[Property]) {
    let listed: Vec<_> = rows(text, "Propiedad")
        .iter()
        .map(|row| {
            (
                row[0].to_owned(),
                !row[2].contains("Sólo se escribe"),
                !row[2].contains("Sólo se lee"),
            )
        })
        .collect();
    let expected: Vec<_> = properties
        .iter()
        .map(|one| (one.name.to_owned(), one.is_readable, one.is_writable))
        .collect();

    assert_eq!(listed, expected, "propiedades de {name}");
}

fn check_events(name: &str, text: &str, events: &[Event]) {
    let listed: Vec<_> = rows(text, "Evento")
        .iter()
        .map(|row| format!("{}({})", row[0], row[1]))
        .collect();
    let expected: Vec<_> = events
        .iter()
        .map(|one| {
            let values: Vec<_> = std::iter::once("id")
                .chain(one.gives.iter().copied())
                .collect();

            format!("{}({})", one.name, values.join(", "))
        })
        .collect();

    assert_eq!(listed, expected, "eventos de {name}");
}

#[test]
fn every_component_has_its_properties_events_and_actions() {
    let manual = document("gui-reference");
    let all = section(&manual, "## Lo que tienen todos");

    check_properties("todos", all, COMMON_PROPERTIES);
    check_events("todos", all, COMMON_EVENTS);
    assert_eq!(manual.matches("\n### `").count(), COMPONENTS.len());

    for component in COMPONENTS {
        let name = component.name;
        let text = section(&manual, &format!("### `{name}`"));
        let parameters: Vec<_> = parameters(component).iter().map(|one| one.0).collect();

        assert!(
            text.contains(&format!("`{name}({})` · ", parameters.join(", "))),
            "{name}({})",
            parameters.join(", ")
        );
        if name == "VentanaAplicacion" {
            assert!(text.contains("lo mismo que `Ventana`"));
            continue;
        }
        check_properties(name, text, component.properties);
        check_events(name, text, component.events);
        for action in component.actions {
            assert!(
                text.contains(&format!("`{action}`")) || text.contains(&format!("`{action}(")),
                "a {name} le falta {action}"
            );
        }
    }
}

/// Lo que recibe la función que crea un componente.
fn parameters(component: &Component) -> Vec<(&'static str, Accepts)> {
    Library::Gui
        .functions()
        .iter()
        .find(|function| function.name == component.name)
        .expect("lo crea una función")
        .parameters
        .iter()
        .map(|one| (one.name, one.accepts))
        .collect()
}

/// Un valor que sirve para crear un componente.
fn example(name: &str, accepts: Accepts) -> Datum {
    let text = |text: &str| Datum::Text(text.to_owned());

    match accepts {
        Accepts::Component if name == "destino" => text("ventana"),
        Accepts::Component => text("id"),
        // Una imagen que no existe se ve como otra cosa.
        Accepts::Text if name == "archivo" => text("program-32.png"),
        Accepts::OptionalComponent => Datum::Null,
        Accepts::Choice(options) => text(options[0]),
        Accepts::Texts | Accepts::NonEmptyTexts => Datum::Array(vec![text("a"), text("b")]),
        Accepts::Number if name == "maximo" => Datum::Number(9.0),
        Accepts::Number | Accepts::PositiveNumber | Accepts::Integer { .. } => Datum::Number(2.0),
        _ => text("texto"),
    }
}

/// Como se escribe en los documentos.
fn shown(datum: &Datum) -> String {
    match datum {
        Datum::Null => "NULO".to_owned(),
        Datum::Boolean(true) => "VERDAD".to_owned(),
        Datum::Boolean(false) => "FALSO".to_owned(),
        Datum::Number(number) => number_text(*number),
        Datum::Text(text) => format!("\"{text}\""),
        Datum::Array(items) => {
            format!(
                "[{}]",
                items.iter().map(shown).collect::<Vec<_>>().join(", ")
            )
        }
    }
}

fn call(model: &mut Model, name: &str, arguments: &[Datum]) -> Result<Datum, Problem> {
    match model.perform(name, arguments)? {
        Outcome::Value(value) => Ok(value),
        other => panic!("{name} no da un valor, sino {other:?}"),
    }
}

#[test]
fn every_initial_value_is_the_one_it_says() {
    let manual = document("gui-reference");
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../windowing/icon");
    let all = rows(section(&manual, "## Lo que tienen todos"), "Propiedad");
    let mut checked = 0;

    for component in COMPONENTS {
        let mut model = Model::new(Some(folder.into()), [2000, 1, 1], false);
        let text = |text: &str| Datum::Text(text.to_owned());
        let given: Vec<_> = parameters(component)
            .iter()
            .map(|&(name, accepts)| (name, example(name, accepts)))
            .collect();
        let arguments: Vec<_> = given.iter().map(|(_, value)| value.clone()).collect();

        call(&mut model, "Ventana", &[text("ventana"), text("Título")]).expect("se puede crear");
        call(&mut model, component.name, &arguments).expect("se puede crear");

        let own = rows(
            section(&manual, &format!("### `{}`", component.name)),
            "Propiedad",
        );
        let common = all.iter().filter(|_| component.is_widget());

        for row in own.iter().chain(common) {
            let (name, said) = (row[0], row[3]);

            if component.property(name).is_some_and(|one| !one.is_readable) {
                continue;
            }

            let value = call(&mut model, "Obtener", &[text("id"), text(name)]).expect(name);
            let argument = |wanted: &str| {
                given
                    .iter()
                    .find(|(name, _)| *name == wanted)
                    .map(|(_, value)| shown(value))
            };
            let expected = match said {
                "Su argumento" => argument(name),
                "El argumento `incremento" => argument("incremento"),
                "minimo" => argument("minimo"),
                // Lo que se explica con palabras tiene sus propias pruebas.
                _ if said.contains(' ') && !said.starts_with('[') => None,
                _ => Some(said.to_owned()),
            };

            // Estas dos empiezan en otro sitio en un interruptor, y lo dice su apartado.
            if component.name == "Interruptor" && name.starts_with("alineacion") {
                continue;
            }
            if let Some(expected) = expected {
                assert_eq!(shown(&value), expected, "{}.{name}", component.name);
                checked += 1;
            }
        }
    }
    assert!(checked > 700, "sólo {checked}");
}

/// Las líneas sueltas no llevan la inclusión, para enseñar sólo lo que explican.
#[test]
fn every_example_compiles() {
    let mut checked = 0;

    for name in ["gui", "gui-reference"] {
        let manual = document(name);

        for example in manual.split("```clrs\n").skip(1) {
            let (example, _) = example.split_once("```").expect("el ejemplo termina");
            let include = if example.starts_with("incluir") {
                ""
            } else {
                "incluir \"clrs.lib.gui\"\n"
            };
            let source = format!("{include}{example}");

            if let Err(failure) = compile("/p/a.clrs", &source, &NoFiles, CompileOptions::default())
            {
                panic!("no compila: {failure:?}\n{source}");
            }
            checked += 1;
        }
    }
    assert!(checked >= 8, "sólo {checked}");
}

/// Los errores que da un componente están en la guía, y ninguno más.
#[test]
fn the_guide_has_every_error() {
    let manual = document("gui");
    let mut listed: Vec<_> = rows(&manual, "Código")
        .iter()
        .map(|row| row[0].to_owned())
        .collect();
    let mut codes: Vec<_> = Problem::ALL
        .iter()
        .map(|problem| problem.code().to_owned())
        .collect();

    listed.sort_unstable();
    codes.sort_unstable();
    assert_eq!(listed, codes);
}
