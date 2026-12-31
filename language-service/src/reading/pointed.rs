//! A qué estructuras puede apuntar lo que se escribe, según lo que se guarda en cada sitio. Los avisos de memoria siguen además el
//! orden en que ocurre; aquí no hace falta.

use std::collections::HashSet;
use std::ops::Range;

use catalog::Library;
use catalog::memory::{self, Type};
use clrsc::{Token, TokenKind as Kind};

use super::files::{
    Files, Flows, Place, Stored, Written, closing_of, find_outside, is_function, opening_of,
    split_arguments, without_group,
};
use super::{NameKind, Origin, Reading};

pub const RESERVES: [&str; 5] = [
    memory::RESERVE,
    memory::RESERVE_ZEROED,
    memory::RESERVE_ALIGNED,
    memory::RESERVE_OWNED,
    memory::RESERVE_SHARED,
];
/// Las que devuelven el mismo puntero que reciben, u otro a lo mismo.
pub const SAME_POINTER: [&str; 8] = [
    memory::TRANSFER,
    memory::CLONE,
    memory::LEND,
    memory::LEND_MUTABLE,
    memory::SHARE,
    memory::WEAKEN,
    memory::RESIZE,
    memory::ADDRESS,
];

/// De dónde sale un valor.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Source {
    Unknown,
    /// Es un puntero a esa estructura.
    Structure(Origin),
    /// Es lo que haya en ese sitio.
    Place(Place),
}

/// Las estructuras que puede haber delante de un punto.
#[derive(Debug)]
pub struct Pointed {
    /// Dónde se declara cada una.
    pub structures: HashSet<Origin>,
    /// Si no puede ser ninguna otra.
    pub is_complete: bool,
}

/// Las de lo que va delante de un punto del documento, siguiendo de dónde sale cada cosa.
pub fn structures_before(document: &Reading, flows: &Flows, dot: &Token) -> Pointed {
    let files = Files { document };
    let statement = document.statement_with(dot).tokens.clone();
    let written = (
        0,
        files.expression_before(0, &statement, document.index_of(dot)),
    );
    let mut found = Pointed {
        structures: HashSet::new(),
        is_complete: true,
    };
    let mut seen = HashSet::new();
    let mut pending = files.read(&written);

    while let Some(source) = pending.pop() {
        match source {
            Source::Unknown => found.is_complete = false,
            Source::Structure(structure) => {
                found.structures.insert(structure);
            }
            Source::Place(place) => match flows.places.get(&place) {
                _ if seen.contains(&place) => {}
                None => {
                    found.is_complete = false;
                    seen.insert(place);
                }
                Some(stored) => {
                    for stored in stored {
                        match stored {
                            Stored::Written(written) => pending.extend(files.read(written)),
                            // Lo que se escribe nunca es un puntero.
                            Stored::Input => {}
                            Stored::Unknown => pending.push(Source::Unknown),
                        }
                    }
                    seen.insert(place);
                }
            },
        }
    }
    found
}

