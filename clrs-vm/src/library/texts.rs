//! Las funciones que trabajan con cadenas. Una posición es una unidad de UTF-16.

use catalog::{is_space, read_number};

use super::{Answer, Context, TOO_LONG, position, text};
use crate::collation::Key;
use crate::heap::Heap;
use crate::text::{MAXIMUM_LENGTH, TextBuilder, Units};
use crate::value::{Packed, TextRef, Value};

/// `CaracterEn` con una posición que existe y una letra que ya está en el almacén.
pub(super) fn known_character_at(heap: &mut Heap, arguments: &[Packed]) -> Option<Packed> {
    let (Value::Text(text), Some(place)) = (arguments[0].value(), arguments[1].as_number()) else {
        return None;
    };

    if place < 0.0 {
        return None;
    }

    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "no es negativo"
    )]
    let unit = heap.units(text).at(place as usize)?;

    heap.known_letter(unit)
        .map(|letter| Value::Text(letter).into())
}

pub(super) fn character_at(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    let place = context.number(arguments[1])?.trunc();
    // Lo que no es un número cuenta como cero.
    let place = if place.is_nan() { 0.0 } else { place };

    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "sólo se convierte uno que no es negativo"
    )]
    let unit = (place >= 0.0)
        .then(|| context.heap.units(text(arguments)).at(place as usize))
        .flatten();

    Ok(Value::Text(match unit {
        Some(unit) => context.heap.letter(unit),
        None => context.heap.add_text(Units::from("")),
    }))
}

/// `Subcadena(cadena, inicio, fin)`. También da una parte de un arreglo.
pub(super) fn part(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    let length = match arguments[0].value() {
        Value::Array(array) => context.heap.array(array).len(),
        _ => context.heap.text_length(text(arguments)),
    };
    let mut place = |limit: Packed, missing| -> Result<usize, String> {
        Ok(if limit.or_null() == Packed::NULL {
            missing
        } else {
            position(context.number(limit)?, length)
        })
    };
    let (start, end) = (place(arguments[1], 0)?, place(arguments[2], length)?);
    let end = end.max(start);

    if let Value::Array(array) = arguments[0].value() {
        let part = context.heap.array(array).slice(start..end);

        context.count_work(end - start);
        return Ok(Value::Array(context.heap.add_whole_array(part)));
    }

    let part = context.heap.units(text(arguments)).slice(start..end);

    context.count_work(end - start);
    context.new_text(part)
}

pub(super) fn to_uppercase(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    let text = change_case(context.heap.units(text(arguments)), |text| {
        text.to_uppercase()
    });

    count_whole(context, arguments);
    context.new_text(text)
}

pub(super) fn to_lowercase(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    let text = lowercase(context.heap.units(text(arguments)));

    count_whole(context, arguments);
    context.new_text(text)
}

/// Anota que una función recorre todo su texto.
fn count_whole(context: &mut Context<'_, '_>, arguments: &[Packed]) {
    context.count_work(context.heap.text_length(text(arguments)));
}

/// Un texto en minúsculas.
pub(crate) fn lowercase(text: &Units) -> Units {
    change_case(text, |text| text.to_lowercase())
}

fn change_case(text: &Units, change: fn(&str) -> String) -> Units {
    let mut result = TextBuilder::default();
    let mut run = String::new();

    // La mitad de un emoji no es una letra: se queda como está.
    for character in char::decode_utf16(text.iter()) {
        match character {
            Ok(character) => run.push(character),
            Err(half) => {
                result.push_str(&change(&run));
                result.push(half.unpaired_surrogate());
                run.clear();
            }
        }
    }
    result.push_str(&change(&run));
    result.finish()
}

pub(super) fn trim(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    let text = trimmed(context.heap.units(text(arguments)));

    count_whole(context, arguments);
    context.new_text(text)
}

pub(super) fn trim_start(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    let units = context.heap.units(text(arguments));
    let text = units.slice(written(units).0..units.len());

    count_whole(context, arguments);
    context.new_text(text)
}

pub(super) fn trim_end(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    let units = context.heap.units(text(arguments));
    let text = units.slice(0..written(units).1);

    count_whole(context, arguments);
    context.new_text(text)
}

/// Un texto sin los espacios de sus extremos.
pub(crate) fn trimmed(units: &Units) -> Units {
    let (start, end) = written(units);

    units.slice(start.min(end)..end)
}

