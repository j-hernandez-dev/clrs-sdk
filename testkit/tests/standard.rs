//! Las funciones de `clrs.lib.std` que no tenía la 3.0.0. No hay con qué compararlas, así que se comprueba lo que dice
//! `docs/standard-library.md`.

use std::fmt::Write;
use std::io;

use clrs_vm::{Console, Environment};
use clrsc::{CompileOptions, Sources, compile};

struct NoFiles;

impl Sources for NoFiles {
    fn find(&self, _path: &str) -> Option<String> {
        None
    }

    fn read(&self, _path: &str) -> io::Result<String> {
        Err(io::ErrorKind::NotFound.into())
    }
}

#[derive(Default)]
struct Written(String);

impl Console for Written {
    fn write_line(&mut self, line: &str) -> io::Result<()> {
        writeln!(self.0, "{line}").map_err(io::Error::other)
    }

    fn read_line(&mut self) -> io::Result<Option<String>> {
        Ok(None)
    }
}

/// Lo que escribe un programa, o el error con el que se detiene.
fn run(source: &str) -> Result<String, String> {
    let source = format!("incluir \"clrs.lib.std\"\n{source}\n");
    let program = compile("/p/a.clrs", &source, &NoFiles, CompileOptions::default())
        .unwrap_or_else(|failure| panic!("no compila: {failure:?}\n{source}"));
    let mut written = Written::default();

    clrs_vm::run(&program, Environment::new(&mut written)).map_err(|error| error.message)?;
    Ok(written.0)
}

/// Comprueba lo que vale cada expresión, como lo muestra `escribir`.
#[track_caller]
fn assert_values(cases: &[(&str, &str)]) {
    for (expression, expected) in cases {
        assert_eq!(
            run(&format!("escribir {expression}")),
            Ok(format!("{expected}\n")),
            "{expression}"
        );
    }
}

/// Comprueba por qué se detiene cada expresión.
#[track_caller]
fn assert_errors(cases: &[(&str, &str)]) {
    for (expression, expected) in cases {
        assert_eq!(
            run(&format!("x = {expression}")),
            Err((*expected).to_owned()),
            "{expression}"
        );
    }
}

#[test]
fn a_number_loses_its_decimals_in_three_ways() {
    assert_values(&[
        ("Techo(2.1), Techo(-2.1), Techo(3)", "3 -2 3"),
        ("Truncar(2.7), Truncar(-2.7), Truncar(3)", "2 -2 3"),
        ("Piso(2.7), Piso(-2.7)", "2 -3"),
        ("Techo(-0.5), Truncar(-0.5)", "0 0"),
        ("Techo(1 / 0), Truncar(-1 / 0)", "Infinity -Infinity"),
        // Como las demás de matemáticas, convierten lo que reciben.
        ("Techo(\"2.1\"), Truncar(VERDAD), Techo(\"dos\")", "3 1 NaN"),
    ]);
}

#[test]
fn angles_and_hyperbolic_functions() {
    assert_values(&[
        ("Arcotangente(1) * 4 == PI()", "VERDAD"),
        ("Arcotangente(1 / 0) * 2 == PI()", "VERDAD"),
        ("AGrados(Arcotangente2(1, 1))", "45"),
        ("AGrados(Arcotangente2(1, -1))", "135"),
        ("AGrados(Arcotangente2(-1, 0))", "-90"),
        ("Arcotangente2(\"1\", 1) == Arcotangente(1)", "VERDAD"),
        ("SenoHiperbolico(1)", "1.1752011936438014"),
        ("CosenoHiperbolico(1)", "1.5430806348152437"),
        ("TangenteHiperbolica(1)", "0.7615941559557649"),
        ("ArcosenoHiperbolico(1)", "0.881373587019543"),
        ("ArcocosenoHiperbolico(2)", "1.3169578969248166"),
        ("ArcotangenteHiperbolica(0.5)", "0.5493061443340548"),
        // Fuera de su dominio.
        (
            "ArcocosenoHiperbolico(0.9), ArcotangenteHiperbolica(1.1)",
            "NaN NaN",
        ),
        (
            "ArcotangenteHiperbolica(1), ArcotangenteHiperbolica(-1)",
            "Infinity -Infinity",
        ),
    ]);
}

