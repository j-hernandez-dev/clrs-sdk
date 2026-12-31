//! El documento y los archivos que incluye, juntos: qué se guarda en cada variable, en cada campo y en cada parámetro, y lo
//! que devuelve cada función. No sigue el orden en que ocurre. Responde también con errores en el programa, que es como está
//! mientras se escribe.

use std::collections::BTreeMap;
use std::ops::Range;

use catalog::Library;
use clrsc::{Token, TokenKind as Kind};

use super::statements::{is_assignment, read_calls};
use super::{Name, NameId, NameKind, Origin, Reading};

/// Un sitio donde se guarda algo.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Place {
    /// Una variable, un parámetro o lo que devuelve una función, por donde se declara.
    Name(Origin),
    /// El campo con ese nombre, de cualquier estructura.
    Field(String),
}

/// Un trozo del texto de un archivo, por sus símbolos.
pub type Written = (usize, Range<usize>);

/// Lo que se guarda en un sitio.
#[derive(Debug)]
pub enum Stored {
    /// El valor de una expresión.
    Written(Written),
    /// Lo que se escriba en la terminal.
    Input,
    /// No se sabe.
    Unknown,
}

/// Todo lo que se guarda en un documento y en los archivos que incluye.
#[derive(Debug, Default)]
pub struct Flows {
    pub places: BTreeMap<Place, Vec<Stored>>,
    /// Lo que se guarda en una posición, como `A[0]` o `*p`, y dónde está escrita.
    pub positions: Vec<(Written, Stored)>,
}

impl Flows {
    pub fn new(document: &Reading) -> Self {
        let mut flows = Self::default();

        for file in 0..=document.files.len() {
            Files { document }.collect(file, &mut flows);
        }
        flows
    }

    fn add(&mut self, place: Place, stored: Stored) {
        self.places.entry(place).or_default().push(stored);
    }
}

/// El documento y los archivos que incluye. El cero es el documento.
#[derive(Clone, Copy)]
pub struct Files<'a> {
    pub document: &'a Reading,
}

impl<'a> Files<'a> {
    pub fn reading(self, file: usize) -> &'a Reading {
        file.checked_sub(1)
            .map_or(self.document, |index| &self.document.files[index].reading)
    }

    pub fn all(self) -> impl Iterator<Item = (usize, &'a Reading)> {
        (0..=self.document.files.len()).map(move |file| (file, self.reading(file)))
    }

    /// Dónde se declara un nombre. Los de una lectura se cuentan desde ella.
    pub fn origin(file: usize, name: &Name) -> Origin {
        (
            if name.source == 0 { file } else { name.source },
            name.token.start,
        )
    }

    pub fn structures(self) -> impl Iterator<Item = (usize, &'a Reading, &'a Name)> {
        self.all().flat_map(|(file, reading)| {
            reading
                .structures()
                .into_iter()
                .map(move |structure| (file, reading, reading.name(structure)))
        })
    }

    /// Los campos que se llaman así, y en qué archivo está cada uno.
    pub fn fields_named(self, text: &str) -> impl Iterator<Item = (usize, &'a Name)> {
        self.structures()
            .flat_map(|(file, reading, structure)| {
                structure
                    .fields
                    .iter()
                    .map(move |&field| (file, reading.name(field)))
            })
            .filter(move |(_, field)| field.text == text)
    }

    /// La estructura que se llama así, vista desde un archivo.
    pub fn structure_called(self, file: usize, text: &str) -> Option<(usize, NameId)> {
        let in_file = |file: usize| {
            self.reading(file)
                .structure_called(text)
                .map(|structure| (file, structure))
        };

        in_file(file).or_else(|| self.all().find_map(|(other, _)| in_file(other)))
    }

    /// Un nombre del programa. Un archivo incluido se leyó solo: lo que él incluye está en otra lectura.
    pub fn find(self, file: usize, token: &Token) -> Option<(usize, NameId)> {
        let reading = self.reading(file);

        reading.find(token).map(|name| (file, name)).or_else(|| {
            let text = reading.text(token);

            if Library::of(text).is_some() {
                return None;
            }
            self.all()
                .find_map(|(other, reading)| Some((other, reading.own(super::PROGRAM, text)?)))
        })
    }

    pub fn name(self, (file, id): (usize, NameId)) -> &'a Name {
        self.reading(file).name(id)
    }

    // ---- Lo que se guarda en algún sitio

    fn collect(self, file: usize, flows: &mut Flows) {
        let reading = self.reading(file);
        for statement in &reading.statements {
            let range = &statement.tokens;
            let tokens = &reading.tokens[range.clone()];
            let part = |start: usize, end: usize| (file, range.start + start..range.start + end);

            if tokens[0].kind == Kind::Return {
                if let Some(owner) = reading.scope(reading.scope(statement.scope).region).owner {
                    flows.add(
                        Place::Name(Self::origin(file, reading.name(owner))),
                        Stored::Written(part(1, tokens.len())),
                    );
                }
            } else if let Some((_, name)) = statement.target {
                let start = tokens
                    .iter()
                    .position(|token| token.kind == Kind::Assignment)
                    .map_or(0, |index| index + 1);
                let end = if is_assignment(tokens) {
                    None
                } else {
                    tokens
                        .iter()
                        .position(|token| matches!(token.kind, Kind::To | Kind::Downto))
                }
                .unwrap_or(tokens.len());

                flows.add(
                    Place::Name(Self::origin(file, reading.name(name))),
                    Stored::Written(part(start, end.max(start))),
                );
            } else if tokens[0].kind == Kind::Read {
                for place in split_list(tokens, 1..tokens.len()) {
                    self.store(
                        file,
                        range.start + place.start..range.start + place.end,
                        Stored::Input,
                        flows,
                    );
                }
            } else if statement.declares.is_none()
                && let Some(position) = find_outside(tokens, |kind| kind == Kind::Assignment)
            {
                self.store(
                    file,
                    range.start..range.start + position,
                    Stored::Written(part(position + 1, tokens.len())),
                    flows,
                );
            }
            if statement.declares.is_none() {
                self.collect_calls(file, range, flows);
            }
        }
    }

    /// Lo que se guarda donde no se declara nada: en una variable que ya existe, en un campo o en una posición.
    fn store(self, file: usize, target: Range<usize>, stored: Stored, flows: &mut Flows) {
        let reading = self.reading(file);

        match &reading.tokens[target.clone()] {
            [name] if name.kind == Kind::Identifier => {
                if let Some(name) = self.find(file, name) {
                    flows.add(Place::Name(Self::origin(name.0, self.name(name))), stored);
                }
            }
            [.., dot, field] if dot.kind == Kind::Dot => {
                flows.add(Place::Field(reading.text(field).to_owned()), stored);
            }
            _ => flows.positions.push(((file, target), stored)),
        }
    }

    /// Lo que recibe cada parámetro.
    fn collect_calls(self, file: usize, range: &Range<usize>, flows: &mut Flows) {
        let reading = self.reading(file);
        let tokens = &reading.tokens[range.clone()];
        let calls = read_calls(tokens).all;

        for call in &calls {
            let opening = reading.index_of(&call.callee) + 1;
            let values = split_arguments(&reading.tokens[..range.end], opening);

            for function in self.functions_called(file, &call.callee) {
                let owner = self.reading(function.0);
                let parameters = self
                    .name(function)
                    .parameter_names
                    .iter()
                    .map(|&id| owner.name(id))
                    // `este` no está entre los argumentos.
                    .filter(|name| !name.is_receiver);

                // Lo que falta es NULO.
                for (index, parameter) in parameters.enumerate().take(call.arguments.len()) {
                    flows.add(
                        Place::Name(Self::origin(function.0, parameter)),
                        Stored::Written((
                            file,
                            values.get(index).cloned().unwrap_or(opening..opening),
                        )),
                    );
                }
            }
        }

        // Una función que se guarda o se pasa a otra: no se sabe con qué se la llama.
        for token in tokens {
            if token.kind != Kind::Identifier
                || calls.iter().any(|call| call.callee.start == token.start)
                || reading.is_member_name(token)
            {
                continue;
            }
            if let Some(name) = self.find(file, token) {
                let owner = self.reading(name.0);

                for &parameter in &self.name(name).parameter_names {
                    flows.add(
                        Place::Name(Self::origin(name.0, owner.name(parameter))),
                        Stored::Unknown,
                    );
                }
            }
        }
    }

    pub fn functions_called(self, file: usize, callee: &Token) -> Vec<(usize, NameId)> {
        let reading = self.reading(file);

        if reading.is_member_name(callee) {
            let text = reading.text(callee);

            return self
                .structures()
                .flat_map(|(file, reading, structure)| {
                    structure
                        .methods
                        .iter()
                        .filter(|&&method| reading.name(method).text == text)
                        .map(move |&method| (file, method))
                })
                .collect();
        }
        self.find(file, callee)
            .filter(|&name| is_function(self.name(name)))
            .into_iter()
            .collect()
    }
}

