//! Arcoseno, arcocoseno y arcotangente.

use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};

use super::{high, without_low};

/// Lo que le falta a π/2 para ser exacto.
const HALF_PI_LOW: f64 = f64::from_bits(0x3c91_a626_3314_5c07);

/// La parte que se corrige de `asin(x) = x + x * r`, para `t = x * x`.
fn ratio(t: f64) -> f64 {
    const P: [f64; 6] = [
        f64::from_bits(0x3fc5_5555_5555_5555),
        f64::from_bits(0xbfd4_d612_03eb_6f7d),
        f64::from_bits(0x3fc9_c155_0e88_4455),
        f64::from_bits(0xbfa4_8228_b568_8f3b),
        f64::from_bits(0x3f49_efe0_7501_b288),
        f64::from_bits(0x3f02_3de1_0dfd_f709),
    ];
    const Q: [f64; 4] = [
        f64::from_bits(0xc003_3a27_1c8a_2d4b),
        f64::from_bits(0x4000_2ae5_9c59_8ac8),
        f64::from_bits(0xbfe6_066c_1b8d_0159),
        f64::from_bits(0x3fb3_b8c5_b12e_9282),
    ];

    let p = t * (P[0] + t * (P[1] + t * (P[2] + t * (P[3] + t * (P[4] + t * P[5])))));
    let q = 1.0 + t * (Q[0] + t * (Q[1] + t * (Q[2] + t * Q[3])));

    p / q
}

/// El ángulo que tiene ese seno, en radianes.
pub(crate) fn arcsine(x: f64) -> f64 {
    let size = high(x) & 0x7fff_ffff;

    if x.abs() == 1.0 {
        return x * FRAC_PI_2 + x * HALF_PI_LOW;
    }
    if x.is_nan() || x.abs() > 1.0 {
        return f64::NAN;
    }
    if size < 0x3e40_0000 {
        return x;
    }
    if size < 0x3fe0_0000 {
        return x + x * ratio(x * x);
    }

    let t = (1.0 - x.abs()) * 0.5;
    let r = ratio(t);
    let s = t.sqrt();
    let angle = if size >= 0x3fef_3333 {
        FRAC_PI_2 - (2.0 * (s + s * r) - HALF_PI_LOW)
    } else {
        let w = without_low(s);
        let c = (t - w * w) / (s + w);
        let p = 2.0 * s * r - (HALF_PI_LOW - 2.0 * c);
        let q = FRAC_PI_4 - 2.0 * w;

        FRAC_PI_4 - (p - q)
    };

    if x > 0.0 { angle } else { -angle }
}

/// El ángulo que tiene ese coseno, en radianes.
pub(crate) fn arccosine(x: f64) -> f64 {
    let size = high(x) & 0x7fff_ffff;

    if x == 1.0 {
        return 0.0;
    }
    if x == -1.0 {
        return PI + 2.0 * HALF_PI_LOW;
    }
    if x.is_nan() || x.abs() > 1.0 {
        return f64::NAN;
    }
    if size < 0x3fe0_0000 {
        if size <= 0x3c60_0000 {
            return FRAC_PI_2 + HALF_PI_LOW;
        }
        return FRAC_PI_2 - (x - (HALF_PI_LOW - x * ratio(x * x)));
    }

    let z = (1.0 - x.abs()) * 0.5;
    let s = z.sqrt();
    let r = ratio(z);

    if x < 0.0 {
        let w = r * s - HALF_PI_LOW;

        return PI - 2.0 * (s + w);
    }

    let large = without_low(s);
    let c = (z - large * large) / (s + large);

    2.0 * (large + (r * s + c))
}

/// El ángulo entre -π/2 y π/2 que tiene esa tangente, en radianes.
pub(crate) fn arctangent(x: f64) -> f64 {
    /// Los ángulos de 1/2, 1, 3/2 e infinito, y lo que les falta para ser exactos.
    const ANGLES: [(f64, f64); 4] = [
        (
            f64::from_bits(0x3fdd_ac67_0561_bb4f),
            f64::from_bits(0x3c7a_2b7f_222f_65e2),
        ),
        (FRAC_PI_4, f64::from_bits(0x3c81_a626_3314_5c07)),
        (
            f64::from_bits(0x3fef_730b_d281_f69b),
            f64::from_bits(0x3c70_0788_7af0_cbbd),
        ),
        (FRAC_PI_2, HALF_PI_LOW),
    ];
    const T: [f64; 11] = [
        f64::from_bits(0x3fd5_5555_5555_550d),
        f64::from_bits(0xbfc9_9999_9998_ebc4),
        f64::from_bits(0x3fc2_4924_9200_83ff),
        f64::from_bits(0xbfbc_71c6_fe23_1671),
        f64::from_bits(0x3fb7_45cd_c54c_206e),
        f64::from_bits(0xbfb3_b0f2_af74_9a6d),
        f64::from_bits(0x3fb1_0d66_a0d0_3d51),
        f64::from_bits(0xbfad_de2d_52de_fd9a),
        f64::from_bits(0x3fa9_7b4b_2476_0deb),
        f64::from_bits(0xbfa2_b444_2c6a_6c2f),
        f64::from_bits(0x3f90_ad3a_e322_da11),
    ];

    let bits = high(x) & 0x7fff_ffff;
    let size = x.abs();

    if x.is_nan() || bits < 0x3e40_0000 {
        return x;
    }
    if bits >= 0x4410_0000 {
        return (FRAC_PI_2 + HALF_PI_LOW).copysign(x);
    }

    // Lo que falta desde el ángulo conocido más cercano.
    let (near, rest) = match bits {
        ..0x3fdc_0000 => (None, x),
        0x3fdc_0000..0x3fe6_0000 => (Some(0), (2.0 * size - 1.0) / (2.0 + size)),
        0x3fe6_0000..0x3ff3_0000 => (Some(1), (size - 1.0) / (size + 1.0)),
        0x3ff3_0000..0x4003_8000 => (Some(2), (size - 1.5) / (1.0 + 1.5 * size)),
        _ => (Some(3), -1.0 / size),
    };
    let z = rest * rest;
    let w = z * z;
    let even = z * (T[0] + w * (T[2] + w * (T[4] + w * (T[6] + w * (T[8] + w * T[10])))));
    let odd = w * (T[1] + w * (T[3] + w * (T[5] + w * (T[7] + w * T[9]))));

    match near {
        None => rest - rest * (even + odd),
        Some(near) => {
            let (angle, low) = ANGLES[near];

            (angle - ((rest * (even + odd) - low) - rest)).copysign(x)
        }
    }
}