/// Dónde empieza y dónde termina lo que no son espacios. Si sólo hay espacios, empieza al final y termina al principio: así, al quitar
/// los de un solo lado se van todos.
fn written(units: &Units) -> (usize, usize) {
    let is_blank = |unit: u16| char::from_u32(u32::from(unit)).is_some_and(is_space);
    let start = units.iter().take_while(|&unit| is_blank(unit)).count();
    let end = (start..units.len())
        .rev()
        .find(|&index| units.at(index).is_some_and(|unit| !is_blank(unit)))
        .map_or(0, |last| last + 1);

    (start, end)
}

pub(super) fn replace(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    let (old, new) = (context.text_of(arguments[1]), context.text_of(arguments[2]));
    let whole = text(arguments);

    count_whole(context, arguments);

    let places = places(context, whole, old);
    let (old_length, new_length) = (context.heap.text_length(old), context.heap.text_length(new));
    let length = context.heap.text_length(whole);

    if length - places.len() * old_length + places.len() * new_length > MAXIMUM_LENGTH {
        return Err(TOO_LONG.to_owned());
    }

    let (whole, new) = context.heap.both_units(whole, new);
    let mut result = TextBuilder::default();
    let mut last = 0;

    for place in places {
        result.push_units(whole, last..place);
        result.push_units(new, 0..new_length);
        last = place + old_length;
    }
    result.push_units(whole, last..length);
    context.new_text(result.finish())
}

/// `ReemplazarPrimero(cadena, viejo, nuevo)`
pub(super) fn replace_first(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    let (old, new) = (context.text_of(arguments[1]), context.text_of(arguments[2]));
    let whole = text(arguments);
    let old_length = context.heap.text_length(old);

    count_whole(context, arguments);

    let (units, old) = context.heap.both_units(whole, old);
    let Some(place) = units.find(old, 0) else {
        return Ok(arguments[0].value());
    };
    let (whole, new) = context.heap.both_units(whole, new);
    let mut result = TextBuilder::default();

    result.push_units(whole, 0..place);
    result.push_units(new, 0..new.len());
    result.push_units(whole, place + old_length..whole.len());
    context.new_text(result.finish())
}

/// Dónde está un texto dentro de otro, sin que una vez se monte en la siguiente. Uno vacío está entre cada dos unidades.
fn places(context: &mut Context<'_, '_>, whole: TextRef, part: TextRef) -> Vec<usize> {
    let (whole, part) = context.heap.both_units(whole, part);

    if part.len() == 0 {
        return (0..=whole.len()).collect();
    }
    std::iter::successors(whole.find(part, 0), |place| {
        whole.find(part, place + part.len())
    })
    .collect()
}

pub(super) fn split(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    let whole = text(arguments);

    count_whole(context, arguments);
    if arguments[1].or_null() == Packed::NULL {
        let array = context.heap.add_array(vec![arguments[0]]);

        return Ok(Value::Array(array));
    }

    let separator = context.separator(arguments[1]);
    let width = context.heap.text_length(separator);
    let length = context.heap.text_length(whole);
    let mut parts = Vec::new();

    if width == 0 {
        for index in 0..length {
            let unit = context.heap.units(whole).at(index).expect("está dentro");

            parts.push(Value::Text(context.heap.letter(unit)).into());
        }
    } else {
        let mut last = 0;

        for place in places(context, whole, separator)
            .into_iter()
            .chain([length])
        {
            let part = context.heap.units(whole).slice(last..place);

            parts.push(Value::Text(context.heap.add_text(part)).into());
            last = place + width;
        }
    }
    Ok(Value::Array(context.heap.add_array(parts)))
}

/// `Lineas(cadena)`. El salto de Windows son dos unidades, y el que termina el texto no empieza otra línea.
pub(super) fn lines(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    const RETURN: u16 = 13;
    const NEW_LINE: u16 = 10;

    count_whole(context, arguments);

    let whole = context.heap.units(text(arguments));
    let mut lines = Vec::new();
    let mut start = 0;

    for (place, unit) in whole.iter().enumerate() {
        if unit == NEW_LINE {
            let has_return = place > start && whole.at(place - 1) == Some(RETURN);

            lines.push(whole.slice(start..place - usize::from(has_return)));
            start = place + 1;
        }
    }
    if start < whole.len() {
        lines.push(whole.slice(start..whole.len()));
    }

    let lines = lines
        .into_iter()
        .map(|line| Value::Text(context.heap.add_text(line)).into())
        .collect();

    Ok(Value::Array(context.heap.add_array(lines)))
}