#[test]
fn every_value_has_a_kind() {
    assert_values(&[
        (
            "TipoDe(1), TipoDe(\"a\"), TipoDe(VERDAD), TipoDe(NULO)",
            "numero cadena logico nulo",
        ),
        (
            "TipoDe([]), TipoDe(Piso), TipoDe(0 / 0)",
            "arreglo funcion numero",
        ),
        ("EsArreglo([]), EsArreglo(\"a\")", "VERDAD FALSO"),
        (
            "EsEntero(3.0), EsEntero(3.5), EsEntero(-0.0)",
            "VERDAD FALSO VERDAD",
        ),
        (
            "EsEntero(\"3\"), EsEntero(1 / 0), EsEntero(NULO)",
            "FALSO FALSO FALSO",
        ),
        ("EsFinito(3.5), EsFinito(1e308)", "VERDAD VERDAD"),
        (
            "EsFinito(1 / 0), EsFinito(0 / 0), EsFinito(\"3\")",
            "FALSO FALSO FALSO",
        ),
    ]);
    // Una posición sin valor cuenta como NULO.
    assert_eq!(
        run("A = []\nA[2] = 1\nescribir TipoDe(A[0])"),
        Ok("nulo\n".to_owned())
    );
}

#[test]
fn a_character_has_a_code() {
    assert_values(&[
        ("CodigoDeCaracter(\"A\"), CaracterDeCodigo(65)", "65 A"),
        ("CodigoDeCaracter(\"ñ\"), CaracterDeCodigo(241)", "241 ñ"),
        // Un emoji es un carácter, aunque ocupe dos posiciones.
        (
            "CodigoDeCaracter(\"😀\"), CaracterDeCodigo(128512), Longitud(CaracterDeCodigo(128512))",
            "128512 😀 2",
        ),
        // Sus dos mitades también tienen código, y juntas vuelven a serlo.
        ("CodigoDeCaracter(CaracterEn(\"😀\", 0))", "55357"),
        ("CaracterDeCodigo(55357) + CaracterDeCodigo(56832)", "😀"),
        ("Longitud(CaracterDeCodigo(0))", "1"),
    ]);
    assert_errors(&[
        (
            "CodigoDeCaracter(\"\")",
            "El argumento «caracter» de «CodigoDeCaracter» debe ser un solo carácter, y es una cadena vacía.",
        ),
        (
            "CodigoDeCaracter(\"hola\")",
            "El argumento «caracter» de «CodigoDeCaracter» debe ser un solo carácter, y es una cadena con varios.",
        ),
        (
            "CodigoDeCaracter(5)",
            "«CodigoDeCaracter» necesita una cadena, y recibió un número.",
        ),
        (
            "CaracterDeCodigo(1114112)",
            "El argumento «codigo» de «CaracterDeCodigo» debe ser un entero de 0 a 1114111, y es 1114112.",
        ),
        (
            "CaracterDeCodigo(\"65\")",
            "El argumento «codigo» de «CaracterDeCodigo» debe ser un entero de 0 a 1114111, y es una cadena.",
        ),
    ]);
}

#[test]
fn a_whole_number_is_written_and_read_in_any_base() {
    assert_values(&[
        (
            "ACadenaEnBase(5, 2), ACadenaEnBase(255, 16), ACadenaEnBase(35, 36)",
            "101 FF Z",
        ),
        ("ACadenaEnBase(0, 2), ACadenaEnBase(-5, 2)", "0 -101"),
        // Con todas sus cifras, y no como «1e+21».
        ("ACadenaEnBase(1e21, 10)", "1000000000000000000000"),
        ("Longitud(ACadenaEnBase(2 ^ 1000, 2))", "1001"),
        (
            "LeerEnteroEnBase(\"101\", 2), LeerEnteroEnBase(\"ff\", 16), LeerEnteroEnBase(\"FF\", 16)",
            "5 255 255",
        ),
        (
            "LeerEnteroEnBase(\" -101 \", 2), LeerEnteroEnBase(\"+7\", 8)",
            "-5 7",
        ),
        // Lo que no es un entero en esa base no es un número.
        (
            "LeerEnteroEnBase(\"12\", 2), LeerEnteroEnBase(\"\", 10), LeerEnteroEnBase(\"1.5\", 10)",
            "NaN NaN NaN",
        ),
        ("LeerEnteroEnBase(\"0xFF\", 16)", "NaN"),
    ]);
    assert_eq!(
        run("para base = 2 hasta 36\n    \
             para n = -300 hasta 300 paso 7\n        \
             si LeerEnteroEnBase(ACadenaEnBase(n, base), base) != n\n            \
             escribir n, base"),
        Ok(String::new())
    );
    assert_errors(&[
        (
            "ACadenaEnBase(2.5, 2)",
            "El argumento «numero» de «ACadenaEnBase» debe ser un número entero, y es 2.5.",
        ),
        (
            "ACadenaEnBase(\"5\", 2)",
            "El argumento «numero» de «ACadenaEnBase» debe ser un número entero, y es una cadena.",
        ),
        (
            "ACadenaEnBase(5, 1)",
            "El argumento «base» de «ACadenaEnBase» debe ser un entero de 2 a 36, y es 1.",
        ),
        (
            "LeerEnteroEnBase(\"5\", NULO)",
            "El argumento «base» de «LeerEnteroEnBase» debe ser un entero de 2 a 36, y es NULO.",
        ),
        (
            "LeerEnteroEnBase(101, 2)",
            "«LeerEnteroEnBase» necesita una cadena, y recibió un número.",
        ),
    ]);
}

