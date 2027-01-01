//! Dónde está un texto dentro de otro.
//!
//! El tiempo es la suma de las dos longitudes, y no su producto: al fallar a mitad de una coincidencia se sabe cuánto de lo leído
//! sirve para la siguiente, y nada se lee dos veces. Tampoco se lee nada después de encontrarlo.

/// Cuántas unidades se miran de una vez al buscar la primera.
const CHUNK: usize = 64;

/// Dónde está por primera vez. Uno vacío está al principio.
pub(super) fn find_first<T: Copy + Eq>(whole: &[T], part: &[T]) -> Option<usize> {
    let whole = Reading::forwards(whole);

    match *part {
        [] => Some(0),
        [unit] => whole.find(unit, 0),
        _ => Wanted::new(Reading::forwards(part)).find(whole, 0),
    }
}

/// Dónde está por última vez. Uno vacío está también al final.
pub(super) fn find_last<T: Copy + Eq>(whole: &[T], part: &[T]) -> Option<usize> {
    let reading = Reading::backwards(whole);
    let place = match *part {
        [] => Some(0),
        [unit] => reading.find(unit, 0),
        _ => Wanted::new(Reading::backwards(part)).find(reading, 0),
    };

    place.map(|place| whole.len() - part.len() - place)
}

/// Todas las veces que está, sin que una se monte en la siguiente. Uno vacío está entre cada dos unidades.
pub(super) fn find_all<T: Copy + Eq>(whole: &[T], part: &[T]) -> Vec<usize> {
    if part.is_empty() {
        return (0..=whole.len()).collect();
    }

    let (whole, wanted) = (
        Reading::forwards(whole),
        Wanted::new(Reading::forwards(part)),
    );

    std::iter::successors(wanted.find(whole, 0), |place| {
        wanted.find(whole, place + part.len())
    })
    .collect()
}

/// Un texto que se lee hacia delante o hacia atrás.
#[derive(Clone, Copy)]
struct Reading<'a, T> {
    units: &'a [T],
    is_backwards: bool,
}

/// Lo que se busca, en el sentido en que se lee.
struct Wanted<T> {
    units: Vec<T>,
    /// Si coincide hasta una unidad y la siguiente no, cuántas de las últimas leídas son también las primeras de lo que se busca.
    borders: Vec<usize>,
}

impl<'a, T: Copy + Eq> Reading<'a, T> {
    const fn forwards(units: &'a [T]) -> Self {
        Self {
            units,
            is_backwards: false,
        }
    }

    const fn backwards(units: &'a [T]) -> Self {
        Self {
            units,
            is_backwards: true,
        }
    }

    fn at(self, place: usize) -> T {
        if self.is_backwards {
            self.units[self.units.len() - 1 - place]
        } else {
            self.units[place]
        }
    }

    /// Dónde está una unidad, desde una posición.
    fn find(self, unit: T, start: usize) -> Option<usize> {
        let found = if self.is_backwards {
            let rest = &self.units[..self.units.len() - start];
            let chunk = rest
                .rchunks(CHUNK)
                .position(|chunk| chunk.contains(&unit))?;
            let rest = &rest[..rest.len() - chunk * CHUNK];

            chunk * CHUNK + rest.iter().rev().position(|&other| other == unit)?
        } else {
            let rest = &self.units[start..];
            let chunk = rest.chunks(CHUNK).position(|chunk| chunk.contains(&unit))?;

            chunk * CHUNK
                + rest[chunk * CHUNK..]
                    .iter()
                    .position(|&other| other == unit)?
        };

        Some(start + found)
    }
}

impl<T: Copy + Eq> Wanted<T> {
    /// El texto que se busca. No puede estar vacío.
    fn new(units: Reading<'_, T>) -> Self {
        let length = units.units.len();
        let units: Vec<_> = (0..length).map(|place| units.at(place)).collect();
        let mut borders = vec![0; length];
        let mut matched = 0;

        for place in 1..length {
            while matched > 0 && units[place] != units[matched] {
                matched = borders[matched - 1];
            }
            matched += usize::from(units[place] == units[matched]);
            borders[place] = matched;
        }
        Self { units, borders }
    }

    /// Dónde empieza, en el sentido en que se lee el otro, desde una posición.
    fn find(&self, whole: Reading<'_, T>, start: usize) -> Option<usize> {
        let mut place = start;
        let mut matched = 0;

        while whole.units.len().saturating_sub(place) >= self.units.len() - matched {
            if matched == 0 {
                place = whole.find(self.units[0], place)?;
            } else if whole.at(place) != self.units[matched] {
                matched = self.borders[matched - 1];
                continue;
            }
            matched += 1;
            place += 1;
            if matched == self.units.len() {
                return Some(place - matched);
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::{Reading, find_all, find_first, find_last};

    /// Todos los textos de hasta esa longitud con dos letras.
    fn texts(length: usize) -> Vec<Vec<u8>> {
        (0..=length)
            .flat_map(|length| {
                (0..1_usize << length)
                    .map(move |bits| (0..length).map(|bit| (bits >> bit & 1) as u8).collect())
            })
            .collect()
    }

    #[test]
    fn it_finds_what_comparing_every_place_would_find() {
        for whole in texts(10) {
            for part in texts(5) {
                let places: Vec<_> = (0..(whole.len() + 1).saturating_sub(part.len()))
                    .filter(|&place| whole[place..].starts_with(&part))
                    .collect();
                let mut apart: Vec<usize> = Vec::new();

                for &place in &places {
                    if apart.last().is_none_or(|last| place >= last + part.len()) {
                        apart.push(place);
                    }
                }
                assert_eq!(find_first(&whole, &part), places.first().copied());
                assert_eq!(find_last(&whole, &part), places.last().copied());
                assert_eq!(find_all(&whole, &part), apart, "{part:?} en {whole:?}");
            }
        }
    }

    #[test]
    fn a_unit_is_found_after_many_others() {
        for length in [0, 1, 63, 64, 65, 127, 128, 1000] {
            let mut units = vec![0_u16; length];

            units.push(7);
            assert_eq!(Reading::forwards(&units).find(7, 0), Some(length));
            assert_eq!(Reading::forwards(&units).find(7, length), Some(length));
            assert_eq!(Reading::forwards(&units).find(8, 0), None);
            units.reverse();
            assert_eq!(Reading::backwards(&units).find(7, 0), Some(length));
            assert_eq!(Reading::backwards(&units).find(7, length + 1), None);
        }
    }
}
