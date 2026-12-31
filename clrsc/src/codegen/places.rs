//! Los sitios de los arreglos y de la memoria: `nombre[índice]`, `nodo.campo` y `*puntero`.
//!
//! Lo que se usa como puntero se lee sin comprobar nada: si no sirve, lo explica la propia instrucción.

use bytecode::{Instruction, MemberId, NoteId, Operand, Register};

use super::expressions::{First, Purpose, Row};
use super::{Generated, Generator, MAXIMUM_PARTS, too_large};
use crate::ast::{Expression, ExpressionKind, Name};
use crate::location::Location;
use crate::semantics::symbols::Names;

/// Los índices de `nombre[índice]…` o de `nodo.campo[índice]…`. Nada, si es otra cosa.
fn indexes_of(place: &Expression) -> &[Expression] {
    match &place.kind {
        ExpressionKind::Index { indexes, .. } | ExpressionKind::Field { indexes, .. } => indexes,
        _ => &[],
    }
}

/// Cómo se nombra lo que tiene los índices.
fn name_of(place: &Expression) -> String {
    match &place.kind {
        ExpressionKind::Index { name, .. } => name.text.clone(),
        ExpressionKind::Field { object, field, .. } => format!("{object}.{}", field.text),
        _ => place.to_string(),
    }
}

/// La variable en cuya posición, o en cuyo campo, se guarda algo. Nada, si hay algo más entre medias, salvo estructuras que van
/// dentro de otras: están en el mismo bloque.
pub(super) fn holder_of(names: &Names<'_>, place: &Expression) -> Option<Location> {
    let mut holder = match &place.kind {
        ExpressionKind::Index { name, indexes } => {
            return (indexes.len() == 1).then_some(name.location);
        }
        ExpressionKind::Field {
            object, indexes, ..
        } if indexes.is_empty() => object,
        ExpressionKind::Dereference(pointer) => pointer,
        _ => return None,
    };

    while let ExpressionKind::Field {
        object,
        field,
        indexes,
    } = &holder.kind
        && indexes.is_empty()
        && names.inner_structures(&field.text).is_some()
    {
        holder = object;
    }
    matches!(holder.kind, ExpressionKind::Variable(_)).then_some(holder.location)
}

/// Si es un campo, sin índices detrás.
fn is_plain_field(value: &Expression) -> bool {
    matches!(
        &value.without_groups().kind,
        ExpressionKind::Field { indexes, .. } if indexes.is_empty()
    )
}

