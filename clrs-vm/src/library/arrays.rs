//! Las funciones que trabajan con arreglos. Las que lo cambian devuelven el mismo arreglo.

use std::collections::HashMap;

use catalog::values::MAXIMUM_INDEX;

use super::order;
use super::{Answer, Context, TOO_LONG, list, position, text};
use crate::array::Array;
use crate::collation::Key;
use crate::convert::is_equal;
use crate::heap::Heap;
use crate::machine::{MAXIMUM_MEMORY, TOO_MUCH_MEMORY};
use crate::text::{MAXIMUM_LENGTH, TextBuilder};
use crate::value::{ArrayRef, Packed, Value};

/// Cuántos elementos caben en la memoria de un programa.
pub(super) const MAXIMUM_ITEMS: usize = 1 << 29;

impl Context<'_, '_> {
    /// Todos los elementos de un arreglo, también las posiciones sin valor.
    pub(super) fn items(&self, array: ArrayRef) -> Result<Vec<Packed>, String> {
        let array = self.heap.array(array);

        if array.len() > MAXIMUM_ITEMS {
            return Err(TOO_MUCH_MEMORY.to_owned());
        }
        Ok(array.iter().collect())
    }

    /// Falla si un arreglo ya no puede tener otro elemento.
    fn check_growth(&self, array: ArrayRef) -> Result<(), String> {
        #[allow(clippy::cast_precision_loss, reason = "cabe en 32 bits")]
        if self.heap.array(array).len() as f64 > MAXIMUM_INDEX {
            return Err(TOO_LONG.to_owned());
        }
        Ok(())
    }

    /// Dónde está un valor en un arreglo. Una posición sin valor es NULO.
    fn find(&mut self, array: ArrayRef, value: Packed, finds_nan: bool) -> Option<usize> {
        let place = self.find_item(array, value.or_null(), finds_nan);

        self.count_work(place.map_or_else(|| self.heap.array(array).len(), |place| place + 1));
        place
    }

    fn find_item(&mut self, array: ArrayRef, value: Packed, finds_nan: bool) -> Option<usize> {
        let items = self.heap.array(array);

        if value == Packed::NULL {
            return items.iter().position(|item| item.or_null() == Packed::NULL);
        }
        if let Some(number) = value.as_number() {
            return items.find(|item| {
                item.as_number().is_some_and(|item| {
                    item == number || (finds_nan && item.is_nan() && number.is_nan())
                })
            });
        }
        if value.is_pointer() {
            // Como con «==», es el mismo si apunta al mismo sitio.
            return items.find(|item| {
                item.is_pointer() && self.heap.memory.is_same(item.value(), value.value())
            });
        }
        if !matches!(value.value(), Value::Text(_)) {
            return items.find(|item| item == value);
        }

        // Comparar dos textos puede juntar sus partes, así que se busca cada elemento por separado.
        let mut start = 0;

        while let Some((place, item)) = self.heap.array(array).entry_from(start) {
            if matches!(item.value(), Value::Text(_))
                && is_equal(self.heap, item.value(), value.value())
            {
                return Some(place);
            }
            start = place + 1;
        }
        None
    }

    /// Dónde está por última vez. Empieza por el final.
    fn find_last(&mut self, array: ArrayRef, value: Packed) -> Option<usize> {
        let length = self.heap.array(array).len();
        let place = self.find_item_before(array, length, value.or_null());

        self.count_work(length - place.unwrap_or(0));
        place
    }

    fn find_item_before(
        &mut self,
        array: ArrayRef,
        mut end: usize,
        value: Packed,
    ) -> Option<usize> {
        if value == Packed::NULL {
            let items = self.heap.array(array);

            return (0..end)
                .rev()
                .find(|&place| items.get(place).or_null() == Packed::NULL);
        }
        while let Some((place, item)) = self.heap.array(array).entry_before(end) {
            if is_equal(self.heap, item.value(), value.value()) {
                return Some(place);
            }
            end = place;
        }
        None
    }

    /// Dónde está un valor, escrito como texto, dentro de un texto.
    fn find_text(&mut self, arguments: &[Packed]) -> Option<usize> {
        let part = self.text_of(arguments[1]);
        let (whole, part) = self.heap.both_units(text(arguments), part);

        let (place, length) = (whole.find(part), whole.len());
        let read = place.map_or(length, |place| place + part.len());

        self.count_work(read);
        place
    }
}

