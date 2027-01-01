//! Las funciones que miran de qué clase es un valor o lo convierten en otro.

use catalog::values::explain_argument;
use catalog::{find_function, is_space, number_text};

use super::arrays::MAXIMUM_ITEMS;
use super::{Answer, Context, text};
use crate::array::Array;
use crate::machine::TOO_MUCH_MEMORY;
use crate::text::Units;
use crate::value::{Packed, Value};

/// El mayor código de un carácter.
const LAST_CODE: u32 = 0x10_ffff;

/// `TipoDe(valor)`
pub(super) fn kind_of(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    context.new_text(Units::from(arguments[0].value().kind().word()))
}

/// Si es un número sin decimales.
pub(super) fn is_whole(value: Packed) -> bool {
    value
        .as_number()
        .is_some_and(|number| number.is_finite() && number.fract() == 0.0)
}

/// Si es un número y no es infinito.
pub(super) fn is_finite(value: Packed) -> bool {
    value.as_number().is_some_and(f64::is_finite)
}

/// `CodigoDeCaracter(caracter)`
pub(super) fn code_of(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    let codes: Vec<_> = context
        .heap
        .units(text(arguments))
        .codes()
        .take(2)
        .collect();
    let found = match codes[..] {
        [code] => return Ok(Value::Number(code.into())),
        [] => "es una cadena vacía",
        _ => "es una cadena con varios",
    };

    Err(context.explain(0, "un solo carácter", found))
}

/// `CaracterDeCodigo(codigo)`
pub(super) fn character_of(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    let code = context.integer(arguments, 0, 0, LAST_CODE)?;

    context.new_text(Units::from_code(code))
}

/// `ACadenaEnBase(numero, base)`
pub(super) fn to_base(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    let Some(number) = arguments[0].as_number().filter(|_| is_whole(arguments[0])) else {
        return Err(context.explain_kind(0, "un número entero", arguments[0]));
    };
    let base = context.integer(arguments, 1, 2, 36)?;
    let mut written: Vec<_> = Whole::new(number.abs())
        .digits(base)
        .map(|digit| char::from_digit(digit, base).expect("es menor que la base"))
        .map(|digit| digit.to_ascii_uppercase())
        .collect();

    if written.is_empty() {
        written.push('0');
    }
    if number < 0.0 {
        written.push('-');
    }

    let written: String = written.into_iter().rev().collect();

    context.new_text(Units::from(written.as_str()))
}

/// `LeerEnteroEnBase(texto, base)`. Lo que no es un entero en esa base no es un número.
pub(super) fn from_base(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    let base = context.integer(arguments, 1, 2, 36)?;
    let written = context.written(text(arguments));

    context.count_work(context.heap.text_length(text(arguments)));
    Ok(Value::Number(
        read_whole(&written, base).unwrap_or(f64::NAN),
    ))
}

fn read_whole(text: &str, base: u32) -> Option<f64> {
    let text = text.trim_matches(is_space);
    let (is_negative, digits) = match text.strip_prefix('-') {
        Some(digits) => (true, digits),
        None => (false, text.strip_prefix('+').unwrap_or(text)),
    };

    if digits.is_empty() || !digits.chars().all(|digit| digit.is_digit(base)) {
        return None;
    }

    // En la base más pequeña, un número tiene como mucho 1024 cifras.
    let digits = digits.trim_start_matches('0');
    let size = if digits.len() > 1024 {
        f64::INFINITY
    } else {
        digits
            .chars()
            .filter_map(|digit| digit.to_digit(base))
            .fold(Whole::default(), |whole, digit| whole.push(base, digit))
            .to_number()
    };

    Some(if is_negative { -size } else { size })
}

/// Un entero de cualquier tamaño, con todas sus cifras: 32 bits en cada parte, y primero las que menos valen.
#[derive(Default)]
struct Whole(Vec<u32>);

impl Whole {
    /// El de un número sin decimales ni signo.
    fn new(number: f64) -> Self {
        let bits = number.to_bits();
        let mantissa = bits & 0x000f_ffff_ffff_ffff | 0x0010_0000_0000_0000;
        let exponent = bits >> 52;

        if exponent < 1023 {
            return Self::default();
        }
        if exponent < 1075 {
            return Self(split(u128::from(mantissa >> (1075 - exponent))));
        }

        let places = exponent - 1075;
        let mut parts = vec![0; usize::try_from(places / 32).expect("son menos de 32")];

        parts.extend(split(u128::from(mantissa) << (places % 32)));
        Self(parts)
    }

