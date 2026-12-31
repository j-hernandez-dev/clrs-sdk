//! Cómo se explica cada nombre, los del programa y los de las bibliotecas.

use std::collections::HashMap;
use std::fmt::Write;
use std::ops::Range;

use catalog::memory::{Layout, Type};
use catalog::values::{Kind as Value, name_kinds};
use catalog::{Library, find_function, help_for};
use clrsc::Token;

use crate::document::Document;
use crate::reading::{Name, NameId, NameKind, Reading};
use crate::text::as_u32;

/// Las palabras de CLRS y qué hace cada una.
pub const WORDS: [(&str, &str); 17] = [
    ("si", "Inicia una estructura condicional."),
    ("sino", "Inicia una rama alternativa."),
    ("mientras", "Inicia un ciclo condicional."),
    ("para", "Inicia un ciclo controlado por una variable."),
    (
        "hasta",
        "Indica el límite ascendente de un ciclo para; avanza de 1 en 1 salvo que se indique un paso.",
    ),
    (
        "bajahasta",
        "Indica el límite descendente de un ciclo para; retrocede de 1 en 1 salvo que se indique un paso.",
    ),
    (
        "paso",
        "Indica de cuánto en cuánto avanza un ciclo para: un número mayor que cero. La dirección la dan hasta o \
         bajahasta.",
    ),
    (
        "incluir",
        "Incluye en la cabecera otro archivo .clrs o una biblioteca, como «clrs.lib.std»: sus nombres quedan \
         disponibles en este archivo.",
    ),
    ("retornar", "Devuelve un valor desde una función."),
    ("leer", "Lee un valor desde la entrada estándar."),
    ("escribir", "Escribe valores en la salida estándar."),
    ("y", "Operador lógico de conjunción."),
    ("o", "Operador lógico de disyunción."),
    ("no", "Operador lógico de negación."),
    ("VERDAD", "Valor lógico verdadero."),
    ("FALSO", "Valor lógico falso."),
    ("NULO", "Representa la ausencia de un valor."),
];

/// Dónde se declara algo.
pub fn describe_place(name: &Name) -> String {
    let file = name.file.as_ref().map(ToString::to_string);

    describe_place_in(file, name)
}

/// `file` dice en qué archivo. Nada, si es el documento y no hace falta decirlo.
fn describe_place_in(file: Option<String>, name: &Name) -> String {
    let file = file.map_or_else(String::new, |file| format!("{file}, "));
    let place = name.token.location;

    format!(
        "Definición: {file}línea {}, columna {}.",
        place.start_line, place.start_column
    )
}

/// Qué es un nombre.
pub fn describe_name(reading: &Reading, name: &Name) -> String {
    let owner = &name.owner;

    match name.kind {
        NameKind::Structure => {
            let file = name
                .file
                .as_ref()
                .map_or_else(String::new, |file| format!(" declarada en {file}"));
            let size = measure(reading, name).map_or_else(String::new, |bytes| {
                let unit = if bytes == 1 { "byte" } else { "bytes" };

                format!(" Cada una ocupa {bytes} {unit}.")
            });

            format!("Estructura{file}.{size}")
        }
        NameKind::Function | NameKind::Method => describe_function(reading, name).documentation,
        NameKind::Parameter if name.is_receiver => {
            format!("La estructura con la que se llamó a este método de {owner}.")
        }
        NameKind::Parameter => format!("Parámetro de {owner}."),
        NameKind::Variable | NameKind::Field => {
            "Variable declarada mediante su primera asignación; existe hasta el final de su bloque."
                .to_owned()
        }
    }
}

/// Las estructuras que se miran, a lo más, para saber cuánto ocupa una con las que lleva dentro.
const MAXIMUM_INNER: usize = 1000;

/// Los bytes que ocupa una estructura. Nada, si algún campo no tiene todavía un tipo.
fn measure(reading: &Reading, structure: &Name) -> Option<u32> {
    measure_with(reading, structure, &mut HashMap::new()).map(|(size, _)| size)
}

