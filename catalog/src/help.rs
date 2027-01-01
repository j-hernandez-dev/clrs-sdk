//! Las ayudas de las bibliotecas: qué hace cada función, qué recibe y qué da.
//!
//! Van aparte de las tablas porque sólo las usa el editor: así un ejecutable no las lleva dentro.

mod gui;
mod memory;
mod standard;
mod testing;

use std::collections::HashMap;
use std::fmt::Write;
use std::sync::LazyLock;

use crate::gui::{COMMON_EVENTS, COMMON_PROPERTIES, Component, Moment};
use crate::memory::Type;
use crate::values::Kind;
use crate::{Accepts, Library, Returns, find_function};

/// La ayuda de una función. Los textos son Markdown.
#[derive(Debug)]
pub struct Help {
    /// Qué hace.
    pub documentation: String,
    /// Qué es cada parámetro. Vacío, si basta con sus nombres.
    pub parameters: Vec<String>,
    /// Qué puede devolver. Nada, si no devuelve ningún valor; ninguna clase, si depende de lo que recibe.
    pub returns: Option<&'static [Kind]>,
}

/// Una fila de las tablas de ayudas.
struct Entry {
    name: &'static str,
    documentation: &'static str,
    parameters: &'static [&'static str],
    /// Nada, si basta con lo que dice la tabla de la función.
    returns: Option<&'static [Kind]>,
}

const fn entry(name: &'static str, documentation: &'static str) -> Entry {
    Entry {
        name,
        documentation,
        parameters: &[],
        returns: None,
    }
}

impl Entry {
    const fn receiving(mut self, parameters: &'static [&'static str]) -> Self {
        self.parameters = parameters;
        self
    }

    const fn returning(mut self, returns: &'static [Kind]) -> Self {
        self.returns = Some(returns);
        self
    }
}

static HELP: LazyLock<HashMap<&str, Help>> = LazyLock::new(|| {
    [
        (Library::Standard, standard::ENTRIES),
        (Library::Gui, gui::ENTRIES),
        (Library::Testing, testing::ENTRIES),
        (Library::Memory, memory::ENTRIES),
    ]
    .into_iter()
    .flat_map(|(library, entries)| {
        entries
            .iter()
            .filter_map(move |entry| Some((entry.name, describe(library, entry)?)))
    })
    .collect()
});

/// La ayuda de una función de biblioteca.
pub fn help_for(name: &str) -> Option<&'static Help> {
    HELP.get(name)
}

fn describe(library: Library, entry: &Entry) -> Option<Help> {
    let function = find_function(entry.name)?;
    let mut documentation = entry.documentation.to_owned();
    let mut parameters: Vec<_> = entry
        .parameters
        .iter()
        .map(|&text| text.to_owned())
        .collect();

    if library == Library::Gui {
        if let Some(component) = Component::from_name(entry.name) {
            describe_component(&mut documentation, component);
        }
        for (text, parameter) in parameters.iter_mut().zip(function.parameters) {
            *text = format!("{}. {text}", describe_values(parameter.accepts));
        }
    }

    Some(Help {
        documentation,
        parameters,
        returns: entry.returns.or(kinds_of(function.returns)),
    })
}

const fn kinds_of(returns: Returns) -> Option<&'static [Kind]> {
    Some(match returns {
        Returns::Nothing | Returns::Never => return None,
        Returns::Number => &[Kind::Number],
        Returns::Text => &[Kind::Text],
        Returns::Boolean => &[Kind::Boolean],
        Returns::Array => &[Kind::Array],
        Returns::Pointer => &[Kind::Pointer, Kind::Null],
        Returns::Unknown => &[],
    })
}

/// Las propiedades y los eventos de un componente.
fn describe_component(text: &mut String, component: &Component) {
    let is_widget = component.is_widget();
    let common_properties = if is_widget { COMMON_PROPERTIES } else { &[] };
    let common_events = if is_widget { COMMON_EVENTS } else { &[] };
    let mut add = |line: String| write!(text, "{line}").expect("un texto siempre admite más");

    add("\n\nIdentificador de cadena único dentro de esta ejecución.".to_owned());

    let mut title = "\n\nPropiedades (R: lectura; W: escritura):";

    for property in common_properties.iter().chain(component.properties) {
        let access = match (property.is_readable, property.is_writable) {
            (true, true) => "RW",
            (true, false) => "R",
            _ => "W",
        };

        add(format!(
            "{title}\n- **{}**: {} ({access}).",
            property.name,
            describe_values(property.accepts)
        ));
        title = "";
    }
    title = "\n\nEventos (el primer argumento es el identificador del componente):";
    for event in common_events.iter().chain(component.events) {
        let gives: String = event.gives.iter().map(|name| format!(", {name}")).collect();
        let waits = if event.moment == Moment::Response {
            "respuesta inmediata: Lógico o NULO; no admite espera asincrónica."
        } else {
            "admite espera asincrónica."
        };

        add(format!("{title}\n- **{}(id{gives})**: {waits}", event.name));
        title = "";
    }
}

