//! Lo que queda a medias cuando un error se atrapa y el programa sigue: ver `Intentar`.
//!
//! En `F(Crear(), A[-1])` nadie llega a guardar lo que dio `Crear`, y hay que liberarlo. Lo que ya estaba así antes es de quien
//! esperaba el error, y se conserva.
//!
//! De los bloques con un solo dueño se apunta cuáles se quedan sin él mientras se espera un error: así, una llamada que no falla
//! no cuesta más por muchos que haya. De los compartidos y de los préstamos hay que buscar quién los tiene, antes y después.

use std::collections::{HashMap, HashSet};

use super::Memory;
use super::loans::LoanRef;
use super::pointers::Cause;
use crate::value::{BlockRef, PointerRef, Value};

/// Lo que se sabe de la memoria al empezar una llamada que puede fallar.
pub(crate) struct Watch {
    /// Qué número tiene entre todas: lo que se apuntó después es de ella.
    number: u64,
    before: Loose,
}

/// Lo que no guarda nadie en un momento.
#[derive(Default)]
struct Loose {
    /// Cuántos dueños de cada bloque compartido, por el número de su reserva: su ficha puede pasar después a otro.
    owners: HashMap<u32, i64>,
    loans: Vec<LoanRef>,
}

impl Memory {
    /// Si al empezar una llamada que puede fallar hay bloques compartidos o algo prestado. Sólo entonces hace falta
    /// saber qué guardan las variables y las instrucciones sin terminar, porque hay que recorrer todas las llamadas en marcha.
    pub const fn has_others(&self) -> bool {
        self.blocks.has_shared() || !self.loans.are_none()
    }

    /// Empieza una de esas llamadas. `held` es lo que se guarda, si hace falta.
    pub fn watch(&mut self, held: &[Value]) -> Watch {
        Watch {
            number: self.blocks.watch(),
            before: self.find_loose(held),
        }
    }

    /// Termina una de esas llamadas.
    pub fn end_watch(&mut self) {
        self.blocks.end_watch();
    }

    /// Si al fallar una puede haber algo que no guarda nadie.
    pub fn may_be_loose(&self, watch: &Watch) -> bool {
        self.has_others() || !self.blocks.loose_since(watch.number).is_empty()
    }

    /// Falló una, y sus funciones ya terminaron: termina lo que no guarda nadie, salvo lo que ya estaba así antes.
    pub fn end_loose(&mut self, watch: &Watch, held: &[Value]) {
        let mut blocks = self.blocks.loose_since(watch.number);
        let Loose { owners, loans } = self.find_loose(held);
        // Los que tiene una instrucción a medias.
        let kept: HashSet<BlockRef> = self.owners_in(held).collect();

        blocks.retain(|block| !kept.contains(block));
        for &loan in loans
            .iter()
            .filter(|loan| !watch.before.loans.contains(loan))
        {
            self.loans.end(&mut self.blocks, loan, None);
        }

        let mut extra: Vec<_> = blocks.into_iter().map(|block| (block, 1)).collect();

        if !owners.is_empty() {
            extra.extend(self.blocks.iter().filter_map(|(block, record)| {
                let known = watch
                    .before
                    .owners
                    .get(&record.serial)
                    .copied()
                    .unwrap_or(0);
                let extra = owners.get(&record.serial)? - known;

                u32::try_from(extra)
                    .ok()
                    .filter(|&extra| extra > 0)
                    .map(|extra| (block, extra))
            }));
        }

        // Primero, los últimos que se reservaron.
        extra.sort_unstable_by_key(|(block, _)| std::cmp::Reverse(block.0));
        for (block, extra) in extra {
            // Liberar uno puede liberar otro.
            if self.blocks.is_alive(block)
                && (!self.blocks.origin_of(block).is_shared
                    || self.blocks.remove_owners(block, extra) == 0)
            {
                self.release_all(block, Cause::Ended, None);
            }
        }
    }

    /// Los bloques de los que es dueño alguno de esos valores.
    fn owners_in(&self, held: &[Value]) -> impl Iterator<Item = BlockRef> {
        held.iter()
            .filter_map(|&value| self.view(value))
            .filter(|pointer| self.is_owner(pointer) && self.ending_of(pointer).is_none())
            .map(|pointer| pointer.block)
    }

    /// De los bloques compartidos y de los préstamos, lo que no está entre lo que se guarda.
    fn find_loose(&self, held: &[Value]) -> Loose {
        let mut owners: HashMap<u32, i64> = HashMap::new();

        if self.blocks.has_shared() {
            for (block, record) in self.blocks.iter() {
                if self.blocks.origin(record.origin).is_shared {
                    owners.insert(record.serial, i64::from(self.blocks.owners(block)));
                }
            }

            let stored = self
                .blocks
                .iter()
                .flat_map(|(block, _)| self.owned_blocks(block));

            for block in stored.chain(self.owners_in(held)) {
                if let Some(count) = owners.get_mut(&self.blocks.get(block).serial) {
                    *count -= 1;
                }
            }
        }

        let kept: HashSet<PointerRef> = held
            .iter()
            .filter_map(|&value| self.view(value)?.own)
            .collect();
        let loans = self
            .loans
            .running()
            .filter(|&loan| {
                self.loans
                    .get(loan)
                    .pointer
                    .is_none_or(|pointer| !kept.contains(&pointer))
            })
            .collect();

        Loose { owners, loans }
    }
}