pub const fn is_function(name: &Name) -> bool {
    matches!(name.kind, NameKind::Function | NameKind::Method)
}

/// El primer símbolo de una clase que no está dentro de `()` ni de `[]`.
pub fn find_outside(tokens: &[Token], accepts: impl Fn(Kind) -> bool) -> Option<usize> {
    let mut index = 0;

    while index < tokens.len() {
        if accepts(tokens[index].kind) {
            return Some(index);
        }
        if tokens[index].kind.opens_group() {
            index = closing_of(tokens, index);
        }
        index += 1;
    }
    None
}

/// Dónde se cierra una apertura; si no se cierra, el final.
pub fn closing_of(tokens: &[Token], start: usize) -> usize {
    let mut depth = 0_i32;

    for (index, token) in tokens.iter().enumerate().skip(start) {
        depth += i32::from(token.kind.opens_group()) - i32::from(token.kind.closes_group());
        if depth == 0 {
            return index;
        }
    }
    tokens.len()
}

/// Dónde se abre lo que se cierra en un lugar; si no se abre, el comienzo.
pub fn opening_of(tokens: &[Token], end: usize) -> usize {
    let mut depth = 0_i32;

    for index in (0..=end).rev() {
        let kind = tokens[index].kind;

        depth += i32::from(kind.closes_group()) - i32::from(kind.opens_group());
        if depth == 0 {
            return index;
        }
    }
    0
}

/// Los argumentos de la llamada cuyo paréntesis está en `opening`.
pub fn split_arguments(tokens: &[Token], opening: usize) -> Vec<Range<usize>> {
    split_list(tokens, opening + 1..closing_of(tokens, opening))
}

/// Los elementos de una lista separada por comas.
pub fn split_list(tokens: &[Token], range: Range<usize>) -> Vec<Range<usize>> {
    let Range { mut start, end } = range;
    let mut parts = Vec::new();

    while start < end {
        let comma = find_outside(&tokens[start..end], |kind| kind == Kind::Comma);
        let stop = comma.map_or(end, |comma| start + comma);

        parts.push(start..stop);
        start = stop + 1;
    }
    parts
}

pub fn without_group(tokens: &[Token], range: Range<usize>) -> Range<usize> {
    let mut inner = range;

    while !inner.is_empty()
        && tokens[inner.start].kind == Kind::LParen
        && closing_of(&tokens[inner.clone()], 0) == inner.len() - 1
    {
        inner = inner.start + 1..inner.end - 1;
    }
    inner
}
