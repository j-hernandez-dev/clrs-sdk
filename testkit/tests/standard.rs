//! Las funciones de `clrs.lib.std` que no tenía la 3.0.0. No hay con qué compararlas, así que se comprueba lo que dice
//! `docs/libraries/standard.md`.

use std::fmt::Write;
use std::fs::{self, File};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, SystemTime};
use std::{env, io, process};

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

/// Una carpeta que se borra al terminar.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);

        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = env::temp_dir().join(format!("clrs-standard-{}-{number}", process::id()));

        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn write(&self, name: &str, content: impl AsRef<[u8]>) {
        fs::write(self.0.join(name), content).unwrap();
    }

    /// Lo que tiene un archivo, si existe.
    fn read(&self, name: &str) -> Option<String> {
        fs::read_to_string(self.0.join(name)).ok()
    }

    /// Los nombres de lo que hay dentro.
    fn names(&self) -> Vec<String> {
        let mut names: Vec<_> = fs::read_dir(&self.0)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();

        names.sort();
        names
    }

    /// Lo que escribe un programa que usa esta carpeta, a seis horas de la universal.
    fn run(&self, source: &str) -> Result<String, String> {
        run_with(source, |environment| {
            environment.folder = Some(self.0.clone());
            environment.local_offset = |_| -6 * 60 * 60;
        })
    }

    /// Comprueba por qué se detiene cada instrucción.
    #[track_caller]
    fn assert_errors(&self, cases: &[(&str, &str)]) {
        for (source, expected) in cases {
            assert_eq!(self.run(source), Err((*expected).to_owned()), "{source}");
        }
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        // Si no se puede, el sistema la limpia.
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Lo que escribe un programa, o el error con el que se detiene.
fn run(source: &str) -> Result<String, String> {
    run_with(source, |_| {})
}

fn run_with(source: &str, prepare: impl FnOnce(&mut Environment<'_>)) -> Result<String, String> {
    let source = format!("incluir \"clrs.lib.std\"\n{source}\n");
    let program = compile("/p/a.clrs", &source, &NoFiles, CompileOptions::default())
        .unwrap_or_else(|failure| panic!("no compila: {failure:?}\n{source}"));
    let mut written = Written::default();
    let mut environment = Environment::new(&mut written);

    prepare(&mut environment);
    clrs_vm::run(&program, environment).map_err(|error| error.message)?;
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
fn a_file_is_replaced_by_a_text() {
    let folder = Folder::new();

    for source in [
        "SobrescribirArchivo(\"a.txt\", \"uno\\n\")",
        "SobrescribirArchivo(\"a.txt\", \"año \" + 1)",
    ] {
        assert_eq!(folder.run(source), Ok(String::new()));
    }
    assert_eq!(folder.read("a.txt").unwrap(), "año 1");

    // Cualquier valor se guarda como se ve, y se puede partir de lo que ya tiene.
    folder
        .run("SobrescribirArchivo(\"b.txt\", [1, \"dos\", NULO])")
        .unwrap();
    assert_eq!(folder.read("b.txt").unwrap(), "[1, \"dos\", NULO]");
    folder
        .run("SobrescribirArchivo(\"a.txt\", LeerArchivo(\"a.txt\") + \"!\")")
        .unwrap();
    assert_eq!(folder.read("a.txt").unwrap(), "año 1!");

    folder.assert_errors(&[
        (
            "SobrescribirArchivo(1, \"x\")",
            "«SobrescribirArchivo» necesita una cadena, y recibió un número.",
        ),
        (
            "SobrescribirArchivo(\".\", \"x\")",
            "«.» es una carpeta, no un archivo.",
        ),
        (
            "SobrescribirArchivo(\"no/a.txt\", \"x\")",
            "No existe la carpeta de «no/a.txt».",
        ),
        (
            "SobrescribirArchivo(\"\", \"x\")",
            "No existe la carpeta de «».",
        ),
        (
            "SobrescribirArchivo(\"a\" + CaracterDeCodigo(0), \"x\")",
            "«a\0» no puede ser el nombre de un archivo.",
        ),
    ]);

    let long = "x".repeat(300);

    assert_eq!(
        folder.run(&format!("SobrescribirArchivo(\"{long}\", 1)")),
        Err(format!("«{long}» no puede ser el nombre de un archivo."))
    );
}

#[test]
fn a_file_has_its_bytes() {
    let folder = Folder::new();

    folder.write("a.bin", [0, 127, 128, 255]);
    assert_eq!(
        folder.run("escribir LeerBytes(\"a.bin\"), LeerBytes(\"no\"), LeerBytes(\"\")"),
        Ok("[0, 127, 128, 255] [] []\n".to_owned())
    );
    folder
        .run("EscribirBytes(\"b.bin\", CodificarUTF8(\"¡Sí!\"))")
        .unwrap();
    assert_eq!(folder.read("b.bin").unwrap(), "¡Sí!");
    folder.run("EscribirBytes(\"b.bin\", [])").unwrap();
    assert_eq!(folder.read("b.bin").unwrap(), "");

    // Si algo no es un byte, el archivo queda como estaba.
    folder.write("a.bin", "como estaba");
    for (bytes, found) in [
        ("[1, 256]", "en la posición 1 hay 256"),
        ("[-1]", "en la posición 0 hay -1"),
        ("[1, 2, 2.5]", "en la posición 2 hay 2.5"),
        ("[1, \"2\"]", "en la posición 1 hay una cadena"),
        ("\"hola\"", "es una cadena"),
        ("7", "es 7"),
    ] {
        assert_eq!(
            folder.run(&format!("EscribirBytes(\"a.bin\", {bytes})")),
            Err(format!(
                "El argumento «bytes» de «EscribirBytes» debe ser un arreglo con enteros de 0 a 255, y {found}."
            ))
        );
    }
    assert_eq!(folder.read("a.bin").unwrap(), "como estaba");
    folder.assert_errors(&[
        (
            "escribir LeerBytes(\".\")",
            "«.» es una carpeta, no un archivo.",
        ),
        (
            "EscribirBytes(\"no/a\", [1])",
            "No existe la carpeta de «no/a».",
        ),
    ]);
}

#[test]
fn a_file_is_moved_without_replacing_another() {
    let folder = Folder::new();

    fs::create_dir(folder.0.join("sub")).unwrap();
    folder.write("a.txt", "a");
    folder.write("b.txt", "b");
    folder.assert_errors(&[
        (
            "MoverArchivo(\"a.txt\", \"b.txt\")",
            "Ya existe «b.txt». Bórralo antes con «EliminarArchivo» o elige otro nombre.",
        ),
        (
            "MoverArchivo(\"a.txt\", \"sub\")",
            "«sub» es una carpeta. Escribe también el nombre del archivo nuevo.",
        ),
        (
            "MoverArchivo(\"a.txt\", \"sub/\")",
            "«sub/» es una carpeta. Escribe también el nombre del archivo nuevo.",
        ),
        (
            "MoverArchivo(\"a.txt\", \"no/\")",
            "No existe la carpeta de «no/».",
        ),
        (
            "MoverArchivo(\"a.txt\", \"no/a.txt\")",
            "No existe la carpeta de «no/a.txt».",
        ),
        (
            "MoverArchivo(\"a.txt\", \"b.txt/a.txt\")",
            "No existe la carpeta de «b.txt/a.txt».",
        ),
        (
            "MoverArchivo(\"a.txt\", \"\")",
            "No existe la carpeta de «».",
        ),
        (
            "MoverArchivo(\"no.txt\", \"c.txt\")",
            "No existe el archivo «no.txt».",
        ),
        ("MoverArchivo(\"\", \"c.txt\")", "No existe el archivo «»."),
        (
            "MoverArchivo(\"sub\", \"c.txt\")",
            "«sub» es una carpeta, no un archivo.",
        ),
        (
            "MoverArchivo(NULO, \"c.txt\")",
            "«MoverArchivo» necesita una cadena, y recibió NULO.",
        ),
        (
            "MoverArchivo(\"a.txt\", 5)",
            "El argumento «destino» de «MoverArchivo» debe ser una cadena, y es 5.",
        ),
    ]);
    assert_eq!(folder.names(), ["a.txt", "b.txt", "sub"]);

    folder
        .run("MoverArchivo(\"a.txt\", \"sub/c.txt\")")
        .unwrap();
    assert_eq!(folder.names(), ["b.txt", "sub"]);
    assert_eq!(folder.read("sub/c.txt").unwrap(), "a");

    // Al mismo sitio, sólo puede cambiar cómo se escribe su nombre.
    folder.run("MoverArchivo(\"b.txt\", \"./b.txt\")").unwrap();
    folder.run("MoverArchivo(\"b.txt\", \"B.txt\")").unwrap();
    assert_eq!(folder.names(), ["B.txt", "sub"]);
    assert_eq!(folder.read("B.txt").unwrap(), "b");
}

#[test]
fn a_file_is_copied_without_replacing_another() {
    let folder = Folder::new();
    let content: Vec<_> = (0..300_000_u32).flat_map(u32::to_le_bytes).collect();

    folder.write("a.bin", &content);
    folder.run("CopiarArchivo(\"a.bin\", \"b.bin\")").unwrap();
    assert_eq!(fs::read(folder.0.join("a.bin")).unwrap(), content);
    assert_eq!(fs::read(folder.0.join("b.bin")).unwrap(), content);

    folder.assert_errors(&[
        (
            "CopiarArchivo(\"a.bin\", \"b.bin\")",
            "Ya existe «b.bin». Bórralo antes con «EliminarArchivo» o elige otro nombre.",
        ),
        (
            "CopiarArchivo(\"a.bin\", \"./a.bin\")",
            "«./a.bin» es el mismo archivo que «a.bin». Elige otro nombre para la copia.",
        ),
        (
            "CopiarArchivo(\"a.bin\", \".\")",
            "«.» es una carpeta. Escribe también el nombre del archivo nuevo.",
        ),
        (
            "CopiarArchivo(\"a.bin\", \"no/a.bin\")",
            "No existe la carpeta de «no/a.bin».",
        ),
        (
            "CopiarArchivo(\"a.bin\", \"a.bin/b\")",
            "No existe la carpeta de «a.bin/b».",
        ),
        (
            "CopiarArchivo(\"a.bin\", \"a\" + CaracterDeCodigo(0))",
            "«a\0» no puede ser el nombre de un archivo.",
        ),
        ("CopiarArchivo(\"no\", \"c\")", "No existe el archivo «no»."),
        (
            "CopiarArchivo(\".\", \"c\")",
            "«.» es una carpeta, no un archivo.",
        ),
    ]);
    assert_eq!(folder.names(), ["a.bin", "b.bin"]);
}

#[test]
fn a_copy_is_as_new_and_keeps_the_permissions() {
    let folder = Folder::new();
    let old = SystemTime::UNIX_EPOCH + Duration::from_secs(951_827_696);

    folder.write("a.txt", "a");

    let file = File::options()
        .write(true)
        .open(folder.0.join("a.txt"))
        .unwrap();
    let mut permissions = file.metadata().unwrap().permissions();

    file.set_modified(old).unwrap();
    permissions.set_readonly(true);
    file.set_permissions(permissions).unwrap();
    drop(file);

    folder.run("CopiarArchivo(\"a.txt\", \"b.txt\")").unwrap();
    folder.run("MoverArchivo(\"a.txt\", \"c.txt\")").unwrap();

    let [copy, moved] = ["b.txt", "c.txt"].map(|name| fs::metadata(folder.0.join(name)).unwrap());

    assert!(copy.permissions().readonly() && moved.permissions().readonly());
    assert!(copy.modified().unwrap() > old + Duration::from_hours(1));
    assert_eq!(moved.modified().unwrap(), old);

    // Así se puede borrar la carpeta.
    for name in ["b.txt", "c.txt"] {
        folder.run(&format!("EliminarArchivo(\"{name}\")")).unwrap();
    }
    assert!(folder.names().is_empty());
}

#[test]
fn a_file_says_when_it_was_changed() {
    let folder = Folder::new();

    folder.write("a.txt", "a");
    for (seconds, expected) in [
        (951_827_696, "2000-02-29 06:34:56"),
        // Con seis horas menos, todavía es el año anterior.
        (1_767_240_000, "2025-12-31 22:00:00"),
    ] {
        File::options()
            .write(true)
            .open(folder.0.join("a.txt"))
            .unwrap()
            .set_modified(SystemTime::UNIX_EPOCH + Duration::from_millis(seconds * 1000 + 900))
            .unwrap();
        assert_eq!(
            folder.run("escribir UltimaModificacion(\"a.txt\")"),
            Ok(format!("{expected}\n"))
        );
    }
    assert_eq!(
        folder.run(
            "escribir UltimaModificacion(\"no\"), UltimaModificacion(\"\"), UltimaModificacion(\"a.txt/b\")"
        ),
        Ok("NULO NULO NULO\n".to_owned())
    );
    // Lo que no está da lo mismo en todas, también si la ruta pasa por un archivo.
    assert_eq!(
        folder.run(
            "r = \"a.txt/b\"\nEliminarArchivo(r)\nescribir [LeerArchivo(r)], LeerBytes(r), PesoArchivo(r), ExisteArchivo(r)"
        ),
        Ok("[\"\"] [] 0 FALSO\n".to_owned())
    );
    folder.assert_errors(&[(
        "escribir UltimaModificacion(\".\")",
        "«.» es una carpeta, no un archivo.",
    )]);
}

/// Un enlace se puede borrar sin perder lo que enseña, pero no es un sitio libre.
#[cfg(unix)]
#[test]
fn a_link_is_another_file() {
    use std::os::unix::fs::{PermissionsExt, symlink};

    let folder = Folder::new();
    let link = |name: &str| folder.0.join(name);

    folder.write("a.txt", "a");
    symlink("a.txt", link("same")).unwrap();
    symlink("no", link("broken")).unwrap();
    for name in ["same", "broken"] {
        for function in ["MoverArchivo", "CopiarArchivo"] {
            assert_eq!(
                folder.run(&format!("{function}(\"a.txt\", \"{name}\")")),
                Err(format!(
                    "Ya existe «{name}». Bórralo antes con «EliminarArchivo» o elige otro nombre."
                ))
            );
        }
    }
    folder.assert_errors(&[(
        "MoverArchivo(\"same\", \"a.txt\")",
        "Ya existe «a.txt». Bórralo antes con «EliminarArchivo» o elige otro nombre.",
    )]);
    assert_eq!(folder.read("a.txt").unwrap(), "a");

    // Una copia se puede ejecutar si el original se podía.
    fs::set_permissions(link("a.txt"), fs::Permissions::from_mode(0o750)).unwrap();
    folder.run("CopiarArchivo(\"a.txt\", \"b.txt\")").unwrap();
    assert_eq!(
        fs::metadata(link("b.txt")).unwrap().permissions().mode() & 0o777,
        0o750
    );
}

/// En Linux, `/dev/shm` está en la memoria: no es el disco de los archivos temporales.
#[cfg(target_os = "linux")]
#[test]
fn a_file_is_moved_to_another_disk() {
    let folder = Folder::new();
    let memory = PathBuf::from(format!("/dev/shm/clrs-standard-{}", process::id()));

    if fs::create_dir(&memory).is_err() {
        return;
    }

    let far = Folder(memory);
    let path = far.0.join("a.txt");

    folder.write("a.txt", "a");
    folder
        .run(&format!("MoverArchivo(\"a.txt\", \"{}\")", path.display()))
        .unwrap();
    assert!(folder.names().is_empty());
    assert_eq!(far.read("a.txt").unwrap(), "a");
}

/// Windows reserva algunos nombres para los aparatos. Un archivo que se moviera a uno se perdería.
#[cfg(windows)]
#[test]
fn a_device_is_not_a_file() {
    let folder = Folder::new();

    folder.write("a.txt", "a");

    let origin = folder.0.join("a.txt");
    let origin = origin.to_str().unwrap().replace('\\', "/");

    for function in ["MoverArchivo", "CopiarArchivo"] {
        for device in ["NUL", "nul", "CON", "COM1", "//./NUL"] {
            assert_eq!(
                run(&format!("{function}(\"{origin}\", \"{device}\")")),
                Err(format!("«{device}» no puede ser el nombre de un archivo."))
            );
        }
        // Dentro de una carpeta depende de la versión de Windows, pero el archivo no se pierde.
        let _ = folder.run(&format!("{function}(\"a.txt\", \"NUL\")"));
        assert!(!folder.names().is_empty(), "{function}");
        folder.write("a.txt", "a");
    }
}

/// En Windows, un programa puede impedir que otros usen un archivo.
#[cfg(windows)]
#[test]
fn a_file_in_use_says_so() {
    use std::os::windows::fs::OpenOptionsExt;

    let folder = Folder::new();

    folder.write("a.txt", "a");

    let in_use = File::options()
        .read(true)
        .share_mode(0)
        .open(folder.0.join("a.txt"))
        .unwrap();

    for source in [
        "MoverArchivo(\"a.txt\", \"b.txt\")",
        "CopiarArchivo(\"a.txt\", \"b.txt\")",
        "SobrescribirArchivo(\"a.txt\", \"b\")",
        "EscribirBytes(\"a.txt\", [1])",
        "escribir LeerBytes(\"a.txt\")",
    ] {
        assert_eq!(
            folder.run(source),
            Err("Otro programa está usando «a.txt».".to_owned()),
            "{source}"
        );
    }
    drop(in_use);
    assert_eq!(folder.names(), ["a.txt"]);
    assert_eq!(folder.read("a.txt").unwrap(), "a");
}

#[test]
fn an_array_has_a_last_element() {
    assert_values(&[
        (
            "Ultimo([1, 2, 3]), Ultimo([]), Ultimo([[1], [2]])",
            "3 NULO [2]",
        ),
        ("Ultimo([1, NULO])", "NULO"),
    ]);
    assert_eq!(
        run("pila = [1, 2, 3]\n\
             mientras Longitud(pila) > 0\n    escribir ExtraerUltimo(pila), pila\n\
             escribir ExtraerUltimo(pila), pila\n\
             A = []\nA[3] = 7\nescribir ExtraerUltimo(A), ExtraerUltimo(A), A\n\
             B = []\nB[4000000000] = 1\nescribir ExtraerUltimo(B), ExtraerUltimo(B), Longitud(B)"),
        Ok("3 [1, 2]\n2 [1]\n1 []\nNULO []\n7 NULO [NULO, NULO]\n1 NULO 3999999999\n".to_owned())
    );
    assert_errors(&[
        (
            "Ultimo(\"abc\")",
            "«Ultimo» necesita un arreglo, y recibió una cadena.",
        ),
        (
            "ExtraerUltimo(NULO)",
            "«ExtraerUltimo» necesita un arreglo, y recibió NULO.",
        ),
    ]);
}

#[test]
fn a_value_is_searched_from_the_end() {
    assert_values(&[
        (
            "UltimoIndiceDe([3, 1, 3, 2], 3), IndiceDe([3, 1, 3, 2], 3)",
            "2 0",
        ),
        ("UltimoIndiceDe([3, 1], 7), UltimoIndiceDe([], 7)", "-1 -1"),
        ("UltimoIndiceDe([\"a\", \"b\", \"a\"], \"a\" + \"\")", "2"),
        ("UltimoIndiceDe([1, \"1\", NULO, VERDAD], \"1\")", "1"),
        ("UltimoIndiceDe([NULO, 1, NULO], NULO)", "2"),
        // Como con `==`, no es igual a sí mismo.
        ("UltimoIndiceDe([ANumero(\"x\")], ANumero(\"x\"))", "-1"),
        (
            "UltimoIndiceDe(\"banana\", \"an\"), UltimoIndiceDe(\"banana\", \"x\")",
            "3 -1",
        ),
        (
            "UltimoIndiceDe(\"año y año\", \"año\"), UltimoIndiceDe(\"aaa\", \"aa\")",
            "6 1",
        ),
        (
            "UltimoIndiceDe(\"😀a😀\", \"😀\"), UltimoIndiceDe(\"a\", \"😀\")",
            "3 -1",
        ),
        (
            "UltimoIndiceDe(\"abc\", \"\"), UltimoIndiceDe(\"\", \"\")",
            "3 0",
        ),
        ("UltimoIndiceDe(\"1212\", 12)", "2"),
    ]);
    assert_eq!(
        run("A = [5]\nA[4000000000] = 1\nescribir UltimoIndiceDe(A, 5), UltimoIndiceDe(A, NULO)"),
        Ok("0 3999999999\n".to_owned())
    );
}

#[test]
fn an_array_is_filled() {
    assert_values(&[
        ("Rellenar([], 0, 3), Rellenar([], 0, 0)", "[0, 0, 0] []"),
        ("Rellenar([1, 2, 3, 4], \"x\", 2)", "[\"x\", \"x\", 3, 4]"),
        ("Rellenar([1, 2], NULO, 3)", "[NULO, NULO, NULO]"),
        ("Rellenar([], [], 2)", "[[], []]"),
    ]);
    assert_eq!(
        run(
            // Devuelve el mismo arreglo, y cada fila es distinta.
            "A = [1]\nB = Rellenar(A, 7, 2)\nB[0] = 1\nescribir A\n\
             fila = [0, [1]]\nM = Rellenar([], fila, 2)\nM[0][0] = 5\nM[0][1][0] = 6\n\
             fila[0] = 9\nescribir M, fila\n\
             C = [1, 2]\nRellenar(C, C, 3)\nescribir C\n\
             D = [1, 2]\nRellenar(D, [D], 2)\nescribir D"
        ),
        Ok("[1, 7]\n[[5, [6]], [0, [1]]] [9, [1]]\n[[1, 2], [1, 2], [1, 2]]\n[[[1, 2]], [[1, 2]]]\n".to_owned())
    );
    assert_errors(&[
        (
            "Rellenar(0, 0, 3)",
            "«Rellenar» necesita un arreglo, y recibió un número.",
        ),
        (
            "Rellenar([], 0, -1)",
            "El argumento «cantidad» de «Rellenar» debe ser un entero desde cero, y es -1.",
        ),
        (
            "Rellenar([], 0, 2.5)",
            "El argumento «cantidad» de «Rellenar» debe ser un entero desde cero, y es 2.5.",
        ),
        // Sin llegar a ocupar la memoria del equipo.
        (
            "Rellenar([], 0, 10000000000)",
            "El programa necesita más de 4 GB de memoria. Revisa si algún ciclo guarda datos sin terminar nunca.",
        ),
        (
            "Rellenar([], Rellenar([], 0, 100000), 100000)",
            "El programa necesita más de 4 GB de memoria. Revisa si algún ciclo guarda datos sin terminar nunca.",
        ),
    ]);
}

/// Un arreglo no puede ser dueño de un bloque, tampoco si lo guarda `Rellenar`.
#[test]
fn an_array_is_not_filled_with_an_owned_block() {
    let owned = "incluir \"clrs.lib.mem\"\np = ReservarConPropiedad(Entero32, 1)\n";

    assert_eq!(
        run(&format!("{owned}Rellenar([], p, 1)")),
        run(&format!("{owned}Agregar([], p)"))
    );
    assert!(run(&format!("{owned}Rellenar([], p, 1)")).is_err());
}

#[test]
fn a_sorted_array_is_searched_by_halves() {
    assert_values(&[
        (
            "BuscarBinario([1, 3, 5, 7], 5), BuscarBinario([1, 3, 5, 7], 4)",
            "2 -1",
        ),
        (
            "BuscarBinario([], 1), BuscarBinario([2], 2), BuscarBinario([2], 9)",
            "-1 0 -1",
        ),
        ("BuscarBinario([1, 2, 2, 2, 3], 2)", "1"),
        (
            "BuscarBinario([-1 / 0, -2, 0, 1 / 0], 1 / 0), BuscarBinario([0], -0)",
            "3 0",
        ),
        ("BuscarBinario([1, 2], ANumero(\"x\"))", "-1"),
        (
            "BuscarBinario([\"árbol\", \"Árbol\", \"nube\", \"ñu\", \"oso\"], \"ñu\")",
            "3",
        ),
        (
            "BuscarBinario([\"arbol\", \"árbol\", \"Árbol\"], \"Árbol\")",
            "2",
        ),
        (
            "BuscarBinario([1, 2, NULO], NULO), BuscarBinario([1, 2], NULO)",
            "2 -1",
        ),
        ("BuscarBinario([FALSO, VERDAD], VERDAD)", "1"),
        // Se ordena igual, pero no es lo mismo.
        ("BuscarBinario([VERDAD], \"VERDAD\")", "-1"),
    ]);
    // Dos textos que van juntos en el orden y no son iguales.
    assert_eq!(
        run(
            "z = CaracterDeCodigo(0)\nA = [\"a\", \"a\" + z, \"a\" + z + z, \"b\"]\n\
             escribir BuscarBinario(A, \"a\" + z + z), BuscarBinario(A, \"a\" + z + z + z)"
        ),
        Ok("2 -1\n".to_owned())
    );
    assert_errors(&[
        (
            "BuscarBinario([1, 2, \"3\"], 3)",
            "«BuscarBinario» busca un número, y en la posición 2 hay una cadena. Un arreglo con números y cadenas no tiene un orden con el que buscar.",
        ),
        (
            "BuscarBinario([1], \"1\")",
            "«BuscarBinario» busca una cadena, y en la posición 0 hay un número. Un arreglo con números y cadenas no tiene un orden con el que buscar.",
        ),
        (
            "BuscarBinario(\"abc\", \"b\")",
            "«BuscarBinario» necesita un arreglo, y recibió una cadena.",
        ),
    ]);
}

/// Lo que encuentra es siempre lo mismo que recorriéndolo entero.
#[test]
fn halves_find_the_same_as_a_walk() {
    let source = "
Azar(clase)
    n = Piso(Aleatorio(0, 12))
    si clase == 0
        retornar n
    si clase == 1
        retornar CaracterEn(\"aáAÁbBnñÑoO .-_\", n) + CaracterEn(\"aáAÁbBnñÑoO .-_\", Piso(Aleatorio(0, 12)))
    si n < 3
        retornar NULO
    si n < 5
        retornar VERDAD
    si n < 7
        retornar FALSO
    si clase == 2
        retornar n
    retornar \"v\" + n

malas = 0
para vuelta = 1 hasta 400
    clase = vuelta % 4
    A = []
    para i = 1 hasta Piso(Aleatorio(0, 40))
        Agregar(A, Azar(clase))
    Ordenar(A)
    si vuelta % 3 == 0
        A[Longitud(A) + 2] = \"zz\"
        ExtraerUltimo(A)
    para i = 1 hasta 15
        x = Azar(clase)
        si BuscarBinario(A, x) != IndiceDe(A, x)
            malas = malas + 1
            escribir A, x, BuscarBinario(A, x), IndiceDe(A, x)
escribir malas";

    assert_eq!(run(source), Ok("0\n".to_owned()));
}

/// Las funciones que reciben las de estas pruebas.
const RECEIVED: &str = "
Doble(n)
    retornar 2 * n
EsPar(n)
    retornar n % 2 == 0
Sumar(a, b)
    retornar a + b
";

#[track_caller]
fn assert_walks(cases: &[(&str, &str)]) {
    for (source, expected) in cases {
        assert_eq!(
            run(&format!("{RECEIVED}{source}")),
            Ok(format!("{expected}\n")),
            "{source}"
        );
    }
}

#[test]
fn a_function_is_called_with_each_element() {
    assert_walks(&[
        (
            "escribir Mapear([1, 2, 3], Doble), Mapear([], Doble)",
            "[2, 4, 6] []",
        ),
        (
            "escribir Filtrar([1, 2, 3, 4], EsPar), Filtrar([1], EsPar)",
            "[2, 4] []",
        ),
        (
            "escribir Reducir([3, 5, 2], Sumar, 0), Reducir([], Sumar, 7)",
            "10 7",
        ),
        ("escribir Reducir([\"b\", \"c\"], Sumar, \"a\")", "abc"),
        (
            "escribir Alguno([1, 2], EsPar), Alguno([1, 3], EsPar), Alguno([], EsPar)",
            "VERDAD FALSO FALSO",
        ),
        (
            "escribir Todos([2, 4], EsPar), Todos([2, 3], EsPar), Todos([], EsPar)",
            "VERDAD FALSO VERDAD",
        ),
        (
            "escribir IndiceSi([1, 4, 6], EsPar), IndiceSi([1], EsPar), IndiceSi([], EsPar)",
            "1 -1 -1",
        ),
        // Una de la biblioteca, una guardada en una variable y una que está dentro de otra.
        (
            "escribir Mapear([-1, 2], Absoluto), Filtrar([1, \"a\"], EsNumero)",
            "[1, 2] [1]",
        ),
        ("escribir Reducir([3, 9, 4], Maximo, 0)", "9"),
        ("f = Doble\nescribir Mapear([1], f)", "[2]"),
        (
            "Veces(A, k)\n    Por(n)\n        retornar n * k\n    retornar Mapear(A, Por)\nescribir Veces([1, 2], 10)",
            "[10, 20]",
        ),
        // Una dentro de otra, y como un valor más.
        (
            "Filas(M)\n    retornar Mapear(M, Dobles)\nDobles(F)\n    retornar Mapear(F, Doble)\nescribir Filas([[1], [2, 3]])",
            "[[2], [4, 6]]",
        ),
        (
            "g = Filtrar\nescribir g([1, 2], EsPar), g, TipoDe(g)",
            "[2] [función Filtrar] funcion",
        ),
        // El original no cambia, y lo que da es siempre otro arreglo.
        (
            "A = [2, 4]\nB = Filtrar(A, EsPar)\nAgregar(B, 1)\nescribir A, B",
            "[2, 4] [2, 4, 1]",
        ),
        (
            "A = []\nA[2] = 1\nescribir Mapear(A, EsNumero)",
            "[FALSO, FALSO, VERDAD]",
        ),
        (
            "Nada(x)\n    y1 = x\nescribir Mapear([1, 2], Nada)",
            "[NULO, NULO]",
        ),
    ]);
}

#[test]
fn a_walk_stops_when_it_knows_the_answer() {
    let seen = "
vistos = []
Mirar(n)
    Agregar(vistos, n)
    retornar n > 2
";

    for (call, expected) in [
        ("Alguno([1, 3, 5], Mirar)", "[1, 3]"),
        ("Todos([3, 1, 5], Mirar)", "[3, 1]"),
        ("IndiceSi([1, 2, 3, 4], Mirar)", "[1, 2, 3]"),
        ("Filtrar([5, 1, 4], Mirar)", "[5, 1, 4]"),
    ] {
        assert_eq!(
            run(&format!("{seen}{call}\nescribir vistos")),
            Ok(format!("{expected}\n")),
            "{call}"
        );
    }
}

/// Se visitan las posiciones que había al empezar, con lo que tengan en ese momento.
#[test]
fn a_function_can_change_the_array_that_is_walked() {
    for (change, expected) in [
        ("Agregar(A, 9)", "[1, 2, 3] 6"),
        ("ExtraerUltimo(A)", "[1, 2, NULO] 0"),
        ("A[2] = 7", "[1, 2, 7] 3"),
        ("Invertir(A)", "[1, 2, 3] 3"),
    ] {
        assert_eq!(
            run(&format!(
                "A = [1, 2, 3]\nCambiar(x)\n    {change}\n    retornar x\nescribir Mapear(A, Cambiar), Longitud(A)"
            )),
            Ok(format!("{expected}\n")),
            "{change}"
        );
    }
    // Lo que guarda es lo que recibió la función.
    assert_eq!(
        run(
            "A = [1, 2]\nBorrar(x)\n    A[0] = 8\n    A[1] = 9\n    retornar VERDAD\nescribir Filtrar(A, Borrar)"
        ),
        Ok("[1, 9]\n".to_owned())
    );
}

#[test]
fn a_received_function_must_be_one_and_fit() {
    for (source, expected) in [
        (
            "Mapear(5, Doble)",
            "«Mapear» necesita un arreglo, y recibió un número.",
        ),
        (
            "Filtrar([1], Doble(3))",
            "El argumento «funcion» de «Filtrar» debe ser el nombre de una función, sin paréntesis, y es 6.",
        ),
        (
            "Alguno([1], \"EsPar\")",
            "El argumento «funcion» de «Alguno» debe ser el nombre de una función, sin paréntesis, y es una cadena.",
        ),
        // También con un arreglo vacío. Si se sabe antes de ejecutar, lo dice el compilador.
        (
            "f = Sumar\nMapear([], f)",
            "«Sumar» recibe 2 argumentos, y «Mapear» sólo le da 1: el elemento.",
        ),
        (
            "f = Doble\nReducir([1], f, 0)",
            "«Doble» recibe 1 argumento, y «Reducir» le da 2: lo acumulado y el elemento.",
        ),
        (
            "f = PI\nTodos([1], f)",
            "«PI» no recibe argumentos, y «Todos» le da 1: el elemento.",
        ),
        (
            "Filtrar([1, 2], Doble)",
            "«Doble» devolvió 2 con el elemento de la posición 0, y se necesita VERDAD o FALSO.",
        ),
        (
            "Nada(x)\n    si x > 1\n        retornar NULO\n    retornar FALSO\nAlguno([1, 2], Nada)",
            "«Nada» devolvió NULO con el elemento de la posición 1, y se necesita VERDAD o FALSO.",
        ),
        (
            "IndiceSi([1], ACadena)",
            "«ACadena» devolvió una cadena con el elemento de la posición 0, y se necesita VERDAD o FALSO.",
        ),
    ] {
        assert_eq!(
            run(&format!("{RECEIVED}{source}")),
            Err(expected.to_owned()),
            "{source}"
        );
    }
    for (source, expected) in [
        (
            "Mapear([1], Sumar)",
            "«Sumar(a, b)» recibe 2 argumentos, y «Mapear» sólo le da 1: el elemento.",
        ),
        (
            "Reducir([1], Absoluto, 0)",
            "«Absoluto(numero)» recibe 1 argumento, y «Reducir» le da 2: lo acumulado y el elemento.",
        ),
    ] {
        let source = format!("incluir \"clrs.lib.std\"\n{RECEIVED}{source}\n");
        let errors = compile("/p/a.clrs", &source, &NoFiles, CompileOptions::default())
            .expect_err("no compila");

        assert!(format!("{errors:?}").contains(expected), "{errors:?}");
    }
}

/// El error de la función es suyo, y señala su línea. El de quien la llama, la de la llamada.
#[test]
fn an_error_is_in_the_line_of_the_received_function() {
    for (source, line) in [
        (
            "Falla(x)\n    c = x\n    retornar CodigoDeCaracter(c)\nA = 1\nMapear([\"ab\"], Falla)",
            4,
        ),
        ("Falla(x)\n    retornar x\nA = 1\nFiltrar([1], Falla)", 5),
        ("A = [1]\n\nMapear(A, Redondear(2))", 4),
        (
            "Dentro(x)\n    retornar Mapear(x, CodigoDeCaracter)\nA = 1\nMapear([[\"ab\"]], Dentro)",
            3,
        ),
    ] {
        let source = format!("incluir \"clrs.lib.std\"\n{source}\n");
        let program = compile("/p/a.clrs", &source, &NoFiles, CompileOptions::default()).unwrap();
        let mut written = Written::default();
        let error = clrs_vm::run(&program, Environment::new(&mut written)).unwrap_err();

        assert_eq!(
            error.place.map(|place| place.start_line),
            Some(line),
            "{source}\n{}",
            error.message
        );
    }
}

/// Un evento que exige respuesta inmediata no admite una función que espera, tampoco si la llama `Mapear`.
#[test]
fn a_walk_waits_if_its_function_does() {
    for (function, waits) in [
        ("Doble", false),
        ("Absoluto", false),
        ("Lee", true),
        ("LeerArchivo", true),
        // Una variable puede tener cualquiera.
        ("guardada", true),
    ] {
        let source = format!(
            "incluir \"clrs.lib.std\"\nincluir \"clrs.lib.gui\"\n{RECEIVED}\
             Lee(x)\n    retornar LeerArchivo(\"a\" + x)\nguardada = Doble\n\
             Cerrando(id)\n    B = Mapear([1, 2], {function})\n    retornar VERDAD\n\
             Conectar(\"v\", \"cerrar\", Cerrando)\n"
        );
        let result = compile("/p/a.clrs", &source, &NoFiles, CompileOptions::default());
        let errors = result.map_or_else(|errors| format!("{errors:?}"), |_| String::new());

        assert_eq!(
            errors.contains("requiere respuesta inmediata"),
            waits,
            "{function}: {errors}"
        );
        assert_eq!(errors.is_empty(), !waits, "{function}: {errors}");
    }
}

/// Un arreglo no puede ser dueño de un bloque, y lo acumulado tampoco.
#[test]
fn a_walk_does_not_keep_an_owned_block() {
    let source = "incluir \"clrs.lib.mem\"
Crear(x)
    retornar ReservarConPropiedad(Entero32, 1)
Juntar(a, x)
    retornar ReservarConPropiedad(Entero32, 1)
Valor(p)
    retornar *p
";
    let owned = run(&format!("{source}p = Crear(1)\nAgregar([], p)"));

    assert!(owned.is_err());
    for call in [
        "Mapear([1], Crear)",
        "Reducir([1], Juntar, 0)",
        "Reducir([], Juntar, Crear(1))",
    ] {
        assert_eq!(run(&format!("{source}{call}")), owned, "{call}");
    }
    // Con bloques manuales no hay ningún límite.
    assert_eq!(
        run(&format!(
            "{source}Nuevo(x)\n    p = Reservar(Entero32, 1)\n    *p = x\n    retornar p\n\
             A = Mapear([5, 6], Nuevo)\nescribir Mapear(A, Valor), Mapear(A, Liberar), MemoriaEnUso()"
        )),
        Ok("[5, 6] [NULO, NULO] 0\n".to_owned())
    );
}

#[test]
fn a_program_can_have_its_own_function_with_one_of_these_names() {
    assert_eq!(
        run("Techo(x)\n    retornar x + 100\nTruncar = 5\nescribir Techo(1), Truncar"),
        Ok("101 5\n".to_owned())
    );
}
