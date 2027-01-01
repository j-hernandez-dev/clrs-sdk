//! Qué puede devolver cada función: un número, una cadena, un puntero o NULO…
//!
//! Se deduce de lo que se guarda en cada sitio, sin seguir el orden en que ocurre y sólo con lo que se ve en el programa: un
//! parámetro es lo que le dan sus llamadas y, si nadie llama a la función, lo que pide cómo se usa.

use std::collections::{HashMap, HashSet};
use std::ops::Range;

use catalog::memory::{self, Type};
use catalog::{Library, Returns, find_function, help_for, standard};
use clrsc::{Token, TokenKind as Kind};

use super::files::{
    Files, Flows, Place, Stored, Written, closing_of, find_outside, is_function, opening_of,
    split_arguments, without_group,
};
use super::graph::{Graph, NodeId, Rule};
use super::kinds::Kinds;
use super::pointed::{RESERVES, SAME_POINTER};
use super::{NameId, NameKind, Origin, Reading, ScopeId, Statement};

/// Las que devuelven el arreglo que reciben, u otro igual.
const SAME_ARRAY: [&str; 7] = [
    standard::APPEND,
    standard::INSERT,
    standard::FILL,
    "Eliminar",
    "Ordenar",
    "Invertir",
    "Copiar",
];

/// Cuál de sus argumentos guarda una función en un arreglo.
fn stored_argument(name: &str) -> Option<usize> {
    match name {
        standard::APPEND | standard::FILL => Some(1),
        standard::INSERT => Some(2),
        _ => None,
    }
}

/// Las que dan un arreglo de números.
const BYTES: [&str; 2] = ["CodificarUTF8", "LeerBytes"];

/// Lo que devuelve cada función que devuelve algo, por donde se declara.
#[derive(Debug, Default)]
pub struct Results(HashMap<Origin, Kinds>);

impl Results {
    pub fn new(document: &Reading, flows: &Flows) -> Self {
        let mut reader = Reader::new(Files { document }, flows);
        let functions = reader.build();
        let parameters: Vec<_> = flows
            .places
            .keys()
            .filter(|place| reader.is_parameter(place))
            .map(|place| reader.places[place])
            .collect();
        let mut graph = reader.graph;

        graph.solve(&parameters);
        Self(
            functions
                .into_iter()
                .map(|(function, node)| (function, graph.kinds_of(node)))
                .collect(),
        )
    }

    /// Lo que devuelve una función. Nada, si no devuelve ningún valor.
    pub fn of(&self, function: Origin) -> Option<Kinds> {
        self.0.get(&function).copied()
    }
}

/// Lee las expresiones del programa y anota cómo depende cada valor de los demás.
struct Reader<'a> {
    files: Files<'a>,
    flows: &'a Flows,
    /// Si algún archivo incluye la biblioteca de memoria.
    has_pointers: bool,
    graph: Graph,
    /// Las variables, los parámetros, los campos y lo que devuelve cada función.
    places: HashMap<Place, NodeId>,
    /// Dónde se declara cada parámetro.
    parameters: HashSet<Origin>,
}

impl<'a> Reader<'a> {
    fn new(files: Files<'a>, flows: &'a Flows) -> Self {
        let parameters = files
            .all()
            .flat_map(|(file, reading)| reading.names.iter().map(move |name| (file, name)))
            .filter(|(_, name)| name.kind == NameKind::Parameter)
            .map(|(file, name)| Files::origin(file, name))
            .collect();

        Self {
            files,
            flows,
            has_pointers: files.all().any(|(_, reading)| includes_memory(reading)),
            graph: Graph::default(),
            places: HashMap::new(),
            parameters,
        }
    }

    fn place(&mut self, place: Place) -> NodeId {
        if let Some(&node) = self.places.get(&place) {
            return node;
        }

        let node = self.graph.add_source();

        self.places.insert(place, node);
        node
    }

    // ---- Lo que se guarda en cada sitio

    /// Las funciones que devuelven algo, y qué.
    fn build(&mut self) -> Vec<(Origin, NodeId)> {
        for (place, stored) in &self.flows.places {
            let to = self.place(place.clone());
            let is_parameter = self.is_parameter(place);

            for stored in stored {
                let from = self.stored(stored);

                self.graph.add_rule(if is_parameter {
                    Rule::Gives { from, to }
                } else {
                    Rule::Same { from, to }
                });
            }
        }
        for (target, stored) in &self.flows.positions {
            let from = self.stored(stored);

            self.write(target, from);
        }

        let mut functions = Vec::new();

        for (file, reading) in self.files.all() {
            self.read_library_calls(file, reading);
            self.read_headers(file, reading);
            self.find_functions(file, reading, &mut functions);
        }
        functions
    }

