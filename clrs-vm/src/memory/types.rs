//! Los tipos de los elementos de un bloque: los de la biblioteca y las estructuras del programa.

use std::rc::Rc;

use bytecode::{MemberId, Program, Structure};
use catalog::memory::{Layout, Type};

use super::names::list_names;

/// Un tipo, con todo lo que hace falta para usar sus elementos.
#[derive(Debug)]
pub(crate) struct ElementType {
    pub name: String,
    pub size: u32,
    pub alignment: u32,
    /// Cuál es, si no es una estructura.
    pub simple: Option<Type>,
    /// Sus campos, en orden, si es una estructura. Detrás van los de las que lleva dentro que el programa nombra de una vez,
    /// como `nacimiento.dia`.
    fields: Vec<Part>,
    /// Cuántos de ellos son suyos.
    own_count: usize,
    /// Todo lo que guarda un elemento, también lo de las estructuras que lleva dentro. En un tipo simple, sólo él mismo.
    pub data: Vec<Datum>,
    /// En qué bytes de un elemento hay un puntero.
    pointers: Rc<[u32]>,
    /// Qué campo es cada nombre, por su número. Cero, si no lo tiene; si no, su posición más uno.
    positions: Vec<u16>,
    /// Sus métodos, en el orden en que se declaran: el nombre y la función.
    methods: Vec<(MemberId, u32)>,
}

/// Un campo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Part {
    pub name: MemberId,
    /// El número de su tipo.
    pub kind: u16,
    /// Cuál es, si no es una estructura.
    pub simple: Option<Type>,
    pub offset: u32,
}

/// Algo de un elemento que se lee y se escribe de una vez.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Datum {
    pub kind: Type,
    pub offset: u32,
}

#[derive(Debug, Default)]
pub(crate) struct Types {
    kinds: Vec<ElementType>,
    /// Los nombres de los campos y de los métodos.
    members: Vec<String>,
}

impl ElementType {
    /// Un campo, por su nombre.
    #[inline]
    pub fn field(&self, name: MemberId) -> Option<&Part> {
        let position = *self.positions.get(usize::from(name.0))?;

        self.fields.get(usize::from(position).checked_sub(1)?)
    }

    /// Sus campos, sin los de las estructuras que lleva dentro.
    pub fn own_fields(&self) -> &[Part] {
        &self.fields[..self.own_count]
    }

    /// Qué función es un método.
    #[inline]
    pub fn method(&self, name: MemberId) -> Option<u32> {
        self.methods
            .iter()
            .find(|(known, _)| *known == name)
            .map(|(_, function)| *function)
    }

    pub fn has_pointers(&self) -> bool {
        !self.pointers.is_empty()
    }

    pub fn pointer_offsets(&self) -> Rc<[u32]> {
        Rc::clone(&self.pointers)
    }

    /// Lo que mide su parte más pequeña.
    pub fn unit(&self) -> u32 {
        self.data
            .iter()
            .map(|datum| datum.kind.size())
            .min()
            .unwrap_or(1)
    }
}

/// Cuáles de unos datos son punteros.
fn pointers_in(data: &[Datum]) -> Rc<[u32]> {
    data.iter()
        .filter(|datum| datum.kind == Type::Pointer)
        .map(|datum| datum.offset)
        .collect()
}

impl Types {
    pub fn load(program: &Program) -> Self {
        let text = |id: bytecode::TextId| program.texts[id.0 as usize].clone();
        let kinds = Type::ALL
            .into_iter()
            .map(|kind| {
                let data = vec![Datum { kind, offset: 0 }];

                ElementType {
                    name: kind.name().to_owned(),
                    size: kind.size(),
                    alignment: kind.size(),
                    simple: Some(kind),
                    fields: Vec::new(),
                    own_count: 0,
                    pointers: pointers_in(&data),
                    data,
                    positions: Vec::new(),
                    methods: Vec::new(),
                }
            })
            .collect();
        let mut types = Self {
            kinds,
            members: program.members.iter().map(|&name| text(name)).collect(),
        };
        // Los nombres con un punto son de un campo de una estructura que va dentro de otra.
        let paths: Vec<_> = (0..)
            .zip(&types.members)
            .filter(|(_, name)| name.contains('.'))
            .map(|(id, name)| (MemberId(id), name.clone()))
            .collect();

        for structure in &program.structures {
            // Las que lleva dentro van antes en el programa.
            let next = types.structure(text(structure.name), structure, &paths);

            types.kinds.push(next);
        }
        types
    }