/// Lo que ocupa y de qué número es múltiplo su dirección. En `known` está lo que ya se midió y, sin medida, lo que se está
/// midiendo: una que se lleva dentro a sí misma no se puede medir.
fn measure_with(
    reading: &Reading,
    structure: &Name,
    known: &mut HashMap<String, Option<(u32, u32)>>,
) -> Option<(u32, u32)> {
    if let Some(measure) = known.get(&structure.text) {
        return *measure;
    }
    if known.len() > MAXIMUM_INNER {
        return None;
    }
    known.insert(structure.text.clone(), None);

    let fields: Vec<_> = structure
        .fields
        .iter()
        .map(|&field| {
            let written = &reading.name(field).value_type;

            match Type::from_name(written) {
                Some(kind) => Some(kind.measure()),
                None => {
                    let inner = reading.structure_called(written)?;

                    measure_with(reading, reading.name(inner), known)
                }
            }
        })
        .collect::<Option<_>>()?;
    let measure = (!fields.is_empty()).then(|| {
        let layout = Layout::of(fields);

        (layout.size, layout.alignment)
    });

    known.insert(structure.text.clone(), measure);
    measure
}

/// La estructura entera, como se declara, sin sus métodos.
pub fn describe_structure(reading: &Reading, structure: &Name) -> String {
    let mut text = structure.text.clone();

    for &field in &structure.fields {
        write!(text, "\n    {}", describe_field(reading.name(field)))
            .expect("un texto siempre admite más");
    }
    text
}

fn describe_field(field: &Name) -> String {
    if field.value_type.is_empty() {
        field.text.clone()
    } else {
        format!("{}: {}", field.text, field.value_type)
    }
}

/// Los que tienen el mismo nombre pueden ser de varias estructuras, y distintos en cada una.
pub fn describe_field_signature(fields: &[&Name]) -> String {
    let first = fields[0];
    let signature = describe_field(first);

    if fields
        .iter()
        .any(|field| describe_field(field) != signature)
    {
        first.text.clone()
    } else {
        signature
    }
}

/// De qué estructuras son unos campos con el mismo nombre.
pub fn describe_fields(fields: &[&Name]) -> String {
    let describe = |field: &Name| format!("{}. {}", field.owner, describe_place(field));

    if let [only] = fields {
        return format!("Campo de {}", describe(only));
    }

    let mut text = format!("Campo de {} estructuras:\n", fields.len());

    for field in fields {
        write!(
            text,
            "\n- `{}` de {}",
            describe_field(field),
            describe(field)
        )
        .expect("un texto siempre admite más");
    }
    text
}

/// Los nombres de una lectura.
pub fn names_of<'a>(reading: &'a Reading, ids: &[NameId]) -> Vec<&'a Name> {
    ids.iter().map(|&id| reading.name(id)).collect()
}

// ---- Funciones, procedimientos y métodos

/// Cómo se llama a una función y qué se sabe de ella. Es lo mismo en una explicación, en una sugerencia y al escribir la
/// llamada.
#[derive(Debug)]
pub struct Subprogram {
    /// `Función Nombre(a, b) → Número`.
    pub signature: String,
    pub parameters: Vec<Parameter>,
    /// Qué hace, qué devuelve y dónde se declara o de qué biblioteca es.
    pub documentation: String,
}

/// Lo más ancho que se deja en una línea de una sugerencia: su panel es estrecho, y hay editores que cortan el código que no cabe.
const NARROW: usize = 28;

impl Subprogram {
    /// La firma para un sitio estrecho. Si no cabe en una línea, lo que devuelve va en otra y, si hace falta, cada parámetro también.
    pub fn narrow_signature(&self) -> String {
        let fits = |text: &str| text.chars().count() <= NARROW;
        let (call, returns) = self
            .signature
            .split_once(" → ")
            .map_or((&*self.signature, None), |(call, returns)| {
                (call, Some(returns))
            });

        if fits(&self.signature) {
            return self.signature.clone();
        }
        if self.parameters.is_empty() || fits(call) {
            return returns.map_or_else(
                || call.to_owned(),
                |returns| format!("{call}\n    → {returns}"),
            );
        }

        let name = call.split_once('(').map_or(call, |(name, _)| name);
        let parameters: Vec<_> = self
            .parameters
            .iter()
            .map(|parameter| format!("    {}", parameter.name))
            .collect();
        let returns = returns.map_or_else(String::new, |returns| format!(" → {returns}"));

        format!("{name}(\n{}\n){returns}", parameters.join(",\n"))
    }
}

