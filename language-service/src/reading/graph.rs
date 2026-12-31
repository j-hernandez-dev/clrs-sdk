//! Cómo depende cada valor de un programa de los demás, y qué puede ser cada uno.

use std::collections::{BTreeSet, HashSet, VecDeque};

use super::kinds::Kinds;

/// Un valor del programa: una variable, un campo, lo que devuelve una función o una expresión.
pub type NodeId = usize;

/// Lo que puede ser un valor.
#[derive(Debug, Default)]
struct Node {
    kinds: Kinds,
    /// Si es un arreglo o un puntero, lo que hay en sus posiciones: un valor por cada sitio del programa que lo crea.
    items: BTreeSet<NodeId>,
    /// Las reglas que hay que repetir si cambia.
    uses: Vec<usize>,
}

/// Cómo depende un valor de otros.
#[derive(Debug, Clone, Copy)]
pub enum Rule {
    /// Es lo mismo.
    Same { from: NodeId, to: NodeId },
    /// Es lo que recibe un parámetro. Si no se sabe qué es, vale lo que dicen las demás llamadas.
    Gives { from: NodeId, to: NodeId },
    /// Es otro puntero a lo mismo.
    Shares { from: NodeId, to: NodeId },
    /// `A[i]` o `*p`.
    Reads { from: NodeId, to: NodeId },
    /// `A[i] = valor`.
    Writes { from: NodeId, to: NodeId },
    /// `a + b`.
    Plus([NodeId; 2], NodeId),
    /// `a - b`.
    Minus([NodeId; 2], NodeId),
}

/// Los valores de un programa.
#[derive(Debug, Default)]
pub struct Graph {
    nodes: Vec<Node>,
    rules: Vec<Rule>,
    /// Lo que pide cómo se usa un valor: en `n * 2`, un número.
    hints: Vec<(NodeId, Kinds)>,
    /// Los valores que llegan de fuera de su expresión: si no se sabe nada de ellos, pueden ser cualquier cosa.
    sources: Vec<NodeId>,
    /// Lo que ya se sabe que va de una posición a otro valor, o al revés.
    moved: HashSet<(NodeId, NodeId)>,
    /// Las reglas que faltan. Las cuentas van aparte: esperan a que se sepa si algo es un puntero.
    pending: VecDeque<usize>,
    pending_sums: VecDeque<usize>,
    is_pending: Vec<bool>,
}

impl Graph {
    pub fn add(&mut self, kinds: Kinds) -> NodeId {
        self.nodes.push(Node {
            kinds,
            ..Node::default()
        });
        self.nodes.len() - 1
    }

    /// Un sitio donde se guarda algo.
    pub fn add_source(&mut self) -> NodeId {
        let node = self.add(Kinds::default());

        self.sources.push(node);
        node
    }

    /// Un arreglo o un bloque nuevos, y lo que hay en sus posiciones.
    pub fn add_block(&mut self, kinds: Kinds) -> (NodeId, NodeId) {
        let block = self.add(kinds);
        let items = self.add_source();

        self.nodes[block].items.insert(items);
        (block, items)
    }

    pub fn add_rule(&mut self, rule: Rule) {
        let number = self.rules.len();
        let inputs = match rule {
            Rule::Same { from, .. }
            | Rule::Gives { from, .. }
            | Rule::Shares { from, .. }
            | Rule::Reads { from, .. } => [from, from],
            // Lo que se guarda se sigue desde que se sabe dónde.
            Rule::Writes { to, .. } => [to, to],
            Rule::Plus(sides, _) | Rule::Minus(sides, _) => sides,
        };

        self.rules.push(rule);
        self.is_pending.push(false);
        self.nodes[inputs[0]].uses.push(number);
        if inputs[1] != inputs[0] {
            self.nodes[inputs[1]].uses.push(number);
        }
        self.repeat(number);
    }

    pub fn add_hint(&mut self, node: NodeId, kinds: Kinds) {
        self.hints.push((node, kinds));
    }

    pub fn kinds_of(&self, node: NodeId) -> Kinds {
        self.nodes[node].kinds
    }

    /// Añade clases a un valor.
    pub fn gain(&mut self, node: NodeId, kinds: Kinds) {
        let known = &mut self.nodes[node].kinds;
        let before = *known;

        *known |= kinds;
        if *known != before {
            self.has_changed(node);
        }
    }

    /// Decide qué puede ser cada valor. Primero, con lo que se guarda en cada uno; de lo que nadie guarda, con lo que pide cómo
    /// se usa; y del resto no se sabe nada.
    pub fn solve(&mut self, parameters: &[NodeId]) {
        self.spread();

        let hints: Vec<_> = self
            .hints
            .iter()
            .copied()
            .filter(|&(node, _)| self.nodes[node].kinds.is_empty())
            .collect();

        for (node, kinds) in hints {
            self.gain(node, kinds);
            if kinds.has(Kinds::ARRAY) {
                let items = self.add_source();

                self.nodes[node].items.insert(items);
                self.has_changed(node);
            }
        }
        self.spread();
        self.accept_unknown(parameters);
    }

