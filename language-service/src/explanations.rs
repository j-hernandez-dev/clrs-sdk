//! La explicación de lo que hay en una posición, la ayuda de una llamada y el nombre de cada parámetro.

use std::ops::Range;

use catalog::Library;
use catalog::memory::Type;
use clrsc::{Location, TokenKind};

use crate::describe::{
    Subprogram, WORDS, describe_called, describe_field_signature, describe_fields,
    describe_function, describe_library, describe_library_function, describe_methods,
    describe_name, describe_place, describe_structure, names_of, parameters_of_called,
};
use crate::document::Document;
use crate::header::read_includes;
use crate::reading::NameKind;
use crate::tags::explain_label;
use crate::text::{Position, start_of};

/// La explicación de algo. Los textos son Markdown.
#[derive(Debug, PartialEq, Eq)]
pub struct Explanation {
    /// Cómo se declara o se escribe, en CLRS.
    pub signature: Option<String>,
    /// Qué es.
    pub documentation: String,
    /// Dónde está lo que se explica.
    pub location: Location,
}

/// Qué es lo que hay en una posición.
pub fn explain(document: &Document, position: Position) -> Option<Explanation> {
    let reading = document.reading();
    let Some(word) = reading.word_at(position) else {
        return explain_included_library(document, position).or_else(|| {
            let (documentation, location) = explain_label(document.text(), position)?;

            Some(Explanation {
                signature: None,
                documentation,
                location,
            })
        });
    };
    let text = reading.text(&word);
    let explained = |signature: String, documentation: String| {
        Some(Explanation {
            signature: Some(signature),
            documentation,
            location: word.location,
        })
    };
    let explained_function =
        |function: Subprogram| explained(function.signature, function.documentation);

    if word.kind == TokenKind::Identifier {
        if reading.is_member_name(&word) {
            let members = names_of(reading, &reading.members_for(&word));

            return match members.first()?.kind {
                NameKind::Method => explained_function(describe_methods(reading, &members)),
                _ => explained(
                    describe_field_signature(&members),
                    describe_fields(&members),
                ),
            };
        }
        if let Some(name) = reading.find(&word) {
            let name = reading.name(name);
            let signature = match name.kind {
                NameKind::Function => {
                    return explained_function(describe_function(reading, name));
                }
                NameKind::Structure => describe_structure(reading, name),
                _ if name.is_receiver => name.text.clone(),
                NameKind::Parameter => {
                    format!("parámetro {}", name.label.as_ref().unwrap_or(&name.text))
                }
                _ => format!("variable {}", name.text),
            };

            return explained(
                signature,
                format!("{} {}", describe_name(reading, name), describe_place(name)),
            );
        }
    }

    if let Some(library) = Library::of(text) {
        let origin = describe_library(library, document.has_library(library));

        return match Type::from_name(text) {
            Some(kind) => explained(
                format!("tipo {text}"),
                format!("{}\n\n{origin}", kind.help()),
            ),
            None => explained_function(describe_library_function(text, origin)?),
        };
    }

    WORDS
        .iter()
        .find(|(known, _)| *known == text)
        .and_then(|(_, documentation)| explained(text.to_owned(), (*documentation).to_owned()))
}

/// La ayuda de la biblioteca que nombra una línea `incluir`.
fn explain_included_library(document: &Document, position: Position) -> Option<Explanation> {
    let text = document.text();
    let offset = text.offset_at(position);
    let include = read_includes(text.as_str())
        .into_iter()
        .find(|include| (include.start..include.end).contains(&offset))?;
    let library = Library::from_name(&include.path)?;

    Some(Explanation {
        signature: Some(format!("incluir \"{}\"", include.path)),
        documentation: library.help().to_owned(),
        location: text.locate(include.start, include.end),
    })
}

/// Lo que se sabe de la llamada que se está escribiendo. Los textos son Markdown.
#[derive(Debug, PartialEq, Eq)]
pub struct CallHelp {
    /// Qué es, su nombre, sus parámetros y lo que devuelve.
    pub signature: String,
    /// Lo que se sabe de ella.
    pub documentation: String,
    /// Sus parámetros.
    pub parameters: Vec<ParameterHelp>,
    /// El que se está escribiendo. Puede no existir.
    pub active: usize,
}

/// Un parámetro de la llamada que se está escribiendo.
#[derive(Debug, PartialEq, Eq)]
pub struct ParameterHelp {
    /// Su nombre.
    pub name: String,
    /// Dónde está en la firma, en unidades de UTF-16.
    pub place: Range<u32>,
    /// Qué es.
    pub documentation: String,
}

/// La ayuda de la llamada que se está escribiendo en una posición.
pub fn explain_call(document: &Document, position: Position) -> Option<CallHelp> {
    let call = document.reading().call_at(position)?;
    let function = describe_called(document, &call.callee)?;

    Some(CallHelp {
        parameters: function
            .parameters
            .into_iter()
            .map(|parameter| ParameterHelp {
                documentation: parameter
                    .help
                    .map_or_else(|| format!("Parámetro «{}».", parameter.name), str::to_owned),
                name: parameter.name,
                place: parameter.place,
            })
            .collect(),
        signature: function.signature,
        documentation: function.documentation,
        active: call.position,
    })
}

/// El nombre de un parámetro, para enseñarlo junto a su argumento.
#[derive(Debug, PartialEq, Eq)]
pub struct ParameterHint {
    /// Dónde empieza el argumento.
    pub position: Position,
    /// El parámetro.
    pub parameter: String,
    /// La función a la que se llama.
    pub function: String,
}

/// Los parámetros de las llamadas que hay entre dos posiciones.
pub fn parameter_hints(document: &Document, first: Position, last: Position) -> Vec<ParameterHint> {
    let reading = document.reading();
    let mut hints = Vec::new();

    for call in reading.calls() {
        let Some(parameters) = parameters_of_called(reading, &call.callee) else {
            continue;
        };

        for (parameter, argument) in parameters.iter().zip(call.arguments) {
            let Some(argument) = argument else {
                continue;
            };
            let position = start_of(argument.location);

            if (first..=last).contains(&position) {
                hints.push(ParameterHint {
                    position,
                    parameter: parameter.replace("[]", ""),
                    function: reading.text(&call.callee).to_owned(),
                });
            }
        }
    }
    hints
}