/// Un parámetro de una firma.
#[derive(Debug)]
pub struct Parameter {
    /// Su nombre, con sus corchetes.
    pub name: String,
    /// Dónde está en la firma, en unidades de UTF-16.
    pub place: Range<u32>,
    /// Qué es, si no basta con su nombre.
    pub help: Option<&'static str>,
}

/// Lo que hay que saber de una función para escribir su firma.
struct Header<'a> {
    /// La estructura de un método. Vacía, si puede ser de varias.
    owner: Option<&'a str>,
    name: &'a str,
    parameters: &'a [String],
    /// Las clases de valor que puede devolver. Nada, si no devuelve ninguno.
    returns: Option<Vec<Value>>,
}

impl Header<'_> {
    /// Cómo se llama lo que declara, y cómo se dice que se definió.
    const fn kind(&self) -> (&'static str, &'static str) {
        match (self.owner, &self.returns) {
            (Some(_), _) => ("Método", "método definido"),
            (None, Some(_)) => ("Función", "función definida"),
            (None, None) => ("Procedimiento", "procedimiento definido"),
        }
    }

    fn sign(&self) -> (String, Vec<Parameter>) {
        let mut text = format!("{} ", self.kind().0);
        let mut parameters = Vec::new();

        if let Some(owner) = self.owner.filter(|owner| !owner.is_empty()) {
            text += owner;
            text.push('.');
        }
        text += self.name;
        text.push('(');
        for (index, name) in self.parameters.iter().enumerate() {
            if index > 0 {
                text += ", ";
            }

            let start = as_u32(text.encode_utf16().count());

            text += name;
            parameters.push(Parameter {
                name: name.clone(),
                place: start..as_u32(text.encode_utf16().count()),
                help: None,
            });
        }
        text.push(')');
        if let Some(returns) = &self.returns {
            text += " → ";
            text += &name_kinds(returns);
        }
        (text, parameters)
    }

    fn describe_returns(&self) -> Option<String> {
        self.returns.as_ref().map(|kinds| {
            let hint = if kinds.is_empty() {
                " Su tipo depende de cada llamada."
            } else {
                ""
            };

            format!("Devuelve: **{}**.{hint}", name_kinds(kinds))
        })
    }

    /// `description` es qué hace, si se sabe, y `origin`, de dónde sale.
    fn describe(&self, description: Option<&str>, origin: String) -> Subprogram {
        let (signature, parameters) = self.sign();
        let documentation = [
            description.map(str::to_owned),
            self.describe_returns(),
            Some(origin),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join("\n\n");

        Subprogram {
            signature,
            parameters,
            documentation,
        }
    }

    fn describe_place(&self, name: &Name) -> String {
        let file = name.file.as_ref().map_or_else(
            || format!("{} en este documento", self.kind().1),
            ToString::to_string,
        );

        describe_place_in(Some(file), name)
    }
}

fn header_of<'a>(reading: &Reading, name: &'a Name) -> Header<'a> {
    Header {
        owner: (name.kind == NameKind::Method).then_some(&name.owner),
        name: &name.text,
        parameters: &name.parameters,
        returns: reading.returned_by(name).map(|kinds| kinds.list()),
    }
}

/// Una función o un método del programa.
pub fn describe_function(reading: &Reading, name: &Name) -> Subprogram {
    let header = header_of(reading, name);

    header.describe(None, header.describe_place(name))
}