    /// Sus cifras en una base. Primero, la última.
    fn digits(mut self, base: u32) -> impl Iterator<Item = u32> {
        std::iter::from_fn(move || {
            while self.0.last() == Some(&0) {
                self.0.pop();
            }
            if self.0.is_empty() {
                return None;
            }

            let mut rest = 0;

            for part in self.0.iter_mut().rev() {
                let whole = rest << 32 | u64::from(*part);

                *part = low(whole / u64::from(base));
                rest = whole % u64::from(base);
            }
            Some(low(rest))
        })
    }

    /// Con otra cifra al final.
    fn push(mut self, base: u32, digit: u32) -> Self {
        let mut carry = u64::from(digit);

        for part in &mut self.0 {
            let whole = u64::from(*part) * u64::from(base) + carry;

            *part = low(whole);
            carry = whole >> 32;
        }
        if carry > 0 {
            self.0.push(low(carry));
        }
        self
    }

    /// El número más cercano. Entre dos igual de cercanos, el par.
    fn to_number(&self) -> f64 {
        // Los 96 bits que más valen, y si después de ellos hay algo.
        let first = self.0.len().saturating_sub(3);
        let top = self.0[first..]
            .iter()
            .rev()
            .fold(0_u128, |top, &part| top << 32 | u128::from(part));
        let has_more = self.0[..first].iter().any(|&part| part > 0);

        #[allow(clippy::cast_precision_loss, reason = "se redondea al más cercano")]
        let number = (top | u128::from(has_more)) as f64;

        (0..first).fold(number, |number, _| number * 4_294_967_296.0)
    }
}

/// Los 32 bits que menos valen.
#[allow(clippy::cast_possible_truncation, reason = "son los 32 bits bajos")]
const fn low(whole: u64) -> u32 {
    whole as u32
}

/// Las partes de un número que cabe en tres.
fn split(whole: u128) -> Vec<u32> {
    #[allow(clippy::cast_possible_truncation, reason = "cada parte son 32 bits")]
    let parts = [whole as u32, (whole >> 32) as u32, (whole >> 64) as u32];

    parts.to_vec()
}

/// `CodificarUTF8(cadena)`
pub(super) fn to_bytes(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    let written = context.written(text(arguments));

    context.count_work(context.heap.text_length(text(arguments)));
    context.new_byte_array(written.as_bytes())
}

/// `DecodificarUTF8(bytes)`
pub(super) fn from_bytes(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    let bytes = context.bytes(arguments, 0)?;

    context.new_text(Units::from(&*String::from_utf8_lossy(&bytes)))
}

impl Context<'_, '_> {
    /// Un argumento que tiene que ser un entero entre dos límites.
    pub(super) fn integer(
        &self,
        arguments: &[Packed],
        index: usize,
        minimum: u32,
        maximum: u32,
    ) -> Result<u32, String> {
        let number = arguments[index].as_number().filter(|number| {
            number.fract() == 0.0 && (f64::from(minimum)..=f64::from(maximum)).contains(number)
        });

        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "está entre dos enteros de 32 bits"
        )]
        number.map(|number| number as u32).ok_or_else(|| {
            let expected = format!("un entero de {minimum} a {maximum}");

            self.explain(
                index,
                &expected,
                &format!("es {}", describe(arguments[index])),
            )
        })
    }

    /// Un arreglo con esos bytes.
    pub(super) fn new_byte_array(&mut self, bytes: &[u8]) -> Answer {
        if bytes.len() > MAXIMUM_ITEMS {
            return Err(TOO_MUCH_MEMORY.to_owned());
        }

        let items = bytes.iter().map(|&byte| Packed::number(byte.into()));

        Ok(Value::Array(self.heap.add_array(items.collect())))
    }

    /// Un argumento que tiene que ser un arreglo de bytes.
    pub(super) fn bytes(&mut self, arguments: &[Packed], index: usize) -> Result<Vec<u8>, String> {
        const EXPECTED: &str = "un arreglo con enteros de 0 a 255";

        let Some(array) = arguments[index].as_array() else {
            return Err(self.explain_kind(index, EXPECTED, arguments[index]));
        };
        let array = self.heap.array(array);
        let bytes = read_bytes(array);
        let length = array.len();

        self.count_work(length);
        bytes.map_err(|(place, item)| {
            self.explain(
                index,
                EXPECTED,
                &format!("en la posición {place} hay {}", describe(item)),
            )
        })
    }

    /// Un argumento que es una cantidad o un ancho: un entero desde cero.
    pub(super) fn amount(&self, arguments: &[Packed], index: usize) -> Result<usize, String> {
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "no es negativo, y uno enorme se queda en el mayor"
        )]
        arguments[index]
            .as_number()
            .filter(|number| number.fract() == 0.0 && *number >= 0.0)
            .map(|number| number as usize)
            .ok_or_else(|| self.explain_kind(index, "un entero desde cero", arguments[index]))
    }

    /// Por qué no sirve el valor de un argumento.
    pub(super) fn explain_kind(&self, index: usize, expected: &str, value: Packed) -> String {
        self.explain(index, expected, &format!("es {}", describe(value)))
    }

    /// Por qué un argumento no sirve.
    pub(super) fn explain(&self, index: usize, expected: &str, found: &str) -> String {
        let parameter = find_function(self.function)
            .and_then(|function| function.parameters.get(index))
            .map_or("", |parameter| parameter.name);

        explain_argument(self.function, parameter, expected, found)
    }
}

