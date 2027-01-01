//! Lo que se puede escribir en una posición.

use std::collections::HashSet;
use std::fmt::Write;

use catalog::memory::{OFFSET, Type};
use catalog::standard::{TRY, arguments_given};
use catalog::{Accepts, Library, find_function};

use crate::describe::{
    Subprogram, WORDS, describe_fields, describe_function, describe_library,
    describe_library_function, describe_methods, describe_name, names_of,
};
use crate::document::Document;
use crate::header::IncludePlace;
use crate::reading::statements::Call;
use crate::reading::{Name, NameId, NameKind, Reading};
use crate::text::{Edit, Position};

/// Qué es una sugerencia.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(missing_docs, reason = "cada una se llama como lo que es")]
pub enum SuggestionKind {
    Function,
    Method,
    Variable,
    Parameter,
    Structure,
    Field,
    Type,
    Word,
    Library,
    File,
    Folder,
    Label,
    Tag,
}

/// Algo que se puede escribir.
#[derive(Debug, Clone)]
pub struct Suggestion {
    /// Cómo se llama, y lo que se escribe.
    pub label: String,
    /// Qué es.
    pub kind: SuggestionKind,
    /// Cómo se llama a una función, en CLRS.
    pub signature: Option<String>,
    /// Una línea que describe lo que no es una función.
    pub detail: String,
    /// La explicación.
    pub documentation: String,
    /// Lo que decide su lugar: primero va lo más cercano al cursor. Nada, si vale su nombre.
    pub order: Option<String>,
    /// Los argumentos que hay que escribir, si se escribe como una llamada.
    pub arguments: Option<Vec<String>>,
    /// La biblioteca que falta incluir y el cambio que lo hace.
    pub missing: Option<(Library, Edit)>,
    /// Los bytes que sustituye, si no son los de la palabra que hay en el cursor.
    pub replaces: Option<(usize, usize)>,
}

/// En qué orden se presentan.
mod priority {
    pub const LOCAL: u8 = 0;
    pub const OUTER: u8 = 1;
    pub const LIBRARY: u8 = 2;
    pub const WORD: u8 = 3;
    pub const MISSING_LIBRARY: u8 = 4;
}

impl Suggestion {
    pub(crate) fn new(
        label: impl Into<String>,
        kind: SuggestionKind,
        detail: impl Into<String>,
        documentation: impl Into<String>,
    ) -> Self {
        Self {
            label: label.into(),
            kind,
            signature: None,
            detail: detail.into(),
            documentation: documentation.into(),
            order: None,
            arguments: None,
            missing: None,
            replaces: None,
        }
    }

    fn at(mut self, priority: u8) -> Self {
        self.order = Some(format!("{priority}-{}", self.label));
        self
    }

    /// Una función, que se escribe como una llamada.
    fn calling(name: &str, kind: SuggestionKind, function: Subprogram) -> Self {
        Self {
            signature: Some(function.narrow_signature()),
            arguments: Some(
                function
                    .parameters
                    .iter()
                    .map(|parameter| parameter.name.replace("[]", ""))
                    .collect(),
            ),
            ..Self::new(name, kind, "", function.documentation)
        }
    }

    /// Sólo su nombre: la llamada ya tiene sus paréntesis, o no se la llama.
    fn without_call(mut self) -> Self {
        self.arguments = None;
        self
    }
}

/// Las sugerencias para una posición del código. En un comentario o en una cadena no hay ninguna.
pub fn suggest(document: &Document, position: Position) -> Vec<Suggestion> {
    let reading = document.reading();

    if reading.is_text(position) {
        return Vec::new();
    }

    // Si la llamada ya tiene sus paréntesis, sólo cambia el nombre.
    let is_called = reading
        .word_at(position)
        .is_some_and(|word| reading.has_arguments(&word));
    let mut suggestions = if let Some(members) = reading.members_at(position) {
        let mut suggestions = suggest_members(reading, &members.likely, priority::LOCAL);

        suggestions.extend(suggest_members(reading, &members.others, priority::OUTER));
        suggestions
    } else {
        suggest_names(document, position)
    };

    if is_called {
        suggestions = suggestions
            .into_iter()
            .map(Suggestion::without_call)
            .collect();
    }
    suggestions.sort_by(|left, right| left.order.cmp(&right.order));
    suggestions
}