/// Los métodos con el mismo nombre de varias estructuras: a cuál se llama se sabe al ejecutar.
pub fn describe_methods(reading: &Reading, methods: &[&Name]) -> Subprogram {
    if let [only] = methods {
        return describe_function(reading, only);
    }

    let parameters = common_parameters(methods);
    let headers: Vec<_> = methods
        .iter()
        .map(|method| header_of(reading, method))
        .collect();
    let returns = &headers[0].returns;
    let common = Header {
        owner: Some(""),
        name: &methods[0].text,
        parameters: &parameters,
        returns: headers
            .iter()
            .all(|header| header.returns == *returns)
            .then(|| returns.clone())
            .flatten(),
    };
    let mut origin = format!("Método de {} estructuras:\n", methods.len());

    for (header, method) in headers.iter().zip(methods) {
        write!(
            origin,
            "\n- `{}`. {}",
            header.sign().0,
            header.describe_place(method)
        )
        .expect("un texto siempre admite más");
    }
    common.describe(None, origin)
}

/// Los parámetros que tienen en el mismo sitio todos los métodos con un nombre.
fn common_parameters(methods: &[&Name]) -> Vec<String> {
    let [first, others @ ..] = methods else {
        return Vec::new();
    };

    first
        .parameters
        .iter()
        .enumerate()
        .take_while(|(index, parameter)| {
            others
                .iter()
                .all(|other| other.parameters.get(*index) == Some(parameter))
        })
        .map(|(_, parameter)| parameter.clone())
        .collect()
}

/// Una función de biblioteca. `origin` dice de cuál es.
pub fn describe_library_function(name: &str, origin: String) -> Option<Subprogram> {
    let help = help_for(name)?;
    let parameters = library_parameters(name)?;
    let header = Header {
        owner: None,
        name,
        parameters: &parameters,
        returns: help.returns.map(<[Value]>::to_vec),
    };
    let mut described = header.describe(Some(&help.documentation), origin);

    for (parameter, help) in described.parameters.iter_mut().zip(&help.parameters) {
        parameter.help = Some(help);
    }
    Some(described)
}

/// A qué biblioteca pertenece algo, y si el archivo la incluye.
pub fn describe_library(library: Library, is_included: bool) -> String {
    let rest = if is_included {
        "."
    } else {
        ", que este archivo no incluye."
    };

    format!("Biblioteca: `{}`{rest}", library.name())
}

/// La función que nombra una llamada: la del programa o la de una biblioteca.
pub fn describe_called(document: &Document, callee: &Token) -> Option<Subprogram> {
    let reading = document.reading();

    match find_called(reading, callee)? {
        Called::Program(functions) => Some(describe_methods(reading, &functions)),
        Called::Library(library) => describe_library_function(
            reading.text(callee),
            describe_library(library, document.has_library(library)),
        ),
    }
}

/// Los parámetros de la función que nombra una llamada.
pub fn parameters_of_called(reading: &Reading, callee: &Token) -> Option<Vec<String>> {
    match find_called(reading, callee)? {
        Called::Program(functions) => Some(common_parameters(&functions)),
        Called::Library(_) => library_parameters(reading.text(callee)),
    }
}

/// A qué se llama.
enum Called<'a> {
    /// A una función del programa, o a uno de estos métodos.
    Program(Vec<&'a Name>),
    /// A una función de esta biblioteca.
    Library(Library),
}

fn find_called<'a>(reading: &'a Reading, callee: &Token) -> Option<Called<'a>> {
    if reading.is_member_name(callee) {
        let methods = names_of(reading, &reading.members_for(callee));

        return (!methods.is_empty()).then_some(Called::Program(methods));
    }
    if let Some(name) = reading.find(callee) {
        let name = reading.name(name);

        return (name.kind == NameKind::Function).then(|| Called::Program(vec![name]));
    }

    let text = reading.text(callee);

    find_function(text)?;
    Library::of(text).map(Called::Library)
}

fn library_parameters(name: &str) -> Option<Vec<String>> {
    Some(
        find_function(name)?
            .parameters
            .iter()
            .map(|parameter| parameter.name.to_owned())
            .collect(),
    )
}
