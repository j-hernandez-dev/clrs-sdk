//! Los usos de `nodo.campo` y de `nodo.Metodo()` que fallarían siempre. Una variable puede apuntar a una
//! estructura u otra según el momento, así que lo demás se comprueba al ejecutar.

use std::collections::{HashMap, HashSet};

use catalog::Library;
use catalog::memory::{self, COPY, OFFSET};
use catalog::standard::LENGTH;

use super::calls::explain_method_arguments;
use super::{is_function, missing_memory, variable_for, with_similar};
use crate::ast::{Expression, ExpressionKind, Function, Name, Structure};
use crate::errors::{Code, DeclaredKind, Error};
use crate::location::{FileId, Location};
use crate::semantics::symbols::{InnerStructure, Names, SymbolId};
use crate::semantics::usages::{Parent, Usage, Usages};
use crate::semantics::values::{Kinds, Values};
use crate::text::{find_similar, suggest};

/// Como se lee la longitud de un arreglo en el libro y en muchos lenguajes.
const LENGTH_FIELDS: [&str; 2] = ["longitud", "length"];

pub(crate) fn check(
    names: &Names<'_>,
    usages: &Usages<'_>,
    values: &Values<'_>,
    errors: &mut Vec<Error>,
) {
    let members = Members {
        names,
        values,
        declarations: usages.declarations(names),
        offsets: usages
            .calls
            .iter()
            .filter_map(|usage| offset_place(names, usage))
            .flat_map(fields_in)
            .collect(),
    };

    errors.extend(
        usages
            .fields
            .iter()
            .filter_map(|usage| members.explain_field(usage)),
    );
    errors.extend(
        usages
            .method_calls
            .iter()
            .filter_map(|usage| members.explain_call(usage)),
    );
    errors.extend(
        usages
            .assigned
            .iter()
            .filter_map(|(target, value)| members.explain_whole(target, Some(value))),
    );
    for usage in &usages.calls {
        if let Some(field) = offset_place(names, usage)
            && !members.is_field_of_structure(field)
        {
            errors.push(Error::new(
                Code::FieldExpected,
                format!(
                    "«{OFFSET}» necesita una estructura y uno de sus campos, como en \
                     «{OFFSET}(Nodo.clave)»."
                ),
                field.location,
            ));
        }
    }
}

struct Members<'a> {
    names: &'a Names<'a>,
    values: &'a Values<'a>,
    /// Las declaraciones de cada función.
    declarations: HashMap<SymbolId, Vec<&'a Function>>,
    /// Los campos de cada `Desplazamiento(Persona.nacimiento.dia)`, que salen de una estructura y no de un puntero.
    offsets: HashSet<Location>,
}

/// Lo que recibe una llamada a `Desplazamiento`. De un argumento que falta avisa `calls`.
fn offset_place<'a>(names: &Names<'_>, usage: &Usage<'a>) -> Option<&'a Expression> {
    match &usage.expression.kind {
        ExpressionKind::Call {
            function,
            arguments,
        } if is_function(names, function, OFFSET) => arguments.first(),
        _ => None,
    }
}

/// De `Persona.nacimiento.dia`, dónde están él mismo y `Persona.nacimiento`.
fn fields_in(place: &Expression) -> impl Iterator<Item = Location> {
    std::iter::successors(Some(place), |place| match &place.kind {
        ExpressionKind::Field { object, .. } => Some(object),
        _ => None,
    })
    .filter(|place| matches!(place.kind, ExpressionKind::Field { .. }))
    .map(|place| place.location)
}