impl Generator<'_> {
    /// Lo que se usa como puntero, sin guardarlo. De un campo que es otra estructura, vale un puntero a ella aunque el bloque
    /// tenga propiedad.
    pub(super) fn pointer(
        &mut self,
        value: &Expression,
        scratch: Option<Register>,
    ) -> Generated<Operand> {
        if let ExpressionKind::Field {
            object,
            field,
            indexes,
        } = &value.without_groups().kind
            && indexes.is_empty()
            && self.names.may_be_inner(&field.text)
        {
            return self.point_to_field(object, field, scratch);
        }
        self.uncopied(value, scratch)
    }

    /// Un valor que puede ser un dueño, tal como está: quien lo pide mira qué se puede hacer con él.
    pub(super) fn uncopied(
        &mut self,
        value: &Expression,
        scratch: Option<Register>,
    ) -> Generated<Operand> {
        if let ExpressionKind::Variable(_) = value.kind {
            self.name(value.location, scratch)
        } else {
            self.operand(value, scratch)
        }
    }

    /// `p.nacimiento`, si puede ser otra estructura.
    fn point_to_field(
        &mut self,
        object: &Expression,
        field: &Name,
        scratch: Option<Register>,
    ) -> Generated<Operand> {
        let target = scratch.unwrap_or_else(|| self.temporary());
        let level = self.level();
        let (object, field) = self.reach(object, field);
        let source = self.structure(object, Some(target))?;
        let note = self.note(&object.to_string(), "", None);

        self.emit(Instruction::PointToField {
            target,
            object: source,
            field,
            note,
        });
        self.release(level);
        Ok(Operand::register(target))
    }

    /// Para qué se calcula lo que recibe una función de la memoria, que nunca lo guarda: puede ser una estructura que va dentro
    /// de otra.
    pub(super) fn memory_purpose(&self, argument: &Expression) -> Purpose {
        if is_plain_field(argument) {
            Purpose::Structure
        } else {
            Purpose::Use
        }
    }

    /// Desde dónde se llega a un campo, y con qué nombre: a `p.nacimiento.dia`, desde `p` con `nacimiento.dia`, si `nacimiento` es
    /// siempre una estructura que va dentro de otra. Así no hace falta un puntero a ella, que en un recorrido serían millones.
    fn reach<'e>(&mut self, object: &'e Expression, field: &Name) -> (&'e Expression, MemberId) {
        let (mut start, mut path) = (object, field.text.clone());

        while let ExpressionKind::Field {
            object: outer,
            field: inner,
            indexes,
        } = &start.without_groups().kind
            && indexes.is_empty()
            && self.names.inner_structures(&inner.text).is_some()
        {
            path = format!("{}.{path}", inner.text);
            start = outer;
        }
        if self.can_add_member(&path) {
            (start, self.member(&path))
        } else {
            (object, self.member(&field.text))
        }
    }

    /// Para los errores de `*puntero`.
    fn pointer_note(&mut self, pointer: &Expression, whole: &Expression) -> NoteId {
        self.note(
            &pointer.without_groups().to_string(),
            &whole.to_string(),
            None,
        )
    }

    /// `*puntero`.
    pub(super) fn read_pointer(
        &mut self,
        pointer: &Expression,
        whole: &Expression,
        target: Register,
        scratch: Option<Register>,
    ) -> Generated<()> {
        let source = self.pointer(pointer, scratch)?;
        let note = self.pointer_note(pointer, whole);

        self.emit(Instruction::ReadPointer {
            target,
            pointer: source,
            note,
        });
        Ok(())
    }

    // ---- Posiciones

    /// Lo que tiene los índices: el arreglo o el puntero de una variable, o el de un campo.
    pub(super) fn holder(
        &mut self,
        place: &Expression,
        scratch: Option<Register>,
    ) -> Generated<Operand> {
        match &place.kind {
            ExpressionKind::Index { name, .. } => self.name(name.location, scratch),
            ExpressionKind::Field { object, field, .. } if self.names.may_be_inner(&field.text) => {
                self.point_to_field(object, field, scratch)
            }
            ExpressionKind::Field { object, field, .. } => {
                let target = scratch.unwrap_or_else(|| self.temporary());
                let level = self.level();

                self.read_field(object, field, target, Some(target))?;
                self.release(level);
                Ok(Operand::register(target))
            }
            _ => self.pointer(place, scratch),
        }
    }

    /// Los índices de una posición, en registros seguidos.
    fn indexes(&mut self, place: &Expression, scratch: Option<Register>) -> Generated<Row> {
        let indexes = indexes_of(place);

        if indexes.len() > MAXIMUM_PARTS {
            return Err(too_large(
                match &place.kind {
                    ExpressionKind::Index { name, .. } => name.location,
                    _ => place.location,
                },
                &format!(
                    "«{}» lleva {} índices seguidos, y se admiten hasta {MAXIMUM_PARTS}.",
                    name_of(place),
                    indexes.len()
                ),
            ));
        }
        self.row(&Purpose::Use.of(indexes), scratch)
    }

    /// Lo que tiene los índices, y los índices.
    fn position(
        &mut self,
        place: &Expression,
        scratch: Option<Register>,
    ) -> Generated<(Operand, Row)> {
        let level = self.level();
        let holder = self.holder(place, scratch)?;
        let (held, scratch) = self.hold(holder, level, scratch);
        let row = self.indexes(place, scratch)?;

        Ok((self.recall(held), row))
    }

    pub(super) fn read_position(
        &mut self,
        place: &Expression,
        target: Register,
        scratch: Option<Register>,
    ) -> Generated<()> {
        let name = self.text(&name_of(place));

        if let [index] = indexes_of(place) {
            let (array, index) = self.both(First::Holder(place), index, scratch)?;

            self.emit(Instruction::ReadItem {
                target,
                array,
                index,
                name,
            });
        } else {
            let (array, Row { first, count }) = self.position(place, scratch)?;

            self.emit(Instruction::ReadCell {
                target,
                array,
                first,
                count,
                name,
            });
        }
        Ok(())
    }

    // ---- Campos

    /// `nodo.campo`, sin los índices que lleve detrás.
    pub(super) fn read_field(
        &mut self,
        object: &Expression,
        field: &Name,
        target: Register,
        scratch: Option<Register>,
    ) -> Generated<()> {
        let (object, field) = self.reach(object, field);
        let label = object.to_string();
        let element = object.without_groups();

        // `nombre[índice].campo` se lee sin crear antes un puntero al elemento, que en un recorrido serían millones.
        if let [index] = indexes_of(element) {
            let (array, index) = self.both(First::Holder(element), index, scratch)?;
            let note = self.note(&name_of(element), &label, None);

            self.emit(Instruction::ReadItemField {
                target,
                array,
                index,
                field,
                note,
            });
        } else {
            let object = self.structure(object, scratch)?;
            let note = self.note(&label, "", None);

            self.emit(Instruction::ReadField {
                target,
                object,
                field,
                note,
            });
        }
        Ok(())
    }

    /// Lo que va antes de un punto. En `nodos[2].clave` y en `(*p).clave` no es un valor, sino un elemento del bloque: una
    /// estructura entera no se puede leer.
    pub(super) fn structure(
        &mut self,
        object: &Expression,
        scratch: Option<Register>,
    ) -> Generated<Operand> {
        let object = object.without_groups();

        if let ExpressionKind::Dereference(pointer) = &object.kind {
            let target = scratch.unwrap_or_else(|| self.temporary());
            let level = self.level();
            let source = self.pointer(pointer, Some(target))?;
            let note = self.pointer_note(pointer, object);

            self.emit(Instruction::PointBehind {
                target,
                pointer: source,
                note,
            });
            self.release(level);
            return Ok(Operand::register(target));
        }
        if indexes_of(object).is_empty() {
            return self.pointer(object, scratch);
        }

        let target = scratch.unwrap_or_else(|| self.temporary());
        let level = self.level();
        let note = self.note(&name_of(object), "", None);

        if let [index] = indexes_of(object) {
            let (array, index) = self.both(First::Holder(object), index, Some(target))?;

            self.emit(Instruction::PointToItem {
                target,
                array,
                index,
                note,
            });
        } else {
            let (array, Row { first, count }) = self.position(object, Some(target))?;

            self.emit(Instruction::PointToCell {
                target,
                array,
                first,
                count,
                note,
            });
        }
        self.release(level);
        Ok(Operand::register(target))
    }

    // ---- Guardar

    /// Guarda en una posición, en un campo o a donde apunta un puntero: primero se busca el sitio y al final se calcula el
    /// valor.
    pub(super) fn write_place(
        &mut self,
        place: &Expression,
        value: impl FnOnce(&mut Self) -> Generated<Operand>,
    ) -> Generated<()> {
        match &place.kind {
            ExpressionKind::Dereference(pointer) => {
                let target = self.pointer(pointer, None)?;
                let value = value(self)?;
                let note = self.pointer_note(pointer, place);

                self.emit(Instruction::WritePointer {
                    pointer: target,
                    value,
                    note,
                });
            }
            ExpressionKind::Field {
                object,
                field,
                indexes,
            } if indexes.is_empty() => {
                let (object, field) = self.reach(object, field);
                let target = self.structure(object, None)?;
                let value = value(self)?;
                let note = self.note(&object.to_string(), "", None);

                self.emit(Instruction::WriteField {
                    object: target,
                    field,
                    value,
                    note,
                });
            }
            _ => {
                let name = self.text(&name_of(place));
                let array = self.holder(place, None)?;

                if let [index] = indexes_of(place) {
                    let index = self.operand(index, None)?;
                    let value = value(self)?;

                    self.emit(Instruction::WriteItem {
                        array,
                        index,
                        value,
                        name,
                    });
                } else {
                    let Row { first, count } = self.indexes(place, None)?;
                    let value = value(self)?;

                    self.emit(Instruction::WriteCell {
                        array,
                        first,
                        count,
                        value,
                        name,
                    });
                }
            }
        }
        Ok(())
    }

    // ---- Las funciones que reciben un sitio, y no su valor

    /// `Direccion(sitio)`. La de `*p` es `p`.
    pub(super) fn address_of(
        &mut self,
        place: &Expression,
        target: Register,
        scratch: Option<Register>,
    ) -> Generated<()> {
        match &place.kind {
            ExpressionKind::Dereference(pointer) => {
                let source = self.movable(pointer, scratch)?;

                self.copy(target, source);
            }
            ExpressionKind::Field {
                object,
                field,
                indexes,
            } if indexes.is_empty() => {
                let (object, field) = self.reach(object, field);
                let source = self.structure(object, scratch)?;
                let note = self.note(&object.to_string(), "", None);

                self.emit(Instruction::AddressOfField {
                    target,
                    object: source,
                    field,
                    note,
                });
            }
            _ => {
                let note = self.note(&name_of(place), "", None);

                if let [index] = indexes_of(place) {
                    let (array, index) = self.both(First::Holder(place), index, scratch)?;

                    self.emit(Instruction::AddressOfItem {
                        target,
                        array,
                        index,
                        note,
                    });
                } else {
                    let (array, Row { first, count }) = self.position(place, scratch)?;

                    self.emit(Instruction::AddressOfCell {
                        target,
                        array,
                        first,
                        count,
                        note,
                    });
                }
            }
        }
        Ok(())
    }

    /// Un puntero que se copia para moverlo, como el de un `para`: no puede ser el dueño de un bloque.
    pub(super) fn movable(
        &mut self,
        pointer: &Expression,
        scratch: Option<Register>,
    ) -> Generated<Operand> {
        if !self.owners.may_own(pointer) {
            return self.operand(pointer, scratch);
        }

        let source = self.uncopied(pointer, scratch)?;
        let name = self.text(&pointer.without_groups().to_string());

        self.emit(Instruction::CheckMovable { source, name });
        Ok(source)
    }

    /// `Transferir(sitio)` deja sin bloque la variable, o el sitio, de donde lo toma. `call` es el lugar de la llamada.
    pub(super) fn transfer(
        &mut self,
        place: &Expression,
        call: Location,
        target: Register,
        scratch: Option<Register>,
    ) -> Generated<()> {
        match &place.kind {
            ExpressionKind::Variable(name) => {
                let source = self.name(place.location, scratch)?;
                let note = self.note(name, "", Some(call));

                self.emit(Instruction::Transfer {
                    target,
                    source,
                    note,
                });
            }
            ExpressionKind::Dereference(pointer) => {
                let source = self.pointer(pointer, scratch)?;
                let note = self.pointer_note(pointer, place);

                self.emit(Instruction::TransferBehind {
                    target,
                    pointer: source,
                    note,
                });
            }
            ExpressionKind::Field {
                object,
                field,
                indexes,
            } if indexes.is_empty() => {
                let (object, field) = self.reach(object, field);
                let source = self.structure(object, scratch)?;
                let note = self.note(&object.to_string(), "", None);

                self.emit(Instruction::TransferField {
                    target,
                    object: source,
                    field,
                    note,
                });
            }
            _ => {
                let (array, Row { first, count }) = self.position(place, scratch)?;
                let note = self.note(&name_of(place), "", None);

                self.emit(Instruction::TransferCell {
                    target,
                    array,
                    first,
                    count,
                    note,
                });
            }
        }
        Ok(())
    }
}
