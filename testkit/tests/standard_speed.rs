//! Que ninguna función de `clrs.lib.std` tarde más de lo que dice su costo.
//!
//! No se comprueba cuánto tarda, que depende del equipo, sino cuánto más tarda con un argumento mayor. Una función que recorriera
//! su argumento una vez por cada parte que encuentra tardaría cuatro mil veces más con uno sesenta y cuatro veces mayor.

use std::io;
use std::time::Instant;

use clrs_vm::{Console, Environment};
use clrsc::{CompileOptions, Sources, compile};

/// Cuántas veces se mide un caso antes de creer que tarda demasiado. El equipo puede estar ocupado.
const ATTEMPTS: usize = 6;

struct NoFiles;

impl Sources for NoFiles {
    fn find(&self, _path: &str) -> Option<String> {
        None
    }

    fn read(&self, _path: &str) -> io::Result<String> {
        Err(io::ErrorKind::NotFound.into())
    }
}

/// Cuándo escribió cada línea.
#[derive(Default)]
struct Clock(Vec<Instant>);

impl Console for Clock {
    fn write_line(&mut self, _line: &str) -> io::Result<()> {
        self.0.push(Instant::now());
        Ok(())
    }

    fn read_line(&mut self) -> io::Result<Option<String>> {
        Ok(None)
    }
}

/// Lo que se prueba: cómo se prepara un argumento que mide `N`, y la llamada.
type Case = (&'static str, &'static str);

/// Cuántos segundos tarda cada llamada, si se hace varias veces.
#[allow(clippy::cast_precision_loss, reason = "son unas pocas veces")]
fn measure(&(prepare, call): &Case, size: usize, times: usize) -> f64 {
    let source = format!(
        "incluir \"clrs.lib.std\"
Siempre(x)
    retornar VERDAD
Nunca(x)
    retornar FALSO
Ultimo2(a, x)
    retornar x
N = {size}
{prepare}
escribir \"empieza\"
para i = 1 hasta {times}
    x = {call}
escribir \"termina\"
"
    );
    let program = compile("/p/a.clrs", &source, &NoFiles, CompileOptions::default())
        .unwrap_or_else(|failure| panic!("no compila: {failure:?}\n{source}"));
    let mut clock = Clock::default();

    clrs_vm::run(&program, Environment::new(&mut clock))
        .unwrap_or_else(|error| panic!("{}\n{source}", error.message));
    (clock.0[1] - clock.0[0]).as_secs_f64() / times as f64
}

/// Comprueba que una llamada no tarde más veces de las que se admiten al pasar de un tamaño a otro. Se queda en la primera que
/// falla: si es muy lenta, medir las demás también lo sería.
fn check(cases: &[Case], sizes: (usize, usize), times: (usize, usize), allowed: f64) {
    for case in cases {
        let mut least = (f64::MAX, f64::MAX);
        let is_right = (0..ATTEMPTS).any(|_| {
            least.0 = least.0.min(measure(case, sizes.0, times.0));
            least.1 = least.1.min(measure(case, sizes.1, times.1));
            least.1 < allowed * least.0
        });

        assert!(
            is_right,
            "{} tarda {:.0} veces más",
            case.1,
            least.1 / least.0
        );
    }
}

const ZEROS: &str = "A = Rellenar([], 0, N)";
/// Un arreglo que ya ha crecido: la siguiente vez tiene sitio. Agregar cuesta 1 de media, y no cada vez.
const GROWN: &str = "A = Agregar(Rellenar([], 0, N), 0)";
const NUMBERS: &str =
    "A = Rellenar([], 0, N)\npara i = 0 hasta N - 1\n    A[i] = (i * 7919) % 100003";
const WORDS: &str = "A = Rellenar([], \"hola\", N)";
const LATIN: &str = "s = Repetir(\"a b ñ\", Piso(N / 5))";
const PLAIN: &str = "s = Repetir(\"a b c\", Piso(N / 5))";
const WIDE: &str = "s = Repetir(\"a b €\", Piso(N / 5))";

#[test]
fn what_costs_one_does_not_depend_on_the_size() {
    let cases = [
        (ZEROS, "Longitud(A)"),
        (PLAIN, "Longitud(s)"),
        (ZEROS, "EsVacia(A)"),
        (PLAIN, "EsVacia(s)"),
        (ZEROS, "Ultimo(A)"),
        (GROWN, "ExtraerUltimo(Agregar(A, 1))"),
        (GROWN, "Eliminar(Insertar(A, Longitud(A), 1), -1)"),
        (ZEROS, "TipoDe(A)"),
        (PLAIN, "EsEntero(s)"),
        (ZEROS, "ALogico(A)"),
        // Las que terminan en cuanto lo encuentran.
        (ZEROS, "IndiceDe(A, 0)"),
        (ZEROS, "UltimoIndiceDe(A, 0)"),
        (WORDS, "Contiene(A, \"hola\")"),
        (WORDS, "UltimoIndiceDe(A, \"hola\")"),
        (ZEROS, "Alguno(A, Siempre)"),
        (ZEROS, "Todos(A, Nunca)"),
        (ZEROS, "IndiceSi(A, Siempre)"),
        (PLAIN, "IndiceDe(s, \"b\")"),
        (LATIN, "Contiene(s, \" ñ\")"),
        (WIDE, "IndiceDe(s, \"€\")"),
        (PLAIN, "UltimoIndiceDe(s, \"b\")"),
        (WIDE, "UltimoIndiceDe(s, \"b €\")"),
        // Las que miran o devuelven una parte.
        (PLAIN, "CaracterEn(s, Longitud(s) - 1)"),
        (WIDE, "CaracterEn(s, Longitud(s) - 1)"),
        (PLAIN, "Subcadena(s, -5, -2)"),
        (WIDE, "Subcadena(s, -5, -2)"),
        (ZEROS, "Subcadena(A, -5, -2)"),
        (PLAIN, "EmpiezaCon(s, \"a b\")"),
        (LATIN, "TerminaCon(s, \" ñ\")"),
        // Dos textos tan largos, y distintos en la primera letra.
        (
            "s = Repetir(\"a\", N)\nt = Repetir(\"b\", N)",
            "EmpiezaCon(s, t)",
        ),
        (ZEROS, "Intentar(Nunca, [A])"),
    ];

    check(&cases, (1_000, 1_000_000), (500, 500), 25.0);
}