    /// Una estructura. Los tipos de sus campos ya están.
    fn structure(
        &self,
        name: String,
        structure: &Structure,
        paths: &[(MemberId, String)],
    ) -> ElementType {
        let kinds = || structure.fields.iter().map(|(_, kind)| self.get(kind.0));
        let layout = Layout::of(kinds().map(|kind| (kind.size, kind.alignment)));
        let mut fields: Vec<_> = structure
            .fields
            .iter()
            .zip(kinds())
            .zip(&layout.offsets)
            .map(|((&(name, id), kind), &offset)| Part {
                name,
                kind: id.0,
                simple: kind.simple,
                offset,
            })
            .collect();
        let data: Vec<_> = kinds()
            .zip(&layout.offsets)
            .flat_map(|(kind, &start)| {
                kind.data.iter().map(move |datum| Datum {
                    offset: start + datum.offset,
                    ..*datum
                })
            })
            .collect();
        let own_count = fields.len();

        for &(name, ref path) in paths {
            if let Ok(part) = self.follow(&fields[..own_count], path) {
                fields.push(Part { name, ..part });
            }
        }

        let mut positions = vec![0; self.members.len()];

        for (position, part) in (1..).zip(&fields) {
            positions[usize::from(part.name.0)] = position;
        }

        ElementType {
            name,
            size: layout.size,
            alignment: layout.alignment,
            simple: None,
            fields,
            own_count,
            pointers: pointers_in(&data),
            data,
            positions,
            methods: structure
                .methods
                .iter()
                .map(|&(name, function)| (name, function.0))
                .collect(),
        }
    }

    #[inline]
    pub fn get(&self, kind: u16) -> &ElementType {
        &self.kinds[usize::from(kind)]
    }

    /// El campo al que se llega desde los de una estructura con unos nombres, como `nacimiento.dia`. Si falla, lo que se
    /// encontró antes y el nombre que no está ahí.
    pub fn follow<'a>(
        &self,
        fields: &[Part],
        path: &'a str,
    ) -> Result<Part, (Option<Part>, &'a str)> {
        let mut found: Option<Part> = None;

        for name in path.split('.') {
            let fields = found.map_or(fields, |part| self.get(part.kind).own_fields());
            let next = fields.iter().find(|part| self.member(part.name) == name);

            found = Some(match next {
                Some(part) => Part {
                    offset: found.map_or(0, |outer| outer.offset) + part.offset,
                    ..*part
                },
                None => return Err((found, name)),
            });
        }
        found.ok_or((None, path))
    }

    /// Cómo se llega desde una estructura a lo que tiene en un byte: `nacimiento.dia`. `target` es el tipo de lo que se busca,
    /// si es una estructura: empieza donde su primer campo.
    pub fn path_to(&self, structure: u16, offset: u32, target: Option<u16>) -> String {
        let mut names = Vec::new();
        let (mut fields, mut offset) = (self.get(structure).own_fields(), offset);

        // Los campos van en orden: el que contiene un byte es el último que empieza antes.
        while let Some(part) = fields.iter().rfind(|part| part.offset <= offset) {
            names.push(self.member(part.name));
            offset -= part.offset;
            if part.simple.is_some() || (offset == 0 && target == Some(part.kind)) {
                break;
            }
            fields = self.get(part.kind).own_fields();
        }
        names.join(".")
    }

    /// El nombre de un campo o de un método.
    pub fn member(&self, name: MemberId) -> &str {
        &self.members[usize::from(name.0)]
    }

    /// El número de un nombre. Si el programa no lo usa, uno nuevo que no tiene ninguna estructura.
    pub fn member_named(&mut self, name: &str) -> MemberId {
        let known = self.members.iter().position(|member| member == name);
        let index = known.unwrap_or_else(|| {
            self.members.push(name.to_owned());
            self.members.len() - 1
        });

        MemberId(u16::try_from(index).unwrap_or(u16::MAX))
    }

    pub fn list_fields(&self, kind: &ElementType) -> String {
        list_names(kind.own_fields().iter().map(|part| self.member(part.name)))
    }

    pub fn list_methods(&self, kind: &ElementType) -> String {
        list_names(kind.methods.iter().map(|(name, _)| self.member(*name)))
    }
}