pub(super) fn append(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    let array = list(arguments);

    context.check_growth(array)?;
    context.heap.extend_array(array, &arguments[1..2]);
    Ok(Value::Array(array))
}

pub(super) fn remove(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    let array = list(arguments);
    let length = context.heap.array(array).len();
    let index = position(context.number(arguments[1])?, length);

    if index < length {
        context.count_work(length - index - 1);
        context.heap.array_mut(array).remove(index);
    }
    Ok(Value::Array(array))
}

pub(super) fn insert(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    let array = list(arguments);
    let length = context.heap.array(array).len();
    let index = position(context.number(arguments[1])?, length);

    context.check_growth(array)?;
    context.count_work(length - index);
    context.heap.insert_item(array, index, arguments[2]);
    Ok(Value::Array(array))
}

pub(super) fn index_of(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    let place = match arguments[0].value() {
        Value::Array(array) => context.find(array, arguments[1], false),
        _ => context.find_text(arguments),
    };

    #[allow(clippy::cast_precision_loss, reason = "ninguno es tan largo")]
    Ok(Value::Number(place.map_or(-1.0, |place| place as f64)))
}

/// `UltimoIndiceDe(arreglo, valor)`
pub(super) fn last_index_of(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    let place = if let Value::Array(array) = arguments[0].value() {
        context.find_last(array, arguments[1])
    } else {
        let part = context.text_of(arguments[1]);
        let (whole, part) = context.heap.both_units(text(arguments), part);

        let (place, length) = (whole.find_last(part), whole.len());

        context.count_work(length - place.unwrap_or(0));
        place
    };

    #[allow(clippy::cast_precision_loss, reason = "ninguno es tan largo")]
    Ok(Value::Number(place.map_or(-1.0, |place| place as f64)))
}

/// El último elemento, o NULO.
pub(super) fn last(heap: &Heap, array: ArrayRef) -> Packed {
    let array = heap.array(array);

    // Antes del primero no hay nada, y más allá del final tampoco.
    array.get(array.len().wrapping_sub(1)).or_null()
}

/// Quita el último elemento y lo da. Si no hay, da NULO.
pub(super) fn take_last(heap: &mut Heap, array: ArrayRef) -> Packed {
    heap.array_mut(array).pop().or_null()
}

/// `Rellenar(arreglo, valor, cantidad)`. Si el valor es un arreglo, cada posición tiene su propia copia.
pub(super) fn fill(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    let array = list(arguments);
    let value = arguments[1].or_null();
    let count = context.amount(arguments, 2)?;

    if count > MAXIMUM_ITEMS {
        return Err(TOO_MUCH_MEMORY.to_owned());
    }
    context.count_work(count);

    let Some(row) = value.as_array() else {
        context.heap.fill_array(array, value, count);
        return Ok(Value::Array(array));
    };
    // Las copias van antes que los cambios: el arreglo puede estar dentro del valor, o ser el mismo.
    let before = context.heap.allocated();
    let mut rows = Vec::new();

    for _ in 0..count {
        rows.push(copy_whole(context, row));

        let size = context.heap.allocated() - before;

        // Con la primera se sabe lo que ocupan todas.
        if rows.len() == 1 && size.saturating_mul(count) > MAXIMUM_MEMORY {
            return Err(TOO_MUCH_MEMORY.to_owned());
        }
    }
    for (place, row) in rows.into_iter().enumerate() {
        context
            .heap
            .set_item(array, place, Value::Array(row).into());
    }
    Ok(Value::Array(array))
}

pub(super) fn contains(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    let place = match arguments[0].value() {
        Value::Array(array) => context.find(array, arguments[1], true),
        _ => context.find_text(arguments),
    };

    Ok(Value::Boolean(place.is_some()))
}