    /// Las que devuelven algo. Si se puede llegar al final sin un `retornar`, también dan NULO.
    fn find_functions(
        &mut self,
        file: usize,
        reading: &Reading,
        functions: &mut Vec<(Origin, NodeId)>,
    ) {
        let blocks = Blocks::of(reading);

        for statement in &reading.statements {
            let Some((function, body)) = statement.declares.zip(statement.body) else {
                continue;
            };
            let name = reading.name(function);
            let origin = Files::origin(file, name);

            if is_function(name)
                && let Some(&node) = self.places.get(&Place::Name(origin))
            {
                if !blocks.always_return(body) {
                    self.graph.gain(node, Kinds::NULL);
                }
                functions.push((origin, node));
            }
        }
    }

    /// Las condiciones y los límites de los ciclos: dicen cómo se usa lo que hay en ellos.
    fn read_headers(&mut self, file: usize, reading: &Reading) {
        for statement in &reading.statements {
            let range = &statement.tokens;
            let tokens = &reading.tokens[range.clone()];

            match tokens[0].kind {
                Kind::If | Kind::While => {
                    self.read(&(file, range.start + 1..range.end));
                }
                Kind::Else if tokens.len() > 2 => {
                    self.read(&(file, range.start + 2..range.end));
                }
                Kind::For => {
                    let is_mark = |kind| {
                        matches!(kind, Kind::Assignment | Kind::To | Kind::Downto | Kind::By)
                    };

                    for part in split(tokens, |index| is_mark(tokens[index].kind))
                        .into_iter()
                        .skip(1)
                    {
                        self.hint(
                            &(file, range.start + part.start..range.start + part.end),
                            Kinds::NUMBER,
                        );
                    }
                }
                _ => {}
            }
        }
    }

    fn is_parameter(&self, place: &Place) -> bool {
        matches!(place, Place::Name(origin) if self.parameters.contains(origin))
    }

    fn stored(&mut self, stored: &Stored) -> NodeId {
        match stored {
            Stored::Written(written) => self.read(written),
            Stored::Input => self.graph.add(Kinds::NUMBER | Kinds::TEXT | Kinds::BOOLEAN),
            Stored::Unknown => self.graph.add(Kinds::UNKNOWN),
        }
    }

    /// `A[i] = valor` o `*p = valor`.
    fn write(&mut self, (file, target): &Written, from: NodeId) {
        let tokens = &self.files.reading(*file).tokens[target.clone()];
        let owner = if tokens
            .first()
            .is_some_and(|token| token.kind == Kind::Multiply)
        {
            target.start + 1..target.end
        } else if let Some(index) = last_index(tokens) {
            target.start..target.start + index
        } else {
            return;
        };
        let owner = (*file, owner);

        // Sin la biblioteca de memoria, sólo se escribe en las posiciones de un arreglo.
        self.hint(
            &owner,
            if self.has_pointers {
                Kinds::ARRAY | Kinds::POINTER
            } else {
                Kinds::ARRAY
            },
        );

        let to = self.read(&owner);

        self.graph.add_rule(Rule::Writes { from, to });
    }

    /// Las llamadas a funciones de biblioteca: qué piden de lo que reciben, y qué guardan en un arreglo.
    fn read_library_calls(&mut self, file: usize, reading: &Reading) {
        for call in reading.calls() {
            let name = reading.text(&call.callee);
            let Some(function) = find_function(name) else {
                continue;
            };

            if reading.is_member_name(&call.callee) || self.files.find(file, &call.callee).is_some()
            {
                continue;
            }

            let statement = reading.statement_with(&call.callee).tokens.clone();
            let arguments: Vec<_> = split_arguments(
                &reading.tokens[..statement.end],
                reading.index_of(&call.callee) + 1,
            )
            .into_iter()
            .map(|argument| (file, argument))
            .collect();

            for (parameter, argument) in function.parameters.iter().zip(&arguments) {
                if let Some(kinds) = asked_by(parameter.name) {
                    self.hint(argument, kinds);
                }
            }

            if standard::WALKERS.contains(&name) {
                self.give_elements(name, &arguments);
            } else if name == standard::TRY {
                self.give_arguments(&arguments);
            }

            let Some(place) = stored_argument(name) else {
                continue;
            };

            if let (Some(array), Some(value)) = (arguments.first(), arguments.get(place)) {
                let to = self.read(array);
                let from = self.read(value);

                self.graph.add_rule(Rule::Writes { from, to });
            }
        }
    }