/// Qué valores admite algo.
fn describe_values(accepts: Accepts) -> String {
    let texts = |texts: &[&str]| {
        texts
            .iter()
            .map(|text| format!("\"{text}\""))
            .collect::<Vec<_>>()
            .join(", ")
    };

    match accepts {
        Accepts::Choice(options) => texts(options),
        Accepts::OptionalChoice(options) => format!("{} o NULO", texts(options)),
        Accepts::Text | Accepts::NonEmptyText | Accepts::Color | Accepts::Component => {
            "Cadena".to_owned()
        }
        Accepts::OptionalText | Accepts::OptionalNonEmptyText | Accepts::OptionalComponent => {
            "Cadena o NULO".to_owned()
        }
        Accepts::Boolean => "Lógico".to_owned(),
        Accepts::Number | Accepts::PositiveNumber | Accepts::Unit | Accepts::Integer { .. } => {
            "Número".to_owned()
        }
        Accepts::OptionalNumber => "Número o NULO".to_owned(),
        Accepts::Texts | Accepts::NonEmptyTexts => "Arreglo de Cadena".to_owned(),
        Accepts::Row => "Arreglo de Cadena o Número o Lógico o NULO".to_owned(),
        Accepts::Rows => "Arreglo de Arreglo de Cadena o Número o Lógico o NULO".to_owned(),
        Accepts::Date | Accepts::Time => "Arreglo".to_owned(),
        Accepts::Selection => "Número o Arreglo de Número".to_owned(),
        Accepts::Filters | Accepts::Nodes => "Arreglo de Arreglo".to_owned(),
        Accepts::Function => "identificador de función CLRS".to_owned(),
        Accepts::Any | Accepts::Type | Accepts::TypeOrValue | Accepts::Value => {
            "valor CLRS".to_owned()
        }
    }
}

impl Library {
    /// Qué contiene.
    pub const fn help(self) -> &'static str {
        match self {
            Self::Standard => {
                "Biblioteca estándar: funciones de matemáticas, estadística, cadenas, arreglos, \
                 tipos y archivos."
            }
            Self::Gui => {
                "Biblioteca de interfaz gráfica: ventanas, controles, eventos, diálogos y temas."
            }
            Self::Testing => {
                "Biblioteca de pruebas: afirmaciones sobre resultados y errores, y entrada y \
                 salida preparadas para probar un programa completo."
            }
            Self::Memory => {
                "Biblioteca de memoria: reservar, usar y liberar bloques de memoria, con errores \
                 que explican qué pasó."
            }
        }
    }
}

impl Type {
    /// Qué guarda y cuánto ocupa.
    pub fn help(self) -> String {
        let holds = match self {
            Self::Integer8 => "Un entero de -128 a 127.",
            Self::Integer16 => "Un entero de -32 768 a 32 767.",
            Self::Integer32 => "Un entero de -2 147 483 648 a 2 147 483 647.",
            Self::Natural8 => "Un entero de 0 a 255.",
            Self::Natural16 => "Un entero de 0 a 65 535.",
            Self::Natural32 => "Un entero de 0 a 4 294 967 295.",
            Self::Real32 => {
                "Un número con decimales y unas 7 cifras exactas: `0.1` se lee como \
                 `0.10000000149011612`."
            }
            Self::Real64 => "Un número con decimales, como los de CLRS.",
            Self::Boolean => "`VERDAD` o `FALSO`.",
            Self::Character => "Una letra o un símbolo, también `ñ` o `😀`.",
            Self::Pointer => "Un puntero a cualquier bloque, o `NULO`.",
        };
        let size = match self.size() {
            1 => "1 byte".to_owned(),
            bytes => format!("{bytes} bytes"),
        };

        format!("{holds}\n\nOcupa {size}.")
    }
}

#[cfg(test)]
mod tests {
    use super::help_for;
    use crate::Library;
    use crate::values::Kind;

    #[test]
    fn every_function_has_its_help() {
        for library in Library::ALL {
            for function in library.functions() {
                let help = help_for(function.name)
                    .unwrap_or_else(|| panic!("falta la ayuda de {}", function.name));

                assert!(!help.documentation.is_empty(), "{}", function.name);
                assert!(
                    help.parameters.is_empty()
                        || help.parameters.len() == function.parameters.len(),
                    "{}",
                    function.name
                );
                // De lo que cuesta una función habla el análisis de complejidad.
                for word in ["GTK", "Gtk", "Node", "costo", "Costo"] {
                    assert!(!help.documentation.contains(word), "{}", function.name);
                }
            }
        }
    }

    #[test]
    fn a_component_lists_its_properties_and_events() {
        let help = help_for("Medidor").unwrap();

        assert_eq!(help.returns, None);
        assert_eq!(help.parameters[1], "Número. Límite inferior.");
        assert!(help.documentation.contains("- **nivel**: "));
        assert!(
            help.documentation
                .contains("- **puntero_entro(id, x, y)**: ")
        );
    }

    #[test]
    fn each_function_says_what_it_returns() {
        for (name, returns) in [
            ("Longitud", Some(&[Kind::Number][..])),
            ("Reservar", Some(&[Kind::Pointer, Kind::Null])),
            ("ReservarConPropiedad", Some(&[Kind::Pointer])),
            ("ElegirArchivo", Some(&[Kind::Text, Kind::Null])),
            ("Obtener", Some(&[])),
            ("Liberar", None),
            ("LanzarError", None),
            ("ObtenerError", Some(&[Kind::Text, Kind::Null])),
        ] {
            assert_eq!(help_for(name).unwrap().returns, returns, "{name}");
        }
    }
}
