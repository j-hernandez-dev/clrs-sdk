//! Las funciones que calculan un número a partir de otros.

use super::{Answer, Context};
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

#[cfg(test)]
mod tests {
    use super::{least, round};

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