/// Ordena un arreglo: dos números, como números, y lo demás, por orden alfabético. Las posiciones sin valor van al final.
pub(super) fn sort(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    let array = list(arguments);
    let length = context.heap.array(array).len();
    let mut items: Vec<_> = context
        .heap
        .array(array)
        .entries()
        .map(|(_, item)| item)
        .collect();
    let numbers = items
        .iter()
        .filter(|item| item.as_number().is_some())
        .count();
    let mut comparisons = 0;

    if numbers == items.len() && !items.iter().any(|item| is_nan(*item)) {
        items.sort_by(|left, right| {
            comparisons += 1;
            left.as_number()
                .partial_cmp(&right.as_number())
                .expect("todos son números")
        });
    } else {
        items = sort_as_texts(context, &items, numbers > 0, &mut comparisons);
    }
    context.count_work(length + comparisons);

    context
        .heap
        .replace_array(array, Array::with_length(items, length));
    Ok(Value::Array(array))
}

fn is_nan(item: Packed) -> bool {
    item.as_number().is_some_and(f64::is_nan)
}

fn sort_as_texts(
    context: &mut Context<'_, '_>,
    items: &[Packed],
    has_numbers: bool,
    comparisons: &mut usize,
) -> Vec<Packed> {
    let keys: Vec<_> = items
        .iter()
        .map(|&item| {
            let text = context.text_of(item);

            Key::new(context.heap.units(text))
        })
        .collect();
    let mut order: Vec<_> = (0..items.len()).collect();

    if has_numbers {
        order::sort(&mut order, |&left, &right| {
            *comparisons += 1;
            match (items[left].as_number(), items[right].as_number()) {
                (Some(left), Some(right)) => (left - right)
                    .partial_cmp(&0.0)
                    .unwrap_or(std::cmp::Ordering::Equal),
                _ => keys[left].cmp(&keys[right]),
            }
        });
    } else {
        order.sort_by(|&left, &right| {
            *comparisons += 1;
            keys[left].cmp(&keys[right])
        });
    }
    order.into_iter().map(|index| items[index]).collect()
}

pub(super) fn reverse(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    let array = list(arguments);

    context.count_work(context.heap.array(array).len());
    context.heap.array_mut(array).reverse();
    Ok(Value::Array(array))
}

/// Un arreglo independiente en todos sus niveles. Lo que comparte por dentro se sigue compartiendo en la copia.
pub(super) fn copy(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    match arguments[0].value() {
        Value::Array(array) => Ok(Value::Array(copy_whole(context, array))),
        value => {
            context.count_work(context.heap.text_length(text(arguments)));
            Ok(value)
        }
    }
}

fn copy_whole(context: &mut Context<'_, '_>, array: ArrayRef) -> ArrayRef {
    let mut copies = HashMap::new();
    // Sin recursión: una lista enlazada puede tener miles de arreglos, uno dentro de otro.
    let mut pending = vec![array];
    let result = duplicate(context, array);

    copies.insert(array, result);
    while let Some(source) = pending.pop() {
        let copy = copies[&source];
        let inner: Vec<_> = context
            .heap
            .array(copy)
            .entries()
            .filter_map(|(index, item)| item.as_array().map(|array| (index, array)))
            .collect();

        for (index, array) in inner {
            let copied = *copies.entry(array).or_insert_with(|| {
                pending.push(array);
                duplicate(context, array)
            });

            context
                .heap
                .set_item(copy, index, Value::Array(copied).into());
        }
    }
    result
}

/// Otro arreglo con los mismos elementos.
fn duplicate(context: &mut Context<'_, '_>, array: ArrayRef) -> ArrayRef {
    let array = context.heap.array(array);
    let copy = array.slice(0..array.len());

    context.count_work(copy.len());
    context.heap.add_whole_array(copy)
}

pub(super) fn join(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    let items = context.items(list(arguments))?;

    context.count_work(items.len());

    let separator = if arguments[1].or_null() == Packed::NULL {
        context.heap.letter(u16::from(b','))
    } else {
        context.separator(arguments[1])
    };
    let mut result = TextBuilder::default();

    for (index, item) in items.into_iter().enumerate() {
        for text in [
            (index > 0).then_some(separator),
            Some(context.text_of(item)),
        ]
        .into_iter()
        .flatten()
        {
            let units = context.heap.units(text);

            result.push_units(units, 0..units.len());
        }
        if result.len() > MAXIMUM_LENGTH {
            return Err(TOO_LONG.to_owned());
        }
    }
    context.new_text(result.finish())
}