impl<'a> Members<'a> {
    /// Los campos de las estructuras que ve un archivo, en su orden.
    fn fields_from(&self, file: FileId) -> impl Iterator<Item = &'a str> {
        self.names
            .structures_from(file)
            .flat_map(|(_, structure)| &structure.fields)
            .map(|field| field.name.text.as_str())
    }

    /// Los métodos de las estructuras que ve un archivo, en su orden.
    fn methods_from(&self, file: FileId) -> impl Iterator<Item = &'a str> {
        self.names
            .structures_from(file)
            .flat_map(|(structure, _)| self.names.methods_of(structure))
            .map(|method| method.name)
    }

    /// La estructura que nombra una expresión, y no un puntero a una.
    fn structure_named(&self, value: &Expression) -> Option<SymbolId> {
        let ExpressionKind::Variable(_) = &value.kind else {
            return None;
        };

        self.names
            .at(value.location)
            .filter(|&symbol| self.names.symbol(symbol).is(DeclaredKind::Structure))
    }

    /// Si es un campo de una estructura, o de una que lleva dentro: `Persona.nacimiento.dia`.
    fn is_field_of_structure(&self, value: &Expression) -> bool {
        match &value.kind {
            ExpressionKind::Field {
                object, indexes, ..
            } => {
                indexes.is_empty()
                    && (self.structure_named(object).is_some()
                        || self.is_field_of_structure(object))
            }
            _ => false,
        }
    }

    fn starts_at_structure(&self, object: &Expression) -> bool {
        match &object.kind {
            ExpressionKind::Field { object, .. } => self.starts_at_structure(object),
            _ => self.structure_named(object).is_some(),
        }
    }

    /// La estructura que hay en `Persona`, o en `Persona.nacimiento`, dentro de `Desplazamiento`. Falla con el campo que no es
    /// una.
    fn structure_at(&self, place: &'a Expression) -> Result<Option<&'a Structure>, Error> {
        let ExpressionKind::Field {
            object,
            field,
            indexes,
        } = &place.kind
        else {
            return Ok(self
                .structure_named(place)
                .filter(|&symbol| !self.is_ambiguous(Some(symbol)))
                .and_then(|symbol| self.names.structure_of(symbol)));
        };

        // De lo que no es un campo de una estructura ya se avisa.
        if !indexes.is_empty() {
            return Ok(None);
        }

        let Some(own) = self.structure_at(object)?.and_then(|structure| {
            structure
                .fields
                .iter()
                .find(|own| own.name.text == field.text)
        }) else {
            // De un campo que no existe ya se avisa.
            return Ok(None);
        };

        if memory::is_type(&own.value_type.text) {
            return Err(Error::new(
                Code::InvalidField,
                format!(
                    "«{place}» es de tipo «{}», que no tiene campos.",
                    own.value_type.text
                ),
                field.location,
            ));
        }
        Ok(self
            .names
            .at(own.value_type.location)
            .and_then(|symbol| self.names.structure_of(symbol)))
    }

    /// Un campo de `Desplazamiento(Persona.nacimiento.dia)`.
    fn explain_offset(&self, object: &'a Expression, field: &Name) -> Option<Error> {
        let structure = match self.structure_at(object) {
            Ok(structure) => structure?,
            Err(problem) => return Some(problem),
        };
        let own: Vec<_> = structure
            .fields
            .iter()
            .map(|field| field.name.text.as_str())
            .collect();
        let name = field.text.as_str();

        if own.contains(&name) {
            return None;
        }

        let is_method = self
            .names
            .at(structure.name.location)
            .is_some_and(|symbol| {
                self.names
                    .methods_of(symbol)
                    .any(|method| method.name == name)
            });

        Some(if is_method {
            explain_method_of_structure(object, name, false)
        } else {
            let similar = find_similar(name, own);

            explain_unknown_field(
                field,
                &format!("La estructura «{}» no", structure.name.text),
                similar,
            )
        })
    }

    /// Las estructuras que puede ser lo que va antes de un punto, si es un campo que siempre es una que va dentro de otra, como
    /// `p.nacimiento`.
    fn inner_structures(&self, object: &Expression) -> Option<&[InnerStructure<'a>]> {
        match &object.without_groups().kind {
            ExpressionKind::Field { field, indexes, .. } if indexes.is_empty() => {
                self.names.inner_structures(&field.text)
            }
            _ => None,
        }
    }

    /// Por qué no se puede guardar un valor en una estructura que va dentro de otra: `p.nacimiento = q`.
    fn explain_whole(&self, target: &Expression, value: Option<&Expression>) -> Option<Error> {
        let (_, structure) = self.inner_structures(target)?.first()?;
        let field = structure.fields.first()?;

        // De un campo que no existe ya se avisa.
        if let ExpressionKind::Field { object, field, .. } = &target.kind
            && let Some(inner) = self.inner_structures(object)
            && self.explain_inner(object, field, inner).is_some()
        {
            return None;
        }

        // Lo que se quiso guardar, si es algo de donde se puede copiar.
        let source = value.filter(|value| {
            matches!(
                value.without_groups().kind,
                ExpressionKind::Variable(_) | ExpressionKind::Field { .. }
            )
        });
        let copy = source.map_or_else(
            || COPY.to_owned(),
            |source| format!("{COPY}({target}, {source}, 1)"),
        );

        Some(Error::new(
            Code::InvalidField,
            format!(
                "«{target}» es una estructura «{}» entera. Se usa campo a campo, como en \
                 «{target}.{}», y se copia con «{copy}».",
                structure.name.text, field.name.text
            ),
            target.location,
        ))
    }

    fn is_ambiguous(&self, symbol: Option<SymbolId>) -> bool {
        symbol.is_some_and(|symbol| self.names.symbol(symbol).is_ambiguous_structure())
    }

    /// Por qué falla siempre un campo.
    fn explain_field(&self, usage: &Usage<'_>) -> Option<Error> {
        let ExpressionKind::Field {
            object,
            field,
            indexes,
        } = &usage.expression.kind
        else {
            return None;
        };
        let place = usage.expression.location;
        let file = place.file;
        let name = field.text.as_str();
        let owner = object.without_groups();
        let has_field = self.fields_from(file).any(|known| known == name);
        let has_method = self.methods_from(file).any(|known| known == name);

        if LENGTH_FIELDS.contains(&name) && !has_field {
            return Some(explain_length(place, owner));
        }
        if !self.names.program.uses(file, Library::Memory) {
            return explain_missing_library(usage, "es el campo de una estructura");
        }

        if self.offsets.contains(&place) && self.starts_at_structure(object) {
            return self.explain_offset(object, field);
        }
        // Se intenta usar la estructura como si fuera un puntero.
        if let Some(structure) = self.structure_named(object) {
            if self.is_ambiguous(Some(structure)) {
                return None;
            }

            let has_own_field = self
                .names
                .structure_of(structure)?
                .fields
                .iter()
                .any(|field| field.name.text == name);

            return Some(if has_method && !has_own_field {
                explain_method_of_structure(object, name, false)
            } else {
                explain_structure_as_pointer(object, name)
            });
        }

        let kinds = self.values.of(object);

        if !kinds.is_empty() && !kinds.may_be_pointer() {
            return Some(Error::new(
                Code::InvalidField,
                format!(
                    "«{owner}» es {} y no tiene campos: sólo los tiene un puntero a una estructura.",
                    kinds.describe()
                ),
                place,
            ));
        }
        if !has_field {
            if has_method {
                return Some(Error::new(
                    Code::MethodNotCalled,
                    format!(
                        "«{name}» es un método, y sólo se puede llamar: «{owner}.{name}()». \
                         No se guarda ni se pasa a otra función."
                    ),
                    field.location,
                ));
            }
            return Some(match self.file_with_field(name) {
                Some((structure, other)) => Error::new(
                    Code::UnknownField,
                    format!(
                        "El campo «{name}» es de la estructura «{structure}» de {other}, que este \
                         archivo no incluye."
                    ),
                    field.location,
                ),
                None => explain_unknown_field(
                    field,
                    "Ninguna estructura",
                    find_similar(name, self.fields_from(file)),
                ),
            });
        }

        if let Some(inner) = self.inner_structures(object)
            && let Some(problem) = self.explain_inner(object, field, inner)
        {
            return Some(problem);
        }
        if matches!(usage.parent, Parent::Read)
            && let Some(problem) = self.explain_whole(usage.expression, None)
        {
            return Some(problem);
        }

        // Tiene posiciones un puntero a otro bloque. Un carácter es una cadena: la suya se puede leer.
        let is_write = matches!(usage.parent, Parent::Target | Parent::Read);
        let kinds = self.values.of_field(name);
        let is_indexable = kinds.has(Kinds::POINTER) || (!is_write && kinds.has(Kinds::TEXT));

        (!indexes.is_empty() && !is_indexable).then(|| {
            Error::new(
                Code::InvalidField,
                format!(
                    "«{object}.{name}» es {} y no tiene posiciones.",
                    kinds.describe()
                ),
                place,
            )
        })
    }

    /// Un campo que existe, pero no en la estructura que va dentro de otra: `p.nacimiento.edad`.
    fn explain_inner(
        &self,
        object: &Expression,
        field: &Name,
        inner: &[InnerStructure<'a>],
    ) -> Option<Error> {
        let own: Vec<_> = inner
            .iter()
            .flat_map(|(_, structure)| &structure.fields)
            .map(|field| field.name.text.as_str())
            .collect();

        if own.contains(&field.text.as_str()) {
            return None;
        }

        let similar = find_similar(&field.text, own);

        Some(explain_unknown_field(
            field,
            &describe_inner(object, inner),
            similar,
        ))
    }

    /// Por qué falla siempre la llamada a un método.
    fn explain_call(&self, usage: &Usage<'_>) -> Option<Error> {
        let ExpressionKind::MethodCall {
            object,
            method,
            arguments,
        } = &usage.expression.kind
        else {
            return None;
        };
        let place = usage.expression.location;
        let file = place.file;
        let name = method.text.as_str();
        let owner = object.without_groups();
        let has_method = self.methods_from(file).any(|known| known == name);

        if LENGTH_FIELDS.contains(&name) && !has_method {
            return Some(explain_length(place, owner));
        }
        if !self.names.program.uses(file, Library::Memory) {
            return explain_missing_library(usage, "llama a un método de una estructura");
        }
        if let Some(structure) = self.structure_named(object) {
            let is_statement = matches!(usage.parent, Parent::Program);

            return (!self.is_ambiguous(Some(structure)))
                .then(|| explain_method_of_structure(object, name, is_statement));
        }

        let kinds = self.values.of(object);

        if !kinds.is_empty() && !kinds.may_be_pointer() {
            return Some(Error::new(
                Code::InvalidMethod,
                format!(
                    "«{owner}» es {} y no tiene métodos: sólo los tiene un puntero a una estructura.",
                    kinds.describe()
                ),
                place,
            ));
        }
        if has_method {
            let inner = self.inner_structures(object);

            if let Some(inner) = inner
                && !inner.iter().any(|&(structure, _)| {
                    self.names
                        .methods_of(structure)
                        .any(|method| method.name == name)
                })
            {
                return Some(Error::new(
                    Code::UnknownMethod,
                    format!(
                        "{} tiene el método «{name}».",
                        describe_inner(object, inner)
                    ),
                    method.location,
                ));
            }

            let declarations: Vec<_> = self
                .names
                .methods_from(file, name)
                .filter(|method| {
                    inner.is_none_or(|inner| {
                        inner
                            .iter()
                            .any(|&(structure, _)| structure == method.structure)
                    })
                })
                .filter_map(|method| self.declarations.get(&method.symbol))
                .flatten()
                .copied()
                .collect();

            return explain_method_arguments(place, method, arguments, &declarations);
        }

        Some(self.explain_unknown_method(owner, method, arguments))
    }

    fn explain_unknown_method(
        &self,
        owner: &Expression,
        method: &Name,
        arguments: &[Expression],
    ) -> Error {
        let name = method.text.as_str();
        let place = method.location;
        let fail = |message| Error::new(Code::UnknownMethod, message, place);

        if self.fields_from(place.file).any(|known| known == name) {
            return fail(format!(
                "«{name}» es un campo, no un método: se usa sin paréntesis, como «{owner}.{name}»."
            ));
        }
        if let Some((structure, other)) = self.file_with_method(name) {
            return fail(format!(
                "El método «{name}» es de la estructura «{structure}» de {other}, que este archivo no \
                 incluye."
            ));
        }

        let message = format!("Ninguna estructura tiene el método «{name}».");

        if self.sees_function(name, place.file) {
            let values: Vec<_> = std::iter::once(owner)
                .chain(arguments)
                .map(ToString::to_string)
                .collect();

            return fail(format!(
                "{message} Hay una función que se llama así: «{name}({})».",
                values.join(", ")
            ));
        }

        let similar = find_similar(name, self.methods_from(place.file));

        with_similar(similar, fail(message + &suggest(similar)))
    }

    /// Si un archivo puede llamar a una función del programa con ese nombre.
    fn sees_function(&self, name: &str, file: FileId) -> bool {
        self.names.own(Names::PROGRAM, name).is_some_and(|symbol| {
            self.names.symbol(symbol).is(DeclaredKind::Function)
                && self.names.is_declared_in_view(symbol, file)
        })
    }

    /// Una estructura del programa con ese campo y el archivo donde está, lo vea o no quien pregunta.
    fn file_with_field(&self, name: &str) -> Option<(&'a str, String)> {
        self.names
            .structures
            .iter()
            .find(|(_, structure)| structure.fields.iter().any(|field| field.name.text == name))
            .map(|(_, structure)| self.locate(&structure.name))
    }

    /// Lo mismo, con ese método.
    fn file_with_method(&self, name: &str) -> Option<(&'a str, String)> {
        self.names
            .structures
            .iter()
            .find(|(symbol, _)| {
                self.names
                    .methods_of(*symbol)
                    .any(|method| method.name == name)
            })
            .map(|(_, structure)| self.locate(&structure.name))
    }

    fn locate(&self, structure: &'a Name) -> (&'a str, String) {
        (
            &structure.text,
            self.names.program.name(structure.location.file),
        )
    }
}

/// Qué es una estructura que va dentro de otra, para decir lo que no tiene.
fn describe_inner(object: &Expression, inner: &[InnerStructure<'_>]) -> String {
    match inner {
        [(_, only)] => format!("La estructura «{}» no", only.name.text),
        _ => format!("«{}» no", object.without_groups()),
    }
}

/// `A.longitud`, como en el libro.
fn explain_length(place: Location, owner: &Expression) -> Error {
    Error::new(
        Code::InvalidField,
        format!("La longitud se obtiene con una función: «{LENGTH}({owner})»."),
        place,
    )
}

/// En `a.b.c` se explica una vez, desde fuera.
fn explain_missing_library(usage: &Usage<'_>, what: &str) -> Option<Error> {
    let is_owner = matches!(usage.parent, Parent::FieldOwner | Parent::MethodOwner);

    (!is_owner).then(|| {
        missing_memory(
            usage.expression.location,
            ".",
            &format!(
                "«{}» {what}, y es de «{}». Para usarlo",
                usage.expression,
                Library::Memory.name()
            ),
            "",
        )
    })
}

fn explain_unknown_field(field: &Name, subject: &str, similar: Option<&str>) -> Error {
    with_similar(
        similar,
        Error::new(
            Code::UnknownField,
            format!(
                "{subject} tiene el campo «{}».{}",
                field.text,
                suggest(similar)
            ),
            field.location,
        ),
    )
}

/// `Nodo.campo`, con la estructura en lugar de un puntero a una.
fn explain_structure_as_pointer(structure: &Expression, field: &str) -> Error {
    let name = structure.to_string();
    let example = variable_for(&name);

    Error::new(
        Code::InvalidField,
        format!(
            "«{name}» es una estructura, y sus campos se usan a través de un puntero: \
             «{example} = {}({name})» y después «{example}.{field}».",
            memory::RESERVE
        ),
        structure.location,
    )
}

/// `Persona.Saludar()` como una llamada. `is_statement`: podría ser una declaración a la que le falta el cuerpo.
fn explain_method_of_structure(structure: &Expression, method: &str, is_statement: bool) -> Error {
    let name = structure.to_string();
    let hint = if is_statement {
        " Para declarar uno, sus instrucciones van debajo con sangría."
    } else {
        ""
    };

    Error::new(
        Code::InvalidMethod,
        format!(
            "«{name}» es una estructura, y sus métodos se llaman con un puntero a una, como \
             «{}.{method}()».{hint}",
            variable_for(&name)
        ),
        structure.location,
    )
}