    /// Lo que recibe la función de una que recorre un arreglo: cada elemento y, en `Reducir`, antes lo acumulado.
    fn give_elements(&mut self, walker: &str, arguments: &[Written]) {
        let Some(function) = self.received_function(walker, arguments) else {
            return;
        };
        let array = self.read(&arguments[0]);
        let element = self.read_position(array);
        let given = if walker == standard::REDUCE {
            vec![self.accumulated(arguments), element]
        } else {
            vec![element]
        };

        self.give(function, given);
    }

    /// Lo que recibe la función de `Intentar`, si su arreglo está escrito ahí mismo.
    fn give_arguments(&mut self, arguments: &[Written]) {
        let Some(function) = self.received_function(standard::TRY, arguments) else {
            return;
        };
        let Some((file, list)) = arguments.get(1) else {
            return;
        };
        let tokens = &self.files.reading(*file).tokens;
        let list = without_group(tokens, list.clone());

        if tokens[list.clone()]
            .first()
            .is_none_or(|first| first.kind != Kind::LBracket)
            || closing_of(tokens, list.start) + 1 != list.end
        {
            return;
        }

        let given = split_arguments(tokens, list.start)
            .into_iter()
            .map(|item| self.read(&(*file, item)))
            .collect();

        self.give(function, given);
    }

    /// Los parámetros de una función reciben unos valores.
    fn give(&mut self, function: (usize, NameId), given: Vec<NodeId>) {
        let owner = self.files.reading(function.0);

        for (&parameter, from) in self.files.name(function).parameter_names.iter().zip(given) {
            let to = self.place(Place::Name(Files::origin(
                function.0,
                owner.name(parameter),
            )));

            self.graph.add_rule(Rule::Gives { from, to });
        }
    }

    /// La función del programa a la que llama una de biblioteca, como `Mapear`, si se dice cuál es.
    fn received_function(&self, caller: &str, arguments: &[Written]) -> Option<(usize, NameId)> {
        let (file, range) = arguments.get(standard::received_argument(caller)?)?;
        let [token] = &self.files.reading(*file).tokens[range.clone()] else {
            return None;
        };

        self.files
            .find(*file, token)
            .filter(|&found| is_function(self.files.name(found)))
    }

    /// Lo que devuelve esa función, o la de una biblioteca.
    fn received_result(&mut self, caller: &str, arguments: &[Written]) -> NodeId {
        if let Some(function) = self.received_function(caller, arguments) {
            return self.result(Files::origin(function.0, self.files.name(function)));
        }

        let received =
            standard::received_argument(caller).and_then(|position| arguments.get(position));
        let known = received.and_then(|(file, range)| {
            let reading = self.files.reading(*file);

            match &reading.tokens[range.clone()] {
                [token] if self.files.find(*file, token).is_none() => {
                    help_for(reading.text(token)).map(|help| help.returns)
                }
                _ => None,
            }
        });

        self.graph.add(match known {
            Some(Some(kinds)) => Kinds::of_all(kinds),
            Some(None) => Kinds::NULL,
            None => Kinds::UNKNOWN,
        })
    }

    /// Lo que acumula `Reducir`: el valor inicial y lo que devuelve la función.
    fn accumulated(&mut self, arguments: &[Written]) -> NodeId {
        let to = self.graph.add(Kinds::default());
        let result = self.received_result(standard::REDUCE, arguments);
        let initial = arguments.get(2).map(|initial| self.read(initial));

        for from in std::iter::once(result).chain(initial) {
            self.graph.add_rule(Rule::Same { from, to });
        }
        to
    }

    // ---- Expresiones