fn suggest_names(document: &Document, position: Position) -> Vec<Suggestion> {
    let reading = document.reading();
    // Una estructura sólo se escribe donde cabe un tipo.
    let names = reading
        .visible_at(position)
        .into_iter()
        .filter(|visible| visible.name.kind != NameKind::Structure)
        .map(|visible| {
            let priority = if visible.is_local {
                priority::LOCAL
            } else {
                priority::OUTER
            };

            suggest_name(reading, &visible.name, priority)
        });
    let call = reading.call_at(position);
    let library_call = call.as_ref().filter(|call| is_library_call(reading, call));
    let callee = library_call.map_or("", |call| reading.text(&call.callee));
    let argument = library_call.map_or(usize::MAX, |call| call.position);

    let accepts = find_function(callee)
        .and_then(|function| function.parameters.get(argument))
        .map(|parameter| parameter.accepts);

    // El argumento es una función que se nombra sin llamarla.
    if accepts == Some(Accepts::Function) {
        let given = arguments_given(callee).map(usize::from);
        // `Mapear(A, Absoluto)`: también sirven las de la biblioteca que admiten lo que se les da. En `Intentar`, cualquiera.
        let known = Library::Standard
            .functions()
            .iter()
            .filter(|function| match given {
                Some(given) => (function.minimum()..=function.parameters.len()).contains(&given),
                None => callee == TRY,
            })
            .filter_map(|function| suggest_library_function(Library::Standard, function, None));

        return names
            .filter(|name| name.kind == SuggestionKind::Function)
            .filter(|name| {
                let count = name.arguments.as_ref().map_or(0, Vec::len);

                given.is_none_or(|given| given == count)
            })
            .chain(known)
            .map(Suggestion::without_call)
            .collect();
    }

    let missing = missing_libraries(document, position);
    let missing_of =
        |library: Library| missing.iter().find(|(known, _)| *known == library).cloned();
    let types = || {
        Type::ALL.into_iter().map(|kind| Suggestion {
            missing: missing_of(Library::Memory),
            ..Suggestion::new(kind.name(), SuggestionKind::Type, "tipo", kind.help())
                .at(priority::LOCAL)
        })
    };
    let structures = || {
        names_of(reading, &reading.structures())
            .into_iter()
            .map(|structure| suggest_name(reading, structure, priority::LOCAL))
    };

    if reading.expects_field_type(position) {
        let around = reading.structures_around(position);
        let inner: Vec<_> = reading
            .structures()
            .into_iter()
            .filter(|structure| !around.contains(structure))
            .collect();

        return types()
            .chain(
                names_of(reading, &inner)
                    .into_iter()
                    .map(|structure| suggest_name(reading, structure, priority::LOCAL)),
            )
            .collect();
    }
    // `Desplazamiento(Nodo.campo)`: antes del punto sólo cabe una estructura.
    if callee == OFFSET {
        return structures().collect();
    }

    let named_types: Vec<_> = if matches!(accepts, Some(Accepts::Type | Accepts::TypeOrValue)) {
        types().chain(structures()).collect()
    } else {
        Vec::new()
    };

    if accepts == Some(Accepts::Type) {
        return named_types;
    }

    let functions = Library::ALL.into_iter().flat_map(|library| {
        let missing = missing_of(library);

        library.functions().iter().filter_map(move |function| {
            suggest_library_function(library, function, missing.clone())
        })
    });
    let words = WORDS.iter().map(|(word, documentation)| {
        Suggestion::new(
            *word,
            SuggestionKind::Word,
            "palabra del lenguaje",
            *documentation,
        )
        .at(priority::WORD)
    });
    let mut seen = HashSet::new();

    // Un nombre del programa oculta el de la biblioteca.
    names
        .chain(named_types)
        .chain(functions)
        .chain(words)
        .filter(|suggestion| seen.insert(suggestion.label.clone()))
        .collect()
}