#[test]
fn what_costs_the_length_grows_with_it() {
    let cases = [
        (ZEROS, "Eliminar(Insertar(A, 0, 1), 0)"),
        (NUMBERS, "Copiar(A)"),
        ("A = Rellenar([], [1, 2, 3], N)", "Copiar(A)"),
        (ZEROS, "Invertir(A)"),
        (NUMBERS, "Ordenar(Copiar(A))"),
        (NUMBERS, "Ordenar(Mapear(A, ACadena))"),
        (NUMBERS, "Unir(A, \", \")"),
        (WORDS, "Unir(A, \"\")"),
        (ZEROS, "IndiceDe(A, 1)"),
        (WORDS, "Contiene(A, \"no\")"),
        (WORDS, "UltimoIndiceDe(A, \"no\")"),
        ("", "Rellenar([], 0, N)"),
        ("", "Rellenar([], [1, 2, 3], N)"),
        (ZEROS, "BuscarBinario(A, 1)"),
        (ZEROS, "Mapear(A, Absoluto)"),
        (ZEROS, "Filtrar(A, Nunca)"),
        (ZEROS, "Reducir(A, Ultimo2, 0)"),
        (ZEROS, "IndiceSi(A, Nunca)"),
        (PLAIN, "AMayusculas(s)"),
        (WIDE, "AMinusculas(s)"),
        ("s = Repetir(\"Σ\", N)", "AMinusculas(s)"),
        ("s = Repetir(\" \", N)", "Recortar(s)"),
        ("s = Repetir(\" \", N)", "RecortarInicio(s)"),
        ("s = Repetir(\" \", N)", "RecortarFin(s)"),
        // Con una coincidencia cada pocas letras.
        (PLAIN, "Reemplazar(s, \" \", \"__\")"),
        (LATIN, "Reemplazar(s, \"ñ\", \"€\")"),
        (WIDE, "Reemplazar(s, \" €\", \"\")"),
        (PLAIN, "Reemplazar(s, \"\", \"-\")"),
        (PLAIN, "ReemplazarPrimero(s, \"no\", \"\")"),
        (PLAIN, "Dividir(s, \" \")"),
        (LATIN, "Dividir(s, \" ñ\")"),
        (WIDE, "Dividir(s, \" \")"),
        (PLAIN, "Dividir(s, \"\")"),
        ("s = Repetir(\"a\\r\\n\", N)", "Lineas(s)"),
        // Con una que está casi entera en todas partes.
        (
            "s = Repetir(\"a\", N)\nt = Repetir(\"a\", Piso(N / 2)) + \"b\"",
            "IndiceDe(s, t)",
        ),
        (
            "s = Repetir(\"ñ\", N)\nt = Repetir(\"ñ\", Piso(N / 2)) + \"b\"",
            "Contiene(s, t)",
        ),
        (
            "s = Repetir(\"€\", N)\nt = \"b\" + Repetir(\"€\", Piso(N / 2))",
            "UltimoIndiceDe(s, t)",
        ),
        (
            "s = Repetir(\"a\", N)\nt = Repetir(\"a\", N)",
            "TerminaCon(s, t)",
        ),
        (PLAIN, "Comparar(s, \"a\")"),
        ("", "Repetir(\"ab\", N)"),
        ("", "RellenarInicio(\"1\", N, \"0\")"),
        ("", "RellenarFin(\"1\", N, \"ab\")"),
        ("s = Repetir(\"1\", N)", "EsCadenaNumerica(s)"),
        ("s = Repetir(\"1\", N)", "LeerEnteroEnBase(s, 3)"),
        ("s = Repetir(\"1\", N)", "ANumero(s)"),
        (NUMBERS, "ACadena(A)"),
        (WIDE, "CodificarUTF8(s)"),
        ("A = CodificarUTF8(Repetir(\"€\", N))", "DecodificarUTF8(A)"),
    ];

    // Una que dependa del cuadrado tarda 4096 veces más.
    check(&cases, (2_000, 128_000), (20, 2), 64.0 * 16.0);
}