#[test]
fn a_text_becomes_bytes_and_comes_back() {
    assert_values(&[
        (
            "CodificarUTF8(\"añ😀\")",
            "[97, 195, 177, 240, 159, 152, 128]",
        ),
        ("DecodificarUTF8(CodificarUTF8(\"añ😀\"))", "añ😀"),
        (
            "CodificarUTF8(\"\"), DecodificarUTF8([]) == \"\"",
            "[] VERDAD",
        ),
        // Lo que no forma un carácter se sustituye, también media letra.
        ("DecodificarUTF8([255, 65])", "�A"),
        ("CodificarUTF8(CaracterEn(\"😀\", 0))", "[239, 191, 189]"),
    ]);
    assert_errors(&[
        (
            "DecodificarUTF8([65, 300])",
            "El argumento «bytes» de «DecodificarUTF8» debe ser un arreglo con enteros de 0 a 255, y en la posición 1 hay 300.",
        ),
        (
            "DecodificarUTF8([65, \"B\"])",
            "El argumento «bytes» de «DecodificarUTF8» debe ser un arreglo con enteros de 0 a 255, y en la posición 1 hay una cadena.",
        ),
        (
            "DecodificarUTF8(\"hola\")",
            "«DecodificarUTF8» necesita un arreglo, y recibió una cadena.",
        ),
    ]);
}

#[test]
fn a_text_loses_the_spaces_of_one_side() {
    assert_values(&[
        (
            "\"[\" + RecortarInicio(\"  a b  \") + \"]\", \"[\" + RecortarFin(\"  a b  \") + \"]\"",
            "[a b  ] [  a b]",
        ),
        (
            "RecortarInicio(\" \\n\\t\") == \"\", RecortarFin(\" \\n\\t\") == \"\", RecortarFin(\"\") == \"\"",
            "VERDAD VERDAD VERDAD",
        ),
    ]);
}

#[test]
fn only_the_first_appearance_is_replaced() {
    assert_values(&[
        ("ReemplazarPrimero(\"banana\", \"an\", \"AN\")", "bANana"),
        ("ReemplazarPrimero(\"banana\", \"x\", \"y\")", "banana"),
        (
            "ReemplazarPrimero(\"banana\", \"banana\", \"\") == \"\"",
            "VERDAD",
        ),
        ("ReemplazarPrimero(\"ñ€ñ\", \"€\", 5)", "ñ5ñ"),
        // Como en «Reemplazar», un texto vacío está antes del primero.
        ("ReemplazarPrimero(\"ab\", \"\", \"-\")", "-ab"),
    ]);
}

#[test]
fn lines_end_as_in_any_system() {
    assert_values(&[
        ("Lineas(\"a\\nb\\r\\nc\")", "[\"a\", \"b\", \"c\"]"),
        // El último salto no empieza otra línea, pero dos seguidos dejan una vacía.
        ("Lineas(\"a\\n\\nb\\r\\n\")", "[\"a\", \"\", \"b\"]"),
        (
            "Lineas(\"\"), Lineas(\"\\n\"), Lineas(\"a\")",
            "[] [\"\"] [\"a\"]",
        ),
        // Un retorno suelto no es un salto.
        ("Longitud(Lineas(\"a\\rb\"))", "1"),
    ]);
}