    /// El valor de una expresión.
    fn read(&mut self, (file, range): &Written) -> NodeId {
        let file = *file;
        let all = &self.files.reading(file).tokens;
        let range = without_group(all, range.clone());
        let tokens = &all[range.clone()];
        let part = |part: Range<usize>| (file, range.start + part.start..range.start + part.end);
        let Some(first) = tokens.first() else {
            // Todavía se está escribiendo.
            return self.graph.add(Kinds::UNKNOWN);
        };

        for logical in [Kind::Or, Kind::And] {
            let sides = split(tokens, |index| tokens[index].kind == logical);

            if sides.len() > 1 {
                let to = self.graph.add(Kinds::default());

                // `y` y `o` devuelven uno de sus lados.
                for side in sides {
                    let from = self.read(&part(side));

                    self.graph.add_rule(Rule::Same { from, to });
                }
                return to;
            }
        }
        if first.kind == Kind::Not {
            self.read(&part(1..tokens.len()));
            return self.graph.add(Kinds::BOOLEAN);
        }
        if let Some(place) = find_outside(tokens, Kind::is_comparison) {
            self.read_comparison(&part(0..place), &part(place + 1..tokens.len()));
            return self.graph.add(Kinds::BOOLEAN);
        }

        let sums = split_operands(tokens, |kind| matches!(kind, Kind::Plus | Kind::Minus));

        if sums.len() > 1 {
            return self.read_sum(tokens, sums, part);
        }
        for products in [
            split_operands(tokens, |kind| {
                matches!(kind, Kind::Multiply | Kind::Divide | Kind::Mod)
            }),
            // Un signo se aplica después de la potencia, y también da un número.
            split(tokens, |index| {
                tokens[index].kind == Kind::Power
                    || (index == 0 && matches!(tokens[0].kind, Kind::Plus | Kind::Minus))
            }),
        ] {
            if products.len() > 1 {
                for operand in products.into_iter().filter(|operand| !operand.is_empty()) {
                    self.hint(&part(operand.clone()), Kinds::NUMBER);
                    self.read(&part(operand));
                }
                return self.graph.add(Kinds::NUMBER);
            }
        }

        match first.kind {
            Kind::Multiply => {
                let from = self.read(&part(1..tokens.len()));

                self.read_position(from)
            }
            Kind::LBracket => {
                let (array, to) = self.graph.add_block(Kinds::ARRAY);

                for item in split_arguments(tokens, 0) {
                    let from = self.read(&part(item));

                    self.graph.add_rule(Rule::Same { from, to });
                }
                array
            }
            Kind::Identifier | Kind::LParen => self.read_chain(file, &range),
            kind => self.graph.add(literal(kind).unwrap_or(Kinds::UNKNOWN)),
        }
    }

    /// `a + b - c`, de izquierda a derecha.
    fn read_sum(
        &mut self,
        tokens: &[Token],
        operands: Vec<Range<usize>>,
        part: impl Fn(Range<usize>) -> Written,
    ) -> NodeId {
        let adds_number = operands
            .iter()
            .any(|operand| self.literal(&part(operand.clone())) == Some(Kinds::NUMBER));
        let mut total = None;

        for operand in operands {
            let is_minus = operand.start > 0 && tokens[operand.start - 1].kind == Kind::Minus;
            let written = part(operand);

            // `i + 1` puede unir textos, pero casi siempre es una cuenta.
            if is_minus || adds_number {
                self.hint(&written, Kinds::NUMBER);
            }

            let right = self.read(&written);

            total = Some(match total {
                None => right,
                Some(left) => {
                    let to = self.graph.add(Kinds::default());

                    self.graph.add_rule(if is_minus {
                        Rule::Minus([left, right], to)
                    } else {
                        Rule::Plus([left, right], to)
                    });
                    to
                }
            });
        }
        total.unwrap_or_default()
    }

    fn read_position(&mut self, from: NodeId) -> NodeId {
        let to = self.graph.add(Kinds::default());

        self.graph.add_rule(Rule::Reads { from, to });
        to
    }