    /// De lo que no se sabe nada puede ser cualquier cosa, empezando por lo que nadie guarda. Lo que se calcula con ello aún puede
    /// saberse: `"Hola, " + nombre` es una cadena.
    fn accept_unknown(&mut self, parameters: &[NodeId]) {
        let stored: HashSet<_> = self
            .rules
            .iter()
            .filter_map(|rule| match rule {
                Rule::Same { to, .. } | Rule::Gives { to, .. } => Some(*to),
                _ => None,
            })
            .collect();
        let anything = self.add(Kinds::UNKNOWN);

        // Un arreglo o un puntero que no se sabe de dónde salen: tampoco lo que hay en ellos.
        for node in 0..self.nodes.len() {
            if self.nodes[node].items.is_empty()
                && self.nodes[node].kinds.has(Kinds::ARRAY | Kinds::POINTER)
            {
                self.nodes[node].items.insert(anything);
                self.has_changed(node);
            }
        }

        let sources = self.sources.clone();
        let unstored: Vec<_> = sources
            .iter()
            .copied()
            .filter(|source| !stored.contains(source))
            .collect();

        // Los parámetros van antes que lo demás: en una función que se llama a sí misma, pueden recibir sólo lo que ellos dan.
        for group in [&unstored[..], parameters, &sources] {
            for &node in group {
                if self.nodes[node].kinds.is_empty() {
                    self.gain(node, Kinds::UNKNOWN);
                }
            }
            self.spread();
        }
    }

    // ---- Las reglas

    /// Hasta que ningún valor gana otra clase.
    fn spread(&mut self) {
        while let Some(rule) = self
            .pending
            .pop_front()
            .or_else(|| self.pending_sums.pop_front())
        {
            self.is_pending[rule] = false;
            self.apply(self.rules[rule]);
        }
    }

    fn has_changed(&mut self, node: NodeId) {
        for index in 0..self.nodes[node].uses.len() {
            self.repeat(self.nodes[node].uses[index]);
        }
    }

    fn repeat(&mut self, rule: usize) {
        if std::mem::replace(&mut self.is_pending[rule], true) {
            return;
        }
        if matches!(self.rules[rule], Rule::Plus(..) | Rule::Minus(..)) {
            self.pending_sums.push_back(rule);
        } else {
            self.pending.push_back(rule);
        }
    }

    fn apply(&mut self, rule: Rule) {
        match rule {
            Rule::Same { from, to } => {
                self.gain(to, self.nodes[from].kinds);
                self.share(from, to);
            }
            Rule::Gives { from, to } => {
                self.gain(to, self.nodes[from].kinds.without(Kinds::UNKNOWN));
                self.share(from, to);
            }
            Rule::Shares { from, to } => self.share(from, to),
            Rule::Reads { from, to } => {
                // Una posición de una cadena es otra cadena.
                self.gain(
                    to,
                    self.nodes[from].kinds.within(Kinds::TEXT | Kinds::UNKNOWN),
                );
                for item in self.items_of(from) {
                    self.move_from(item, to);
                }
            }
            Rule::Writes { from, to } => {
                for item in self.items_of(to) {
                    self.move_from(from, item);
                }
            }
            Rule::Plus(sides, to) => {
                let [left, right] = sides.map(|side| self.nodes[side].kinds);

                self.gain(to, left.plus(right));
                self.share_moved(sides, to);
            }
            Rule::Minus(sides, to) => {
                let [left, right] = sides.map(|side| self.nodes[side].kinds);

                self.gain(to, left.minus(right));
                self.share_moved(sides, to);
            }
        }
    }

    fn move_from(&mut self, from: NodeId, to: NodeId) {
        if from != to && self.moved.insert((from, to)) {
            self.add_rule(Rule::Same { from, to });
        }
    }

    fn share(&mut self, from: NodeId, to: NodeId) {
        if from == to || self.nodes[from].items.is_subset(&self.nodes[to].items) {
            return;
        }

        let items = self.nodes[from].items.clone();

        self.nodes[to].items.extend(items);
        self.has_changed(to);
    }

    /// Un puntero que avanza o retrocede sigue en el mismo bloque.
    fn share_moved(&mut self, sides: [NodeId; 2], to: NodeId) {
        for side in sides {
            if self.nodes[side].kinds.has(Kinds::POINTER) {
                self.share(side, to);
            }
        }
    }

    fn items_of(&self, node: NodeId) -> Vec<NodeId> {
        let node = &self.nodes[node];

        if node.kinds.has(Kinds::ARRAY | Kinds::POINTER) {
            node.items.iter().copied().collect()
        } else {
            Vec::new()
        }
    }
}
