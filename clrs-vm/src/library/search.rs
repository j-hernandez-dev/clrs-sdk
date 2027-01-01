//! Buscar por la mitad en un arreglo que está como lo deja `Ordenar`.

use std::cmp::Ordering;

use super::{Answer, Context, list};
use crate::collation::Key;
use crate::convert::is_equal;
use crate::value::{ArrayRef, Packed, Value};

/// Lo que se busca.
struct Wanted {
    value: Packed,
    /// Lo que lo ordena entre lo que no son números.
    key: Key,
}

/// `BuscarBinario(arreglo, valor)`
pub(super) fn binary(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    let array = list(arguments);
    let value = arguments[1].or_null();

    // Como con `==`, no es igual a nada.
    if value.as_number().is_some_and(f64::is_nan) {
        return Ok(Value::Number(-1.0));
    }

    let wanted = Wanted {
        value,
        key: context.key(value),
    };
    let end = context.find_end(array);
    let mut place = context.find_first(array, end, &wanted)?;
    let mut found = None;

    // Dos textos distintos pueden ir juntos en el orden. Casi siempre, el primero ya es el que se busca.
    while place < end && context.compare(array, place, &wanted)?.is_eq() {
        let item = context.heap.array(array).get(place);

        if is_equal(context.heap, item.value(), value.value()) {
            found = Some(place);
            break;
        }
        place += 1;
    }
    // Las posiciones sin valor cuentan como NULO, y van al final.
    if value == Packed::NULL && end < context.heap.array(array).len() {
        found = found.or(Some(end));
    }

    #[allow(clippy::cast_precision_loss, reason = "ninguno es tan largo")]
    Ok(Value::Number(found.map_or(-1.0, |place| place as f64)))
}

impl Context<'_, '_> {
    fn key(&mut self, value: Packed) -> Key {
        let text = self.text_of(value);

        Key::new(self.heap.units(text))
    }

    /// Dónde terminan las posiciones que tienen valor.
    fn find_end(&mut self, array: ArrayRef) -> usize {
        let items = self.heap.array(array);
        let (mut left, mut right) = (0, items.len());

        if right == 0 || items.get(right - 1) != Packed::UNSET {
            return right;
        }
        while left < right {
            let middle = usize::midpoint(left, right);

            if items.get(middle) == Packed::UNSET {
                right = middle;
            } else {
                left = middle + 1;
            }
        }
        left
    }

    /// Dónde está lo primero que no va antes de lo que se busca.
    fn find_first(
        &mut self,
        array: ArrayRef,
        end: usize,
        wanted: &Wanted,
    ) -> Result<usize, String> {
        let (mut left, mut right) = (0, end);

        while left < right {
            let middle = usize::midpoint(left, right);

            self.count_work(1);
            if self.compare(array, middle, wanted)?.is_lt() {
                left = middle + 1;
            } else {
                right = middle;
            }
        }
        Ok(left)
    }

    /// Si un elemento va antes o después de lo que se busca. Es el orden de `Ordenar`, que entre números y cadenas puede
    /// contradecirse: con los dos no se puede buscar.
    fn compare(
        &mut self,
        array: ArrayRef,
        place: usize,
        wanted: &Wanted,
    ) -> Result<Ordering, String> {
        let item = self.heap.array(array).get(place).or_null();
        let is_text = |value: Packed| matches!(value.value(), Value::Text(_));
        let explain = |wanted: &str, found: &str| {
            format!(
                "«BuscarBinario» busca {wanted}, y en la posición {place} hay {found}. \
                 Un arreglo con números y cadenas no tiene un orden con el que buscar."
            )
        };

        match (item.as_number(), wanted.value.as_number()) {
            (Some(item), Some(wanted)) => Ok(item.partial_cmp(&wanted).unwrap_or(Ordering::Less)),
            (None, Some(_)) if is_text(item) => Err(explain("un número", "una cadena")),
            (Some(_), None) if is_text(wanted.value) => Err(explain("una cadena", "un número")),
            _ => Ok(self.key(item).cmp(&wanted.key)),
        }
    }
}