impl Files<'_> {
    /// De dónde sale el valor de una expresión. Nada, si no es un puntero.
    fn read(self, (file, range): &Written) -> Vec<Source> {
        let file = *file;
        let all = &self.reading(file).tokens;
        let range = without_group(all, range.clone());
        let tokens = &all[range.clone()];
        let part =
            |start: usize, end: usize| self.read(&(file, range.start + start..range.start + end));
        let both = |place: usize| {
            let mut sources = part(0, place);

            sources.extend(part(place + 1, tokens.len()));
            sources
        };
        let Some(first) = tokens.first() else {
            return Vec::new();
        };

        if let Some(choice) = find_outside(tokens, |kind| matches!(kind, Kind::Or | Kind::And)) {
            return both(choice);
        }
        match first.kind {
            Kind::Not => return Vec::new(),
            // `*p`, si apunta a estructuras, es una de ellas.
            Kind::Multiply => return part(1, tokens.len()),
            _ => {}
        }
        // Lo que da un número o un valor lógico, y nunca un puntero.
        if find_outside(tokens, |kind| {
            kind.is_comparison()
                || matches!(
                    kind,
                    Kind::Multiply | Kind::Divide | Kind::Mod | Kind::Power
                )
        })
        .is_some()
        {
            return Vec::new();
        }
        if let Some(sum) = find_outside(tokens, |kind| matches!(kind, Kind::Plus | Kind::Minus)) {
            return if sum == 0 { Vec::new() } else { both(sum) };
        }

        match first.kind {
            // Lo que guarda un arreglo no se sigue.
            Kind::LBracket => vec![Source::Unknown],
            Kind::Identifier | Kind::LParen => self.read_chain(file, &range),
            _ => Vec::new(),
        }
    }

    /// `nombre`, `F(x)` o `(…)` con lo que se selecciona después: manda lo último.
    fn read_chain(self, file: usize, range: &Range<usize>) -> Vec<Source> {
        let tokens = &self.reading(file).tokens[range.clone()];
        let kind_at = |index: usize| tokens.get(index).map(|token| token.kind);
        let (mut sources, mut index) = if tokens[0].kind == Kind::LParen {
            let closing = closing_of(tokens, 0);

            (
                self.read(&(file, range.start + 1..range.start + closing.max(1))),
                closing,
            )
        } else if kind_at(1) == Some(Kind::LParen) {
            (self.read_call(file, range), closing_of(tokens, 1))
        } else {
            (self.read_name(file, &tokens[0]), 0)
        };

        index += 1;
        while index < tokens.len() {
            match tokens[index].kind {
                Kind::LBracket => index = closing_of(tokens, index),
                Kind::Dot => {
                    let Some(member) = tokens
                        .get(index + 1)
                        .filter(|member| member.kind == Kind::Identifier)
                    else {
                        // Todavía se está escribiendo.
                        return Vec::new();
                    };

                    if kind_at(index + 2) == Some(Kind::LParen) {
                        sources = self
                            .functions_called(file, member)
                            .into_iter()
                            .map(|method| {
                                Source::Place(Place::Name(Self::origin(
                                    method.0,
                                    self.name(method),
                                )))
                            })
                            .collect();
                        index = closing_of(tokens, index + 2);
                    } else {
                        sources = self.read_field(self.reading(file).text(member));
                        index += 1;
                    }
                }
                _ => return vec![Source::Unknown],
            }
            index += 1;
        }
        sources
    }

    fn read_name(self, file: usize, token: &Token) -> Vec<Source> {
        let Some(found) = self.find(file, token) else {
            return if memory::is_type(self.reading(file).text(token)) {
                Vec::new()
            } else {
                vec![Source::Unknown]
            };
        };
        let name = self.name(found);
        let origin = Self::origin(found.0, name);

        if name.is_receiver {
            return vec![name.structure.map_or(Source::Unknown, |structure| {
                let structure = self.reading(found.0).name(structure);

                Source::Structure(Self::origin(found.0, structure))
            })];
        }
        match name.kind {
            // `Nodo.clave`, en `Desplazamiento`.
            NameKind::Structure => vec![Source::Structure(origin)],
            _ if is_function(name) => Vec::new(),
            _ => vec![Source::Place(Place::Name(origin))],
        }
    }

    /// Un campo lleva a la estructura que es, o a donde apunte si es un puntero. Los demás no llevan a ninguna.
    fn read_field(self, text: &str) -> Vec<Source> {
        let mut is_known = false;
        let mut is_pointer = false;
        let mut sources = Vec::new();

        for (file, field) in self.fields_named(text) {
            is_known = true;
            if field.value_type == Type::Pointer.name() {
                is_pointer = true;
            } else if let Some(found) = self.structure_called(file, &field.value_type) {
                sources.push(Source::Structure(Self::origin(found.0, self.name(found))));
            }
        }
        if is_pointer || !is_known {
            sources.push(Source::Place(Place::Field(text.to_owned())));
        }
        sources
    }

    fn read_call(self, file: usize, range: &Range<usize>) -> Vec<Source> {
        let reading = self.reading(file);
        let callee = reading.tokens[range.start];

        if let Some(found) = self.find(file, &callee) {
            let name = self.name(found);

            return vec![if is_function(name) {
                Source::Place(Place::Name(Self::origin(found.0, name)))
            } else {
                Source::Unknown
            }];
        }

        let text = reading.text(&callee);
        let first = split_arguments(&reading.tokens[..range.end], range.start + 1)
            .into_iter()
            .next()
            .unwrap_or(range.start..range.start);

        if RESERVES.contains(&text) {
            let structure = (first.len() == 1)
                .then(|| self.find(file, &reading.tokens[first.start]))
                .flatten()
                .filter(|&found| self.name(found).kind == NameKind::Structure);

            // Lo que hay en un bloque de punteros no se sigue.
            return if let Some(found) = structure {
                vec![Source::Structure(Self::origin(found.0, self.name(found)))]
            } else if !first.is_empty()
                && reading.text(&reading.tokens[first.start]) == Type::Pointer.name()
            {
                vec![Source::Unknown]
            } else {
                Vec::new()
            };
        }
        if SAME_POINTER.contains(&text) {
            return self.read(&(file, first));
        }
        if Library::of(text).is_none() {
            vec![Source::Unknown]
        } else {
            Vec::new()
        }
    }

    /// Lo que se selecciona con un punto: desde ahí hacia atrás.
    fn expression_before(self, file: usize, statement: &Range<usize>, dot: usize) -> Range<usize> {
        let tokens = &self.reading(file).tokens[statement.clone()];
        let end = dot - statement.start;
        let mut begin = end;

        loop {
            let mut name = begin.checked_sub(1);

            while let Some(index) = name
                && tokens[index].kind.closes_group()
            {
                name = opening_of(tokens, index).checked_sub(1);
            }

            // Un paréntesis sin nombre delante es un grupo, y ahí empieza.
            let Some(index) = name.filter(|&index| tokens[index].kind == Kind::Identifier) else {
                return statement.start + name.map_or(0, |index| index + 1)..dot;
            };

            if index == 0 || tokens[index - 1].kind != Kind::Dot {
                return statement.start + index..dot;
            }
            begin = index - 1;
        }
    }
}
