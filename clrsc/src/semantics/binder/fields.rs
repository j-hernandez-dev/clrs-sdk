//! Los campos de las estructuras: de qué tipo es cada uno, y que ninguna se lleve dentro a sí misma.

use std::collections::{HashMap, HashSet};

use catalog::Library;
use catalog::memory::{self, Type};

use super::Binder;
use crate::ast::{Field, Name, Structure};
use crate::errors::{Code, DeclaredKind, Error};
use crate::location::FileId;
use crate::semantics::rules::{missing_memory, with_similar};
use crate::semantics::symbols::{InnerStructure, Names, SymbolId};
use crate::text::{find_similar, list_names, suggest};

/// Hasta dónde se miró una estructura.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Progress {
    New,
    Open,
    Done,
}

impl<'a> Binder<'a> {
    /// El tipo de cada campo es uno de la biblioteca u otra estructura: sin la biblioteca no hay estructuras.
    pub(super) fn check_fields(&mut self, structure: &'a Structure) {
        let owner = &structure.name;
        let file = owner.location.file;

        if !self.names.program.uses(file, Library::Memory) {
            self.report(missing_memory(
                owner.location,
                &owner.text,
                &format!(
                    "Las estructuras son de «{}». Para declarar «{}»",
                    Library::Memory.name(),
                    owner.text
                ),
                "",
            ));
            return;
        }

        let mut names = HashSet::new();

        for field in &structure.fields {
            let written = &field.value_type;

            if !names.insert(&field.name.text) {
                self.report(Error::new(
                    Code::DuplicateField,
                    format!(
                        "El campo «{}» está repetido en la estructura «{}».",
                        field.name.text, owner.text
                    ),
                    field.name.location,
                ));
            }

            let known = if memory::is_type(&written.text) {
                self.names.own(Names::ENVIRONMENT, &written.text)
            } else {
                self.names.structure(&written.text, file)
            };

            if let Some(known) = known {
                self.names.bind_read(written.location, known, self.scope);
            } else {
                let problem = self.explain_field_type(written, &owner.text, file);

                self.report(problem);
            }
        }
    }

    /// `owner`: la estructura del campo.
    fn explain_field_type(&self, written: &Name, owner: &str, file: FileId) -> Error {
        let name = written.text.as_str();
        let hidden = self
            .names
            .own(Names::PROGRAM, name)
            .map(|symbol| self.names.symbol(symbol))
            .filter(|symbol| symbol.is(DeclaredKind::Structure));

        if let Some(hidden) = hidden {
            let other = hidden
                .declarations
                .first()
                .map_or(file, |declaration| declaration.location.file);

            return Error::new(
                Code::FieldType,
                format!(
                    "La estructura «{name}» es de {}, que este archivo no incluye.",
                    self.names.program.name(other)
                ),
                written.location,
            );
        }

        let types = Type::ALL.map(Type::name);
        let mut others = self
            .names
            .structures_from(file)
            .map(|(_, structure)| structure.name.text.as_str())
            .filter(|other| *other != owner)
            .peekable();
        let has_others = others.peek().is_some();
        let similar = types
            .into_iter()
            .find(|known| known.eq_ignore_ascii_case(name))
            .or_else(|| find_similar(name, others));
        let hint = if similar.is_some() {
            suggest(similar)
        } else {
            let more = if has_others {
                " También sirve el nombre de otra estructura."
            } else {
                ""
            };

            format!(" Los que hay son {}.{more}", list_names(types))
        };

        with_similar(
            similar,
            Error::new(
                Code::FieldType,
                format!("«{name}» no es un tipo.{hint}"),
                written.location,
            ),
        )
    }

    /// Comprueba que ninguna estructura se lleve dentro a sí misma, que no terminaría nunca, y las ordena: cada una después
    /// de las que lleva dentro.
    pub(super) fn order_structures(&mut self) {
        let structures = self.names.structures.clone();
        let positions: HashMap<SymbolId, usize> = structures
            .iter()
            .enumerate()
            .map(|(position, (symbol, _))| (*symbol, position))
            .collect();
        let inner_of = |names: &Names<'_>, field: &Field| {
            names
                .at(field.value_type.location)
                .and_then(|kind| positions.get(&kind).copied())
        };
        let mut progress = vec![Progress::New; structures.len()];

        // Los nombres de los campos que son una estructura, y los de los que son de otro tipo.
        let mut inner_fields: HashMap<&str, Vec<InnerStructure<'_>>> = HashMap::new();
        let mut plain_fields = HashSet::new();

        for field in structures
            .iter()
            .flat_map(|(_, structure)| &structure.fields)
        {
            let name = field.name.text.as_str();

            if let Some(position) = inner_of(&self.names, field) {
                let known = inner_fields.entry(name).or_default();
                let inner = structures[position];

                if known.iter().all(|(symbol, _)| *symbol != inner.0) {
                    known.push(inner);
                }
            } else {
                plain_fields.insert(name);
            }
        }
        self.names.inner_fields = inner_fields
            .into_iter()
            .map(|(name, inner)| (name, (!plain_fields.contains(name)).then_some(inner)))
            .collect();

        for first in 0..structures.len() {
            if progress[first] != Progress::New {
                continue;
            }

            // Desde la primera hasta la que se mira, y por qué campo va cada una. Sin recursión: pueden ser muchas.
            let mut path = vec![(first, 0)];

            progress[first] = Progress::Open;
            while let Some((current, next)) = path.last_mut() {
                let current = *current;
                let (symbol, structure) = structures[current];
                let Some(field) = structure.fields.get(*next) else {
                    progress[current] = Progress::Done;
                    self.names.nested_order.push((symbol, structure));
                    path.pop();
                    continue;
                };

                *next += 1;

                let Some(inner) = inner_of(&self.names, field) else {
                    continue;
                };

                match progress[inner] {
                    Progress::New => {
                        progress[inner] = Progress::Open;
                        path.push((inner, 0));
                    }
                    Progress::Open => {
                        let between = path
                            .iter()
                            .skip_while(|(outer, _)| *outer != inner)
                            .skip(1)
                            .map(|&(outer, _)| structures[outer].1.name.text.as_str())
                            .filter(|name| *name != structure.name.text);

                        self.errors.push(explain_endless(
                            structure,
                            &field.name,
                            &field.value_type,
                            &list_names(between),
                        ));
                    }
                    Progress::Done => {}
                }
            }
        }
    }
}

/// `between` son las que hay entre las dos, si no se contienen directamente.
fn explain_endless(structure: &Structure, field: &Name, written: &Name, between: &str) -> Error {
    let owner = &structure.name.text;
    let inner = &written.text;
    let problem = if owner == inner {
        format!("La estructura «{owner}» no puede llevarse dentro a sí misma: no terminaría nunca.")
    } else {
        let through = if between.is_empty() {
            String::new()
        } else {
            format!(", a través de {between}")
        };

        format!(
            "«{owner}» no puede llevar dentro «{inner}», porque «{inner}» ya lleva dentro «{owner}»{through}: \
             no terminaría nunca."
        )
    };

    Error::new(
        Code::FieldType,
        format!(
            "{problem} Para enlazarla se guarda un puntero a ella: «{}: {}».",
            field.text,
            Type::Pointer.name()
        ),
        written.location,
    )
}