/// Si no llama a una función del programa con ese nombre, ni a un método.
fn is_library_call(reading: &Reading, call: &Call) -> bool {
    !reading.is_member_name(&call.callee) && reading.find(&call.callee).is_none()
}

/// Los cambios que incluyen cada biblioteca que el documento no ve. La cabecera va antes de lo que se está escribiendo,
/// aunque todavía no haya nada escrito en esa posición.
fn missing_libraries(document: &Document, position: Position) -> Vec<(Library, Edit)> {
    let source = document.text().as_str();
    let (before, after) = source.split_at(document.text().offset_at(position));
    let place = IncludePlace::find(&format!("{before}x{after}"));

    Library::ALL
        .into_iter()
        .filter(|&library| !document.has_library(library))
        .map(|library| (library, place.add(library.name())))
        .collect()
}

fn suggest_name(reading: &Reading, name: &Name, priority: u8) -> Suggestion {
    let (kind, detail) = match name.kind {
        NameKind::Function => {
            let function = describe_function(reading, name);

            return Suggestion::calling(&name.text, SuggestionKind::Function, function)
                .at(priority);
        }
        NameKind::Parameter => (SuggestionKind::Parameter, "parámetro"),
        NameKind::Structure => (SuggestionKind::Structure, "estructura"),
        NameKind::Variable | NameKind::Field | NameKind::Method => {
            (SuggestionKind::Variable, "variable implícita")
        }
    };

    Suggestion::new(&*name.text, kind, detail, describe_name(reading, name)).at(priority)
}

/// Un mismo nombre puede ser el campo, o el método, de varias estructuras.
fn suggest_members(reading: &Reading, members: &[NameId], priority: u8) -> Vec<Suggestion> {
    let mut groups: Vec<Vec<&Name>> = Vec::new();

    for member in names_of(reading, members) {
        let known = groups
            .iter_mut()
            .find(|group| group[0].kind == member.kind && group[0].text == member.text);

        match known {
            Some(group) => group.push(member),
            None => groups.push(vec![member]),
        }
    }

    groups
        .into_iter()
        .map(|group| {
            let text = &group[0].text;

            if group[0].kind == NameKind::Method {
                let methods = describe_methods(reading, &group);

                return Suggestion::calling(text, SuggestionKind::Method, methods).at(priority);
            }

            let mut owners: Vec<&str> = Vec::new();

            for member in &group {
                if !owners.contains(&&*member.owner) {
                    owners.push(&member.owner);
                }
            }
            Suggestion::new(
                &**text,
                SuggestionKind::Field,
                format!("campo de {}", owners.join(", ")),
                describe_fields(&group),
            )
            .at(priority)
        })
        .collect()
}

/// Una función de una biblioteca sin incluir también se ofrece, después de las disponibles.
fn suggest_library_function(
    library: Library,
    function: &catalog::Function,
    missing: Option<(Library, Edit)>,
) -> Option<Suggestion> {
    let mut origin = describe_library(library, missing.is_none());
    let priority = if missing.is_none() {
        priority::LIBRARY
    } else {
        write!(
            origin,
            " Al elegirla se agrega `incluir \"{}\"` al inicio.",
            library.name()
        )
        .expect("un texto siempre admite más");
        priority::MISSING_LIBRARY
    };
    let described = describe_library_function(function.name, origin)?;

    Some(Suggestion {
        missing,
        ..Suggestion::calling(function.name, SuggestionKind::Function, described).at(priority)
    })
}
