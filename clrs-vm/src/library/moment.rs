//! Un momento, escrito como lo ve un programa.

/// La fecha y la hora que son esos segundos después de empezar 1970: `2026-12-31 14:50:24`. Así, dos se comparan como textos.
pub(super) fn describe(seconds: i64) -> String {
    const DAY: i64 = 24 * 60 * 60;

    let [year, month, day] = date(seconds.div_euclid(DAY));
    let time = seconds.rem_euclid(DAY);

    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02}:{:02}",
        time / 3600,
        time / 60 % 60,
        time % 60
    )
}

/// El año, el mes y el día que son esos días después de empezar 1970.
///
/// Cuenta desde un 1 de marzo, para que el día que sobra en un año bisiesto sea el último. Los años se repiten cada 400.
const fn date(days: i64) -> [i64; 3] {
    const CYCLE: i64 = 400 * 365 + 97;
    const FROM_MARCH_OF_YEAR_ZERO: i64 = 719_468;

    let days = days + FROM_MARCH_OF_YEAR_ZERO;
    let day = days.rem_euclid(CYCLE);
    let year = (day - day / 1460 + day / 36_524 - day / 146_096) / 365;
    let day = day - (365 * year + year / 4 - year / 100);
    // De marzo a enero, cada cinco meses suman 153 días.
    let month = (5 * day + 2) / 153;
    let day = day - (153 * month + 2) / 5 + 1;
    let year = year + days.div_euclid(CYCLE) * 400;

    if month < 10 {
        [year, month + 3, day]
    } else {
        [year + 1, month - 9, day]
    }
}

#[cfg(test)]
mod tests {
    use super::{date, describe};

    #[test]
    fn a_moment_has_its_date_and_time() {
        for (seconds, expected) in [
            (0, "1970-01-01 00:00:00"),
            (-1, "1969-12-31 23:59:59"),
            (951_827_696, "2000-02-29 12:34:56"),
            (1_798_728_624, "2026-12-31 14:50:24"),
            (4_107_542_400, "2100-03-01 00:00:00"),
            (-11_644_473_600, "1601-01-01 00:00:00"),
        ] {
            assert_eq!(describe(seconds), expected);
        }
    }

    #[test]
    fn each_day_follows_the_one_before() {
        let mut before = date(-200_000);

        for days in -199_999..200_000 {
            let now = date(days);
            let [year, month, day] = before;
            let is_leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
            let last = match month {
                2 => 28 + i64::from(is_leap),
                4 | 6 | 9 | 11 => 30,
                _ => 31,
            };
            let next = match (month, day == last) {
                (_, false) => [year, month, day + 1],
                (12, true) => [year + 1, 1, 1],
                (_, true) => [year, month + 1, 1],
            };

            assert_eq!(now, next, "después de {before:?}");
            before = now;
        }
    }
}