/// `Comparar(a, b)`, con el orden de `Ordenar`.
pub(super) fn compare(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    let Value::Text(other) = arguments[1].value() else {
        return Err(context.explain_kind(1, "una cadena", arguments[1]));
    };
    let own = text(arguments);

    count_whole(context, arguments);
    context.count_work(context.heap.text_length(other));

    let (own, other) = context.heap.both_units(own, other);

    Ok(Value::Number(f64::from(
        Key::new(own).cmp(&Key::new(other)) as i8,
    )))
}

/// `Repetir(cadena, veces)`
pub(super) fn repeat(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    let times = context.amount(arguments, 1)?;
    let whole = text(arguments);
    let length = context.heap.text_length(whole);

    if length == 0 {
        return Ok(arguments[0].value());
    }

    let length = fitting(length.checked_mul(times))?;

    context.count_work(length);

    let result = repeated(context.heap.units(whole), length);

    context.new_text(result)
}

pub(super) fn pad_start(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    pad(context, arguments, true)
}

pub(super) fn pad_end(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    pad(context, arguments, false)
}

/// Añade el relleno a un lado hasta llegar al ancho.
fn pad(context: &mut Context<'_, '_>, arguments: &[Packed], is_before: bool) -> Answer {
    let width = context.amount(arguments, 1)?;
    let filling = context.text_of(arguments[2]);
    let whole = text(arguments);
    let length = context.heap.text_length(whole);

    if context.heap.text_length(filling) == 0 {
        return Err(context.explain(2, "una cadena con algún carácter", "es una cadena vacía"));
    }
    if width <= length {
        context.count_work(length);
        return Ok(arguments[0].value());
    }

    let missing = fitting(Some(width))? - length;

    context.count_work(width);

    let filling = repeated(context.heap.units(filling), missing);
    let whole = context.heap.units(whole);
    let mut result = TextBuilder::default();

    if is_before {
        result.push_units(&filling, 0..missing);
    }
    result.push_units(whole, 0..length);
    if !is_before {
        result.push_units(&filling, 0..missing);
    }
    context.new_text(result.finish())
}

/// Un texto varias veces seguidas, cortado en esa longitud.
fn repeated(units: &Units, length: usize) -> Units {
    let mut result = TextBuilder::default();

    while result.len() < length {
        let missing = length - result.len();

        result.push_units(units, 0..units.len().min(missing));
    }
    result.finish()
}

/// La longitud de un texto, si puede haber uno tan largo.
fn fitting(length: Option<usize>) -> Result<usize, String> {
    length
        .filter(|&length| length <= MAXIMUM_LENGTH)
        .ok_or_else(|| TOO_LONG.to_owned())
}

pub(super) fn is_numeric(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    Ok(Value::Boolean(match arguments[0].value() {
        Value::Number(number) => !number.is_nan(),
        Value::Text(text) => {
            let content = context.written(text);

            count_whole(context, arguments);
            !content.trim_matches(is_space).is_empty()
                && read_number(&content).is_some_and(|number| !number.is_nan())
        }
        _ => false,
    }))
}

pub(super) fn starts_with(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    let part = context.text_of(arguments[1]);

    context.count_work(context.heap.text_length(part));

    let (whole, part) = context.heap.both_units(text(arguments), part);

    Ok(Value::Boolean(whole.has_at(part, 0)))
}

pub(super) fn ends_with(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    let part = context.text_of(arguments[1]);

    context.count_work(context.heap.text_length(part));

    let (whole, part) = context.heap.both_units(text(arguments), part);

    Ok(Value::Boolean(
        whole
            .len()
            .checked_sub(part.len())
            .is_some_and(|start| whole.has_at(part, start)),
    ))
}

#[cfg(test)]
mod tests {
    use super::written;
    use crate::text::Units;

    #[test]
    fn a_text_with_only_spaces_has_nothing_written() {
        for (text, expected) in [
            ("  a b ", (2, 5)),
            ("ab", (0, 2)),
            (" \n\t", (3, 0)),
            ("", (0, 0)),
        ] {
            assert_eq!(written(&Units::from(text)), expected, "{text:?}");
        }
    }
}
