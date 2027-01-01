//! Las funciones hiperbólicas y sus inversas.

use std::f64::consts::LN_2;

use super::exponential::{INVERSE_LN2, LN2_HIGH, LN2_LOW, LOGARITHM, exponential, logarithm};
use super::{high, power_of_two, with_high};

/// Desde aquí `e ^ -x` ya no cambia el resultado.
const LARGE: f64 = 22.0;

/// El mayor ángulo con un seno y un coseno hiperbólicos que caben en un número.
const LARGEST: f64 = 710.475_860_073_943_9;

/// `e ^ x - 1`, sin perder las cifras de un `x` pequeño. Se usa con `x` entre -2 y 44.
fn growth(x: f64) -> f64 {
    const Q: [f64; 5] = [
        f64::from_bits(0xbfa1_1111_1111_10f4),
        f64::from_bits(0x3f5a_01a0_19fe_5585),
        f64::from_bits(0xbf14_ce19_9eaa_dbb7),
        f64::from_bits(0x3ed0_cfca_86e6_5239),
        f64::from_bits(0xbe8a_fdb7_6e09_c32d),
    ];

    let size = high(x) & 0x7fff_ffff;

    if size < 0x3c90_0000 {
        return x;
    }

    // Deja x entre -ln2/2 y ln2/2, y apunta cuántas veces hay que doblar el resultado.
    let (turns, large, small) = if size <= 0x3fd6_2e42 {
        (0, x, 0.0)
    } else {
        let turns = if size < 0x3ff0_a2b2 {
            if x < 0.0 { -1 } else { 1 }
        } else {
            #[allow(clippy::cast_possible_truncation, reason = "es menor que 64")]
            let nearest = (INVERSE_LN2 * x + 0.5_f64.copysign(x)) as i32;

            nearest
        };

        (
            turns,
            x - f64::from(turns) * LN2_HIGH,
            f64::from(turns) * LN2_LOW,
        )
    };
    let x = large - small;
    let lost = (large - x) - small;
    let half = 0.5 * x;
    let z = x * half;
    let r = 1.0 + z * (Q[0] + z * (Q[1] + z * (Q[2] + z * (Q[3] + z * Q[4]))));
    let t = 3.0 - r * half;
    let e = z * ((r - t) / (6.0 - x * t));

    if turns == 0 {
        return x - (x * e - z);
    }

    let e = x * (e - lost) - lost - z;

    match turns {
        -1 => 0.5 * (x - e) - 0.5,
        1 if x < -0.25 => -2.0 * (e - (x + 0.5)),
        1 => 1.0 + 2.0 * (x - e),
        2..20 => (1.0 - power_of_two(-turns) - (e - x)) * power_of_two(turns),
        20..=56 => (x - (e + power_of_two(-turns)) + 1.0) * power_of_two(turns),
        _ => (1.0 - (e - x)) * power_of_two(turns) - 1.0,
    }
}

/// `ln(1 + x)`, sin perder las cifras de un `x` pequeño. Se usa con `x` positivo.
fn logarithm_after_one(x: f64) -> f64 {
    let size = high(x);
    // Lo que falta por sumar al doblar, y lo que se perdió al sumar uno.
    let (mut turns, mut lost) = (0.0, 0.0);
    let mut f = x;
    let mut is_near_one = false;

    if size >= 0x3fda_827a {
        let sum = if size < 0x4340_0000 { 1.0 + x } else { x };
        let own = high(sum) >> 20;
        let digits = high(sum) & 0x000f_ffff;

        turns = f64::from(own) - 1023.0;
        if size < 0x4340_0000 {
            lost = if own > 1023 {
                1.0 - (sum - x)
            } else {
                x - (sum - 1.0)
            } / sum;
        }
        // Deja la suma entre √2/2 y √2.
        if digits < 0x6_a09e {
            f = with_high(sum, digits | 0x3ff0_0000) - 1.0;
            is_near_one = digits == 0;
        } else {
            turns += 1.0;
            f = with_high(sum, digits | 0x3fe0_0000) - 1.0;
            is_near_one = (0x10_0000 - digits) >> 2 == 0;
        }
    }

    let half = 0.5 * f * f;

    if is_near_one {
        if f == 0.0 {
            return turns * LN2_HIGH + (lost + turns * LN2_LOW);
        }

        let r = half * (1.0 - 0.666_666_666_666_666_6 * f);

        return turns * LN2_HIGH - ((r - (turns * LN2_LOW + lost)) - f);
    }

    let s = f / (2.0 + f);
    let z = s * s;
    let r = z * LOGARITHM.iter().rev().fold(0.0, |sum, term| term + z * sum);

    if turns == 0.0 {
        f - (half - s * (half + r))
    } else {
        turns * LN2_HIGH - ((half - (s * (half + r) + (turns * LN2_LOW + lost))) - f)
    }
}

/// La mitad de `e ^ x` cuando `e ^ x` ya no cabe, pero su mitad sí.
fn half_of_huge(x: f64) -> f64 {
    let root = exponential(0.5 * x);

    0.5 * root * root
}

