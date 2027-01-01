//! Las funciones que calculan un número a partir de otros.

use catalog::number_text;

use super::{Answer, Context};
use crate::text::Units;
use crate::value::{Packed, Value};

/// Al entero más cercano. Uno que está justo en medio sube.
pub(super) fn round(x: f64) -> f64 {
    let floor = x.floor();
    let result = if x - floor >= 0.5 { floor + 1.0 } else { floor };

    // `-0.2` se redondea a `-0`, y dividir entre él da `-Infinity`.
    if result == 0.0 {
        result.copysign(x)
    } else {
        result
    }
}

pub(super) fn to_radians(x: f64) -> f64 {
    x * (std::f64::consts::PI / 180.0)
}

pub(super) fn to_degrees(x: f64) -> f64 {
    x * (180.0 / std::f64::consts::PI)
}

pub(super) fn minimum(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    let (left, right) = (context.number(arguments[0])?, context.number(arguments[1])?);

    Ok(Value::Number(least(left, right)))
}

pub(super) fn maximum(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    let (left, right) = (context.number(arguments[0])?, context.number(arguments[1])?);

    Ok(Value::Number(greatest(left, right)))
}

/// `Arcotangente2(y, x)`
pub(super) fn angle(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    let (y, x) = (context.number(arguments[0])?, context.number(arguments[1])?);

    Ok(Value::Number(crate::math::arctangent_2(y, x)))
}

/// Los dos argumentos, si son números.
pub(super) fn both(arguments: &[Packed]) -> Option<(f64, f64)> {
    Some((arguments[0].as_number()?, arguments[1].as_number()?))
}

/// El mayor. Si alguno no es un número, el resultado tampoco.
pub(super) fn greatest(left: f64, right: f64) -> f64 {
    -least(-left, -right)
}

/// El menor. Si alguno no es un número, el resultado tampoco.
pub(super) fn least(left: f64, right: f64) -> f64 {
    if left.is_nan() || right.is_nan() {
        f64::NAN
    } else if left < right || (left == right && left.is_sign_negative()) {
        left
    } else {
        right
    }
}

/// `Aleatorio(minimo, maximo)`. Si falta un límite, desde cero hasta uno.
pub(super) fn random(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    let number = context.outside.random.next();
    let [minimum, maximum] = [arguments[0], arguments[1]].map(|limit| limit.or_null().value());

    if minimum == Value::Null || maximum == Value::Null {
        return Ok(Value::Number(number));
    }

    let size = context.number(maximum.into())? - context.number(minimum.into())?;

    context.add(Value::Number(number * size), minimum)
}

/// `Formatear(numero, decimales)`
pub(super) fn format(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    let Some(number) = arguments[0].as_number() else {
        return Err(context.explain_kind(0, "un número", arguments[0]));
    };
    let decimals = context.integer(arguments, 1, 0, 100)?;

    context.new_text(Units::from(fixed(number, decimals).as_str()))
}

/// Un número con esa cantidad de decimales, todas sus cifras y sin exponente. Redondea su valor exacto, y uno que está justo en
/// medio sube, como con `round`.
fn fixed(number: f64, decimals: u32) -> String {
    if !number.is_finite() {
        return number_text(number);
    }

    let places = decimals as usize;
    let mut text = if is_half(number, decimals) {
        // Con una cifra más es exacto, y esa cifra es un cinco.
        let mut text = format!("{:.*}", places + 1, number.abs());

        text.pop();
        if text.ends_with('.') {
            text.pop();
        }
        if number > 0.0 { next_up(&text) } else { text }
    } else {
        format!("{:.*}", places, number.abs())
    };

    // `-0.001` con dos decimales es cero, y cero no lleva signo.
    if number < 0.0 && text.bytes().any(|digit| matches!(digit, b'1'..=b'9')) {
        text.insert(0, '-');
    }
    text
}

/// Si a un número le sobra justo media unidad de su último decimal. Una fracción binaria tiene tantos decimales como bits.
fn is_half(number: f64, decimals: u32) -> bool {
    let bits = number.to_bits();
    let exponent = bits >> 52 & 0x7ff;
    let digits = bits & 0x000f_ffff_ffff_ffff | u64::from(exponent > 0) << 52;
    // Cuántos bits tiene detrás del punto.
    let fraction = 1075_u64
        .saturating_sub(exponent.max(1))
        .saturating_sub(u64::from(digits.trailing_zeros()));

    digits > 0 && fraction == u64::from(decimals) + 1
}

/// El número escrito que le sigue en su última cifra.
fn next_up(text: &str) -> String {
    let mut digits = text.as_bytes().to_vec();

    for digit in digits.iter_mut().rev() {
        match digit {
            b'.' => {}
            b'9' => *digit = b'0',
            _ => {
                *digit += 1;
                return digits.into_iter().map(char::from).collect();
            }
        }
    }
    std::iter::once('1')
        .chain(digits.into_iter().map(char::from))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{fixed, least, round};

    #[test]
    fn decimals_are_rounded_from_the_exact_value() {
        for (number, decimals, text) in [
            (2.5, 2, "2.50"),
            (2.5, 0, "3"),
            (-2.5, 0, "-2"),
            (0.5, 0, "1"),
            (-0.5, 0, "0"),
            (0.125, 2, "0.13"),
            (-0.125, 2, "-0.12"),
            (9.5, 0, "10"),
            (99.75, 1, "99.8"),
            (-99.95, 1, "-100.0"),
            // Se guarda como algo menos.
            (1.005, 2, "1.00"),
            (1e21, 2, "1000000000000000000000.00"),
            (0.1, 20, "0.10000000000000000555"),
            (-0.001, 2, "0.00"),
            (-0.0, 1, "0.0"),
            (5e-324, 3, "0.000"),
            (f64::NAN, 2, "NaN"),
            (f64::NEG_INFINITY, 2, "-Infinity"),
        ] {
            assert_eq!(fixed(number, decimals), text, "{number} {decimals}");
        }
    }

    #[test]
    fn a_half_is_rounded_up() {
        for (number, expected) in [
            (0.5, 1.0),
            (1.5, 2.0),
            (2.5, 3.0),
            (-2.5, -2.0),
            (0.499_999_999_999_999_94, 0.0),
            (4_503_599_627_370_497.0, 4_503_599_627_370_497.0),
            (f64::INFINITY, f64::INFINITY),
        ] {
            assert_eq!(round(number), expected, "{number}");
        }
        assert!(round(-0.2).is_sign_negative() && round(f64::NAN).is_nan());
    }

    #[test]
    fn the_least_of_something_that_is_not_a_number_is_not_one() {
        assert_eq!(least(1.0, -1.0), -1.0);
        assert!(least(0.0, -0.0).is_sign_negative() && least(-0.0, 0.0).is_sign_negative());
        assert!(least(f64::NAN, 1.0).is_nan() && least(1.0, f64::NAN).is_nan());
    }
}