    /// `nombre`, `F(x)` o `(…)` con lo que se selecciona después.
    fn read_chain(&mut self, file: usize, range: &Range<usize>) -> NodeId {
        let reading = self.files.reading(file);
        let tokens = &reading.tokens[range.clone()];
        let kind_at = |index: usize| tokens.get(index).map(|token| token.kind);
        let (mut node, mut index) = if tokens[0].kind == Kind::LParen {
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
                Kind::LBracket => {
                    let closing = closing_of(tokens, index);
                    let first = range.start + index + 1;
                    let inside = (file, first..(range.start + closing).max(first));

                    self.hint(&inside, Kinds::NUMBER);
                    self.read(&inside);
                    node = self.read_position(node);
                    index = closing;
                }
                Kind::Dot => {
                    let Some(member) = tokens
                        .get(index + 1)
                        .filter(|member| member.kind == Kind::Identifier)
                    else {
                        // Todavía se está escribiendo.
                        return self.graph.add(Kinds::UNKNOWN);
                    };

                    if kind_at(index + 2) == Some(Kind::LParen) {
                        node = self.read_method(file, member);
                        index = closing_of(tokens, index + 2);
                    } else {
                        node = self.read_field(reading.text(member));
                        index += 1;
                    }
                }
                _ => return self.graph.add(Kinds::UNKNOWN),
            }
            index += 1;
        }
        node
    }

    fn read_name(&mut self, file: usize, token: &Token) -> NodeId {
        let text = self.files.reading(file).text(token);
        let Some(found) = self.files.find(file, token) else {
            // Un tipo no es un valor.
            return self.graph.add(if find_function(text).is_some() {
                Kinds::FUNCTION
            } else {
                Kinds::UNKNOWN
            });
        };
        let name = self.files.name(found);

        if name.is_receiver {
            return self.graph.add(Kinds::POINTER);
        }
        match name.kind {
            NameKind::Structure => self.graph.add(Kinds::UNKNOWN),
            _ if is_function(name) => self.graph.add(Kinds::FUNCTION),
            _ => {
                let node = self.place(Place::Name(Files::origin(found.0, name)));

                // `A[]`
                if name
                    .label
                    .as_ref()
                    .is_some_and(|label| label.ends_with(']'))
                {
                    self.graph.add_hint(node, Kinds::ARRAY);
                }
                node
            }
        }
    }

    /// Un campo tiene lo que dice su tipo, sea de la estructura que sea.
    fn read_field(&mut self, text: &str) -> NodeId {
        let files = self.files;
        let kinds = files
            .fields_named(text)
            .fold(Kinds::default(), |kinds, (file, field)| {
                let written = &field.value_type;

                kinds
                    | match Type::from_name(written) {
                        Some(kind) => Kinds::of_type(kind),
                        // De otra estructura se obtiene un puntero a ella.
                        None if files.structure_called(file, written).is_some() => Kinds::POINTER,
                        None => Kinds::UNKNOWN,
                    }
            });

        if kinds.is_empty() {
            return self.graph.add(Kinds::UNKNOWN);
        }

        let to = self.graph.add(kinds);

        if kinds.has(Kinds::POINTER) {
            let from = self.place(Place::Field(text.to_owned()));

            self.graph.add_rule(Rule::Shares { from, to });
        }
        to
    }

    /// Un método puede ser de varias estructuras: cuál es se sabe al ejecutar.
    fn read_method(&mut self, file: usize, name: &Token) -> NodeId {
        let methods = self.files.functions_called(file, name);

        if methods.is_empty() {
            return self.graph.add(Kinds::UNKNOWN);
        }

        let to = self.graph.add(Kinds::default());

        for method in methods {
            let from = self.result(Files::origin(method.0, self.files.name(method)));

            self.graph.add_rule(Rule::Same { from, to });
        }
        to
    }

    /// Lo que devuelve una función del programa. Una que no devuelve nada da NULO.
    fn result(&mut self, function: Origin) -> NodeId {
        let place = Place::Name(function);

        if self.flows.places.contains_key(&place) {
            self.place(place)
        } else {
            self.graph.add(Kinds::NULL)
        }
    }

    fn read_call(&mut self, file: usize, range: &Range<usize>) -> NodeId {
        let reading = self.files.reading(file);
        let callee = reading.tokens[range.start];

        if let Some(found) = self.files.find(file, &callee) {
            let name = self.files.name(found);

            return if is_function(name) {
                self.result(Files::origin(found.0, name))
            } else {
                self.graph.add(Kinds::UNKNOWN)
            };
        }

        let text = reading.text(&callee);
        let Some((function, help)) = find_function(text).zip(help_for(text)) else {
            return self.graph.add(Kinds::UNKNOWN);
        };
        let arguments = split_arguments(&reading.tokens[..range.end], range.start + 1);
        let first = arguments.first().cloned();
        let kinds = match help.returns {
            Some(kinds) => Kinds::of_all(kinds),
            None if function.returns == Returns::Never => Kinds::default(),
            None => Kinds::NULL,
        };

        match first {
            Some(array) if SAME_ARRAY.contains(&text) => {
                let from = self.read(&(file, array));
                let to = self.graph.add(kinds);

                self.graph.add_rule(Rule::Shares { from, to });
                // Uno que no tiene nombre, como en `Rellenar([], 0, 3)`, sólo se ve aquí.
                if let Some(value) = stored_argument(text).and_then(|place| arguments.get(place)) {
                    let from = self.read(&(file, value.clone()));

                    self.graph.add_rule(Rule::Writes { from, to });
                }
                to
            }
            Some(array) if text == standard::MAP || text == standard::FILTER => {
                let from = if text == standard::MAP {
                    let written: Vec<_> = arguments.into_iter().map(|part| (file, part)).collect();

                    self.received_result(text, &written)
                } else {
                    let array = self.read(&(file, array));

                    self.read_position(array)
                };
                let (array, to) = self.graph.add_block(kinds);

                self.graph.add_rule(Rule::Same { from, to });
                array
            }
            Some(_) if text == standard::REDUCE => {
                let written: Vec<_> = arguments.into_iter().map(|part| (file, part)).collect();

                self.accumulated(&written)
            }
            // También da NULO, si falla.
            Some(_) if text == standard::TRY => {
                let written: Vec<_> = arguments.into_iter().map(|part| (file, part)).collect();
                let from = self.received_result(text, &written);
                let to = self.graph.add(Kinds::NULL);

                self.graph.add_rule(Rule::Same { from, to });
                to
            }
            // También da NULO, si está vacío.
            Some(array) if matches!(text, standard::LAST | standard::TAKE_LAST) => {
                let array = self.read(&(file, array));
                let to = self.read_position(array);

                self.graph.gain(to, Kinds::NULL);
                to
            }
            Some(kind) if RESERVES.contains(&text) => {
                let (block, items) = self.graph.add_block(kinds);
                let kind = Type::from_name(reading.text(&reading.tokens[kind.start]));

                // De una estructura entera no se dice nada: se usa campo a campo.
                self.graph
                    .gain(items, kind.map_or(Kinds::UNKNOWN, Kinds::of_type));
                block
            }
            Some(pointer) if SAME_POINTER.contains(&text) => {
                let to = self.graph.add(kinds);
                let pointer = if text == memory::ADDRESS {
                    let tokens = &reading.tokens[pointer.clone()];

                    last_index(tokens).map(|index| pointer.start..pointer.start + index)
                } else {
                    Some(pointer)
                };

                if let Some(pointer) = pointer {
                    let from = self.read(&(file, pointer));

                    self.graph.add_rule(Rule::Shares { from, to });
                }
                to
            }
            _ if kinds == Kinds::ARRAY => {
                let (array, items) = self.graph.add_block(kinds);

                // Las demás dan textos: partes de una cadena, líneas o rutas.
                self.graph.gain(
                    items,
                    if BYTES.contains(&text) {
                        Kinds::NUMBER
                    } else {
                        Kinds::TEXT
                    },
                );
                array
            }
            _ => self.graph.add(kinds),
        }
    }

    // ---- Lo que pide cómo se usa un valor

    fn read_comparison(&mut self, left: &Written, right: &Written) {
        for (side, other) in [(left, right), (right, left)] {
            self.read(side);
            if let Some(kinds) = self.literal(other)
                && kinds != Kinds::NULL
            {
                self.hint(side, kinds);
            }
        }
    }

    /// Sólo vale para un nombre: de una expresión ya se sabe lo que da.
    fn hint(&mut self, (file, range): &Written, kinds: Kinds) {
        let reading = self.files.reading(*file);
        let range = without_group(&reading.tokens, range.clone());

        if let [name] = &reading.tokens[range]
            && name.kind == Kind::Identifier
        {
            let node = self.read_name(*file, name);

            self.graph.add_hint(node, kinds);
        }
    }

    fn literal(&self, (file, range): &Written) -> Option<Kinds> {
        let tokens = &self.files.reading(*file).tokens;

        match &tokens[without_group(tokens, range.clone())] {
            [value] => literal(value.kind),
            [sign, value] if matches!(sign.kind, Kind::Minus | Kind::Plus) => literal(value.kind),
            _ => None,
        }
    }
}