#[test]
fn texts_are_compared_in_alphabetical_order() {
    assert_values(&[
        (
            "Comparar(\"árbol\", \"zorro\"), Comparar(\"zorro\", \"árbol\"), Comparar(\"a\", \"a\")",
            "-1 1 0",
        ),
        (
            "Comparar(\"n\", \"ñ\"), Comparar(\"ñ\", \"o\"), Comparar(\"10\", \"9\")",
            "-1 -1 -1",
        ),
        (
            "Comparar(\"casa\", \"Casa\"), Comparar(\"Casa\", \"cása\"), Comparar(\"\", \"a\")",
            "-1 -1 -1",
        ),
    ]);
    // El mismo que usa «Ordenar».
    assert_eq!(
        run(
            "A = Ordenar([\"ñu\", \"Casa\", \"zorro\", \"árbol\", \"cása\", \"nube\", \"casa\", \"Árbol\", \"_\", \"2\"])\n\
             para i = 1 hasta Longitud(A) - 1\n    \
             si Comparar(A[i - 1], A[i]) != -1\n        \
             escribir A[i]"
        ),
        Ok(String::new())
    );
    assert_errors(&[(
        "Comparar(\"a\", 1)",
        "El argumento «b» de «Comparar» debe ser una cadena, y es 1.",
    )]);
}

#[test]
fn a_text_is_repeated_and_filled() {
    assert_values(&[
        (
            "Repetir(\"ab\", 3), Repetir(\"ab\", 0) == \"\", Repetir(\"\", 5) == \"\"",
            "ababab VERDAD VERDAD",
        ),
        (
            "RellenarInicio(\"7\", 3, \"0\"), RellenarFin(\"Pan\", 8, \".\")",
            "007 Pan.....",
        ),
        // Nunca se corta la cadena, y el relleno, sólo lo justo.
        (
            "RellenarInicio(\"abcd\", 2, \"0\"), RellenarInicio(\"x\", 6, \"abc\"), RellenarFin(\"x\", 6, \"abc\")",
            "abcd abcabx xabcab",
        ),
        (
            "RellenarInicio(\"5\", 3, 0), RellenarFin(\"ñ\", 3, \"€\")",
            "005 ñ€€",
        ),
    ]);
    assert_errors(&[
        (
            "Repetir(\"a\", -1)",
            "El argumento «veces» de «Repetir» debe ser un entero desde cero, y es -1.",
        ),
        (
            "Repetir(\"a\", 1.5)",
            "El argumento «veces» de «Repetir» debe ser un entero desde cero, y es 1.5.",
        ),
        (
            "RellenarFin(\"a\", \"3\", \" \")",
            "El argumento «ancho» de «RellenarFin» debe ser un entero desde cero, y es una cadena.",
        ),
        (
            "RellenarInicio(\"abcd\", 2, \"\")",
            "El argumento «relleno» de «RellenarInicio» debe ser una cadena con algún carácter, y es una cadena vacía.",
        ),
        (
            "RellenarInicio(5, 3, \"0\")",
            "«RellenarInicio» necesita una cadena, y recibió un número.",
        ),
        (
            "Repetir(\"abc\", 1e9)",
            "El programa utilizó un valor fuera del rango permitido.",
        ),
        (
            "RellenarInicio(\"abc\", 1e300, \"x\")",
            "El programa utilizó un valor fuera del rango permitido.",
        ),
    ]);
}

#[test]
fn a_number_is_written_with_its_decimals() {
    assert_values(&[
        (
            "Formatear(2.5, 2), Formatear(3, 2), Formatear(3.14159, 2)",
            "2.50 3.00 3.14",
        ),
        // Como «Redondear»: justo en medio, sube.
        (
            "Formatear(2.5, 0), Formatear(-2.5, 0), Formatear(0.125, 2)",
            "3 -2 0.13",
        ),
        (
            "Formatear(1.005, 2), Formatear(-0.001, 2), Formatear(1e21, 1)",
            "1.00 0.00 1000000000000000000000.0",
        ),
        ("Formatear(1 / 0, 2), Formatear(0 / 0, 2)", "Infinity NaN"),
        ("EsCadena(Formatear(1, 0))", "VERDAD"),
    ]);
    assert_errors(&[
        (
            "Formatear(\"2.5\", 2)",
            "El argumento «numero» de «Formatear» debe ser un número, y es una cadena.",
        ),
        (
            "Formatear(2.5, 101)",
            "El argumento «decimales» de «Formatear» debe ser un entero de 0 a 100, y es 101.",
        ),
    ]);
}

#[test]
fn a_program_can_have_its_own_function_with_one_of_these_names() {
    assert_eq!(
        run("Techo(x)\n    retornar x + 100\nTruncar = 5\nescribir Techo(1), Truncar"),
        Ok("101 5\n".to_owned())
    );
}