/// Los bytes de un arreglo, o dónde está lo primero que no es uno.
fn read_bytes(array: &Array) -> Result<Vec<u8>, (usize, Packed)> {
    (0..array.len())
        .map(|place| {
            let item = array.get(place);

            #[allow(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "cabe en un byte"
            )]
            item.as_number()
                .filter(|number| number.fract() == 0.0 && (0.0..=255.0).contains(number))
                .map(|byte| byte as u8)
                .ok_or((place, item))
        })
        .collect()
}

/// Un valor en un mensaje: el número, si lo es, y si no, su clase.
pub(crate) fn describe(value: Packed) -> String {
    value
        .as_number()
        .map_or_else(|| value.value().kind().describe().to_owned(), number_text)
}

#[cfg(test)]
mod tests {
    use super::{Whole, read_whole};

    #[test]
    fn a_whole_number_keeps_every_digit() {
        for number in [
            1.0,
            255.0,
            4_294_967_296.0,
            9_007_199_254_740_993.0,
            1e21,
            1.234_567_89e100,
            f64::MAX,
        ] {
            for base in [2, 7, 10, 16, 36] {
                let mut digits: Vec<_> = Whole::new(number).digits(base).collect();

                digits.reverse();

                let text: String = digits
                    .iter()
                    .map(|&digit| char::from_digit(digit, base).unwrap())
                    .collect();

                assert_eq!(
                    read_whole(&text, base),
                    Some(number),
                    "{number} en base {base}"
                );
            }
        }
        assert_eq!(Whole::new(0.0).digits(10).count(), 0);
        assert_eq!(Whole::new(1e21).digits(10).count(), 22);
    }

    #[test]
    fn a_decimal_is_read_as_any_other_number() {
        // Los que están justo entre dos y los que se pasan por muy poco.
        for text in [
            "9007199254740993",
            "9007199254740995",
            "9007199254740992999999999999999",
            "36893488147419103232",
            "36893488147419107329",
            "123456789012345678901234567890123456789012345678901234567890",
            "179769313486231570814527423731704356798070567525844996598917476803157260780028538760589558632766878171540458953514382464234321326889464182768467546703537516986049910576551282076245490090389328944075868508455133942304583236903222948165808559332123347747",
        ] {
            assert_eq!(read_whole(text, 10), text.parse().ok(), "{text}");
        }
    }

    #[test]
    fn what_is_not_whole_is_not_read() {
        for (text, base, number) in [
            ("ff", 16, 255.0),
            (" -FF\n", 16, -255.0),
            ("+101", 2, 5.0),
            ("0000", 10, 0.0),
            ("z", 36, 35.0),
        ] {
            assert_eq!(read_whole(text, base), Some(number), "{text}");
        }
        for text in ["", " ", "-", "2", "1 0", "0b1", "1.0", "--1", "١"] {
            assert_eq!(read_whole(text, 2), None, "{text}");
        }
        assert_eq!(read_whole(&"1".repeat(1025), 2), Some(f64::INFINITY));
        assert_eq!(read_whole(&("0".repeat(5000) + "1"), 2), Some(1.0));
    }
}