/// El ángulo entre -π y π del punto `(x, y)`, en radianes.
pub(crate) fn arctangent_2(y: f64, x: f64) -> f64 {
    const PI_LOW: f64 = 2.0 * HALF_PI_LOW;

    if x.is_nan() || y.is_nan() {
        return f64::NAN;
    }
    if x == 1.0 {
        return arctangent(y);
    }
    if y == 0.0 {
        return if x.is_sign_negative() {
            PI.copysign(y)
        } else {
            y
        };
    }
    if x == 0.0 {
        return FRAC_PI_2.copysign(y);
    }
    if x.is_infinite() {
        let angle = match (y.is_infinite(), x > 0.0) {
            (true, true) => FRAC_PI_4,
            (true, false) => 3.0 * FRAC_PI_4,
            (false, true) => 0.0,
            (false, false) => PI,
        };

        return angle.copysign(y);
    }
    if y.is_infinite() {
        return FRAC_PI_2.copysign(y);
    }

    // Cuántas veces hay que doblar `x` para llegar a `y`.
    #[allow(clippy::cast_possible_wrap, reason = "son de 31 bits")]
    let distance = ((high(y) & 0x7fff_ffff) as i32 - (high(x) & 0x7fff_ffff) as i32) >> 20;
    let is_left = x < 0.0;

    if distance > 60 {
        return (FRAC_PI_2 + 0.5 * PI_LOW).copysign(y);
    }

    let angle = if is_left && distance < -60 {
        0.0
    } else {
        arctangent((y / x).abs())
    };

    match (is_left, y > 0.0) {
        (false, true) => angle,
        (false, false) => -angle,
        (true, true) => PI - (angle - PI_LOW),
        (true, false) => (angle - PI_LOW) - PI,
    }
}

#[cfg(test)]
mod tests {
    use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};

    use super::{arccosine, arcsine, arctangent, arctangent_2};

    #[test]
    fn known_angles_are_exact() {
        assert_eq!((arcsine(1.0), arcsine(-1.0)), (FRAC_PI_2, -FRAC_PI_2));
        assert_eq!((arccosine(1.0), arccosine(-1.0)), (0.0, PI));
        assert_eq!((arcsine(0.0), arccosine(0.0)), (0.0, FRAC_PI_2));
        assert!(arcsine(1.5).is_nan() && arccosine(-1.5).is_nan());
        assert!(arcsine(f64::NAN).is_nan() && arccosine(f64::NAN).is_nan());
        assert_eq!((arctangent(1.0), arctangent(0.0)), (FRAC_PI_4, 0.0));
        assert_eq!(arctangent(f64::NEG_INFINITY), -FRAC_PI_2);
        assert!(arctangent(f64::NAN).is_nan());
    }

    #[test]
    fn the_angle_of_a_point_knows_its_quadrant() {
        let infinity = f64::INFINITY;

        for (y, x, angle) in [
            (1.0, 1.0, FRAC_PI_4),
            (1.0, -1.0, 3.0 * FRAC_PI_4),
            (-1.0, -1.0, -3.0 * FRAC_PI_4),
            (-1.0, 1.0, -FRAC_PI_4),
            (0.0, 5.0, 0.0),
            (0.0, -5.0, PI),
            (-0.0, -5.0, -PI),
            (0.0, 0.0, 0.0),
            (0.0, -0.0, PI),
            (5.0, 0.0, FRAC_PI_2),
            (-5.0, 0.0, -FRAC_PI_2),
            (infinity, infinity, FRAC_PI_4),
            (-infinity, -infinity, -3.0 * FRAC_PI_4),
            (infinity, 5.0, FRAC_PI_2),
            (5.0, infinity, 0.0),
            (5.0, -infinity, PI),
            (1e300, 1e-300, FRAC_PI_2),
            (1e-300, -1e300, PI),
        ] {
            assert_eq!(arctangent_2(y, x), angle, "({x}, {y})");
        }
        assert!(arctangent_2(f64::NAN, 1.0).is_nan() && arctangent_2(1.0, f64::NAN).is_nan());
    }
}