const fn literal(kind: Kind) -> Option<Kinds> {
    Some(match kind {
        Kind::Number | Kind::Scientific => Kinds::NUMBER,
        Kind::Text | Kind::UnclosedText => Kinds::TEXT,
        Kind::True | Kind::False => Kinds::BOOLEAN,
        Kind::Null => Kinds::NULL,
        _ => return None,
    })
}

/// Lo que una función de biblioteca pide de un argumento, por cómo se llama su parámetro.
fn asked_by(parameter: &str) -> Option<Kinds> {
    Some(match parameter {
        "arreglo" | "bytes" => Kinds::ARRAY,
        "cadena" | "separador" | "ruta" | "caracter" => Kinds::TEXT,
        "numero" | "radianes" | "grados" | "indice" | "posicion" | "base" | "codigo" | "veces"
        | "ancho" | "decimales" | "cantidad" => Kinds::NUMBER,
        _ => return None,
    })
}

fn includes_memory(reading: &Reading) -> bool {
    reading.statements().any(|(tokens, _)| {
        matches!(tokens, [include, library]
            if include.kind == Kind::Include
                && reading.text(library).trim_matches('"') == Library::Memory.name())
    })
}

/// Dónde se abre la posición con la que termina algo, como en `A[i]`.
fn last_index(tokens: &[Token]) -> Option<usize> {
    let last = tokens.len().checked_sub(1)?;

    (tokens[last].kind == Kind::RBracket)
        .then(|| opening_of(tokens, last))
        .filter(|&opening| opening > 0)
}