/// `(e ^ x - e ^ -x) / 2`
pub(crate) fn hyperbolic_sine(x: f64) -> f64 {
    let size = x.abs();

    if size < LARGE {
        if size < power_of_two(-28) {
            return x;
        }

        let t = growth(size);
        let half = 0.5_f64.copysign(x);

        return if size < 1.0 {
            half * (2.0 * t - t * t / (t + 1.0))
        } else {
            half * (t + t / (t + 1.0))
        };
    }
    if size < 709.782_226_562_5 {
        return 0.5_f64.copysign(x) * exponential(size);
    }
    if size <= LARGEST {
        return half_of_huge(size).copysign(x);
    }
    // Lo que no es un número sigue sin serlo.
    x * f64::INFINITY
}

/// `(e ^ x + e ^ -x) / 2`
pub(crate) fn hyperbolic_cosine(x: f64) -> f64 {
    let bits = high(x) & 0x7fff_ffff;
    let size = x.abs();

    if bits < 0x3fd6_2e43 {
        let t = growth(size);
        let w = 1.0 + t;

        return if bits < 0x3c80_0000 {
            w
        } else {
            1.0 + (t * t) / (w + w)
        };
    }
    if size < LARGE {
        let t = exponential(size);

        return 0.5 * t + 0.5 / t;
    }
    if bits < 0x4086_2e42 {
        return 0.5 * exponential(size);
    }
    if size <= LARGEST {
        return half_of_huge(size);
    }
    size * f64::INFINITY
}

/// El seno hiperbólico entre el coseno hiperbólico.
pub(crate) fn hyperbolic_tangent(x: f64) -> f64 {
    let size = x.abs();

    if x.is_nan() || size < power_of_two(-28) {
        return x;
    }

    let result = if size >= LARGE {
        1.0
    } else if size >= 1.0 {
        1.0 - 2.0 / (growth(2.0 * size) + 2.0)
    } else {
        let t = growth(-2.0 * size);

        -t / (t + 2.0)
    };

    result.copysign(x)
}

/// El número que tiene ese seno hiperbólico.
pub(crate) fn hyperbolic_arcsine(x: f64) -> f64 {
    let bits = high(x) & 0x7fff_ffff;
    let size = x.abs();

    if !x.is_finite() || bits < 0x3e30_0000 {
        return x;
    }

    let result = if bits > 0x41b0_0000 {
        logarithm(size) + LN_2
    } else if bits > 0x4000_0000 {
        logarithm(2.0 * size + 1.0 / ((x * x + 1.0).sqrt() + size))
    } else {
        let t = x * x;

        logarithm_after_one(size + t / (1.0 + (1.0 + t).sqrt()))
    };

    result.copysign(x)
}

/// El número positivo que tiene ese coseno hiperbólico. Sólo hay uno desde uno.
pub(crate) fn hyperbolic_arccosine(x: f64) -> f64 {
    let bits = high(x);

    if x.is_nan() || x < 1.0 {
        f64::NAN
    } else if x == 1.0 {
        0.0
    } else if x.is_infinite() {
        x
    } else if bits >= 0x41b0_0000 {
        logarithm(x) + LN_2
    } else if bits > 0x4000_0000 {
        logarithm(2.0 * x - 1.0 / (x + (x * x - 1.0).sqrt()))
    } else {
        let t = x - 1.0;

        logarithm_after_one(t + (2.0 * t + t * t).sqrt())
    }
}

/// El número que tiene esa tangente hiperbólica. Sólo hay uno entre -1 y 1.
pub(crate) fn hyperbolic_arctangent(x: f64) -> f64 {
    let size = x.abs();

    if x.is_nan() || size > 1.0 {
        return f64::NAN;
    }
    if size == 1.0 {
        return f64::INFINITY.copysign(x);
    }
    if size < power_of_two(-28) {
        return x;
    }

    let double = size + size;
    let result = if size < 0.5 {
        logarithm_after_one(double + double * size / (1.0 - size))
    } else {
        logarithm_after_one(double / (1.0 - size))
    };

    (0.5 * result).copysign(x)
}

#[cfg(test)]
mod tests {
    use super::{
        hyperbolic_arccosine, hyperbolic_arcsine, hyperbolic_arctangent, hyperbolic_cosine,
        hyperbolic_sine, hyperbolic_tangent,
    };

    #[test]
    fn the_ends_of_each_domain_are_exact() {
        let infinity = f64::INFINITY;

        assert_eq!((hyperbolic_sine(0.0), hyperbolic_cosine(0.0)), (0.0, 1.0));
        assert_eq!(hyperbolic_sine(-infinity), -infinity);
        assert_eq!(hyperbolic_cosine(-infinity), infinity);
        assert_eq!(hyperbolic_tangent(-infinity), -1.0);
        assert_eq!(hyperbolic_arcsine(-infinity), -infinity);
        assert_eq!(
            (hyperbolic_arccosine(1.0), hyperbolic_arccosine(infinity)),
            (0.0, infinity)
        );
        assert_eq!(hyperbolic_arctangent(-1.0), -infinity);
        assert!(hyperbolic_arccosine(0.5).is_nan() && hyperbolic_arctangent(1.5).is_nan());
        for function in [
            hyperbolic_sine,
            hyperbolic_cosine,
            hyperbolic_tangent,
            hyperbolic_arcsine,
            hyperbolic_arccosine,
            hyperbolic_arctangent,
        ] {
            assert!(function(f64::NAN).is_nan());
        }
    }
}