/// Los trozos que separan unos símbolos, sin mirar dentro de `()` ni de `[]`.
fn split(tokens: &[Token], separates: impl Fn(usize) -> bool) -> Vec<Range<usize>> {
    let mut parts = Vec::new();
    let mut start = 0;
    let mut index = 0;

    while index < tokens.len() {
        if separates(index) {
            parts.push(start..index);
            start = index + 1;
        } else if tokens[index].kind.opens_group() {
            index = closing_of(tokens, index);
        }
        index += 1;
    }
    parts.push(start..tokens.len());
    parts
}

/// Lo que une una operación. En `-a` y en `*p` el símbolo no tiene nada delante, y no separa.
fn split_operands(tokens: &[Token], is_operator: impl Fn(Kind) -> bool) -> Vec<Range<usize>> {
    split(tokens, |index| {
        is_operator(tokens[index].kind)
            && index.checked_sub(1).is_some_and(|before| {
                let before = tokens[before].kind;

                before.closes_group() || before == Kind::Identifier || literal(before).is_some()
            })
    })
}

/// Las instrucciones de cada bloque de un texto.
struct Blocks<'a> {
    reading: &'a Reading,
    statements: HashMap<ScopeId, Vec<&'a Statement>>,
}

impl<'a> Blocks<'a> {
    fn of(reading: &'a Reading) -> Self {
        let mut statements: HashMap<_, Vec<_>> = HashMap::new();

        for statement in &reading.statements {
            statements
                .entry(statement.scope)
                .or_default()
                .push(statement);
        }
        Self {
            reading,
            statements,
        }
    }

    /// Si un bloque no puede llegar a su final: siempre pasa antes por un `retornar`, falla o no termina.
    fn always_return(&self, block: ScopeId) -> bool {
        let mut statements = self
            .statements
            .get(&block)
            .map_or(&[][..], Vec::as_slice)
            .iter()
            .peekable();

        while let Some(statement) = statements.next() {
            let returns =
                |statement: &Statement| statement.body.is_some_and(|body| self.always_return(body));

            match &self.reading.tokens[statement.tokens.clone()] {
                [first, ..] if first.kind == Kind::Return => return true,
                [first, condition] if first.kind == Kind::While && condition.kind == Kind::True => {
                    return true;
                }
                [first, ..] if first.kind == Kind::If => {
                    let mut all_return = returns(statement);
                    let mut has_otherwise = false;

                    while let Some(branch) = statements.next_if(|branch| {
                        self.reading.tokens[branch.tokens.start].kind == Kind::Else
                    }) {
                        has_otherwise = branch.tokens.len() == 1;
                        all_return &= returns(branch);
                    }
                    if has_otherwise && all_return {
                        return true;
                    }
                }
                [name, opening, ..]
                    if name.kind == Kind::Identifier
                        && opening.kind == Kind::LParen
                        && self.reading.find(name).is_none()
                        && find_function(self.reading.text(name))
                            .is_some_and(|function| function.returns == Returns::Never) =>
                {
                    return true;
                }
                _ => {}
            }
        }
        false
    }
}
