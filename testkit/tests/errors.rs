//! Las funciones de errores de `clrs.lib.std`: lo que dice la sección 8 de `docs/libraries/standard.md`.

use std::fmt::Write;
use std::io;

use clrs_vm::{
    Console, Environment, ErrorKind, RuntimeError, TestEvent, TestSettings, TestStatus, run_tests,
};
use clrsc::{CompileOptions, Sources, compile};
use testkit::play;
use windowing::egui::accesskit::Role;

struct NoFiles;

impl Sources for NoFiles {
    fn find(&self, _path: &str) -> Option<String> {
        None
    }

    fn read(&self, _path: &str) -> io::Result<String> {
        Err(io::ErrorKind::NotFound.into())
    }
}

/// Lo que escribe un programa. Cada línea de la salida de errores empieza con «!».
#[derive(Default)]
struct Written(String);

impl Console for Written {
    fn write_line(&mut self, line: &str) -> io::Result<()> {
        writeln!(self.0, "{line}").map_err(io::Error::other)
    }

    fn write_error(&mut self, line: &str) -> io::Result<()> {
        writeln!(self.0, "!{line}").map_err(io::Error::other)
    }

    fn read_line(&mut self) -> io::Result<Option<String>> {
        Ok(None)
    }
}

/// Lo que necesitan casi todos los programas.
const START: &str = "incluir \"clrs.lib.std\"
incluir \"clrs.lib.mem\"
Retirar(saldo, monto)
    Asegurar(monto > 0, \"El monto debe ser positivo\")
    si monto > saldo
        LanzarError(\"Saldo insuficiente\")
    retornar saldo - monto
Ver(r)
    escribir r, ObtenerError()
";

/// Lo que escribe un programa y cómo termina. Si se acaba sin más, puede dar un aviso.
fn run_all(source: &str) -> (String, Result<Option<String>, RuntimeError>) {
    let source = format!("{START}{source}\n");
    let program = compile("/p/a.clrs", &source, &NoFiles, CompileOptions::default())
        .unwrap_or_else(|failure| panic!("no compila: {failure:?}\n{source}"));
    // Guardarlo y leerlo no cambia nada.
    let program = bytecode::Program::from_bytes(&program.to_bytes()).unwrap();
    let mut written = Written::default();
    let result = clrs_vm::run(&program, Environment::new(&mut written));

    (written.0, result)
}

/// Lo que escribe uno que llega a su final sin dejar memoria reservada.
#[track_caller]
fn run(source: &str) -> String {
    let (written, result) = run_all(source);

    assert_eq!(result, Ok(None), "{source}\n{written}");
    written
}

/// Por qué se detiene uno.
#[track_caller]
fn problem(source: &str) -> RuntimeError {
    run_all(source).1.expect_err(source)
}

#[test]
fn a_program_goes_on_after_an_error() {
    for (call, expected) in [
        ("Retirar, [100, 20]", "80 NULO"),
        ("Retirar, [100, 500]", "NULO Saldo insuficiente"),
        ("Retirar, [100, -5]", "NULO El monto debe ser positivo"),
        ("Nada, []", "NULO NULO"),
        // También los que no lanza el programa, y los de una función de la biblioteca.
        (
            "Fuera, [[1], -1]",
            "NULO El índice de «A» debe ser un número entero mayor o igual que cero, y es -1.",
        ),
        (
            "Infinita, [1]",
            "NULO Una función se llamó a sí misma demasiadas veces. Revisa si la recursión tiene un caso que la termine.",
        ),
        ("LanzarError, [[1, \"a\"]]", "NULO [1, \"a\"]"),
        ("Absoluto, [-3]", "3 NULO"),
        (
            "Longitud, [3]",
            "NULO «Longitud» necesita una cadena o un arreglo, y recibió un número.",
        ),
        ("Mapear, [[1, 0], Inverso]", "NULO No se divide entre cero"),
    ] {
        let written = run(&format!(
            "Nada()\n    x = 1\nFuera(A, i)\n    retornar A[i]\nInfinita(n)\n    retornar 1 + Infinita(n)\n\
             Inverso(x)\n    Asegurar(x != 0, \"No se divide entre cero\")\n    retornar 1 / x\n\
             r = Intentar({call})\nVer(r)"
        ));

        assert_eq!(written, format!("{expected}\n"), "{call}");
    }
    // Lo que la función ya cambió se queda así.
    assert_eq!(
        run(
            "Mitad(A)\n    Agregar(A, 3)\n    LanzarError(\"no\")\n    Agregar(A, 4)\nA = [1]\nIntentar(Mitad, [A])\nescribir A"
        ),
        "[1, 3]\n"
    );
    // La que se guarda en una variable, la que está dentro de otra y la que recibe un arreglo que no está escrito ahí.
    assert_eq!(
        run(
            "F(k)\n    Dentro(x)\n        Asegurar(x < k, \"grande\")\n        retornar x\n    \
             g = Intentar\n    datos = [5]\n    Ver(g(Dentro, datos))\n    Ver(g(Dentro, [1]))\nF(3)"
        ),
        "NULO grande\n1 NULO\n"
    );
}

#[test]
fn the_nearest_attempt_catches_the_error() {
    assert_eq!(
        run(
            "Cobrar(n)\n    r = Intentar(Retirar, [1, n])\n    si ObtenerError() != NULO\n        \
             LanzarError(\"No se cobró: \" + ObtenerError())\n    retornar r\n\
             Ver(Intentar(Cobrar, [5]))\nVer(Intentar(Cobrar, [1]))\n\
             Ver(Intentar(Intentar, [Retirar, [1, 5]]))\nescribir ObtenerError()"
        ),
        "NULO No se cobró: Saldo insuficiente\n0 NULO\nNULO NULO\nNULO\n"
    );
    // Uno que da NULO y uno con un mensaje vacío no se confunden.
    assert_eq!(
        run(
            "Nulo()\n    retornar NULO\nescribir ObtenerError()\nIntentar(LanzarError, [\"\"])\n\
             escribir ObtenerError() == NULO\nIntentar(Nulo, [])\nescribir ObtenerError() == NULO"
        ),
        "NULO\nFALSO\nVERDAD\n"
    );
    // Muchos, uno dentro de otro, también terminan.
    assert_eq!(
        run("Hondo(n)\n    retornar Intentar(Hondo, [n + 1])\nVer(Hondo(0))"),
        "NULO NULO\n"
    );
}

/// Si no se puede llamar a la función, el error es de quien llamó a `Intentar`.
#[test]
fn wrong_arguments_are_not_caught() {
    for (source, message, line) in [
        (
            "f = Retirar\nx = 1\nIntentar(f, [1])",
            "«Retirar» recibe 2 argumentos, y en el arreglo hay 1.",
            12,
        ),
        (
            "Intentar(Retirar(5, 1), [])",
            "El primer argumento de Intentar es el nombre de una función, sin paréntesis: Intentar(Retirar, [100, 500]). Se recibió un número.",
            10,
        ),
        (
            "Intentar(Retirar, 5)",
            "El segundo argumento de Intentar es un arreglo con los argumentos de la función, o [] si no recibe ninguno: Intentar(Retirar, [100, 500]).",
            10,
        ),
    ] {
        let error = problem(source);

        assert_eq!(error.message, message, "{source}");
        assert_eq!(error.place.map(|place| place.start_line), Some(line));
        assert_eq!((error.kind, error.exit_code()), (ErrorKind::Error, 1));
    }
    // Si se sabe antes de ejecutar, lo dice el compilador.
    let source = format!("{START}Intentar(Retirar, [1])\n");
    let errors =
        compile("/p/a.clrs", &source, &NoFiles, CompileOptions::default()).expect_err("no compila");

    assert!(
        format!("{errors:?}").contains(
            "«Retirar(saldo, monto)» recibe 2 argumentos, y en el arreglo hay 1. Falta «monto»."
        ),
        "{errors:?}"
    );
}

#[test]
fn a_condition_is_ensured() {
    for (arguments, message) in [
        ("1 > 2, \"no\"", "no"),
        ("FALSO, 5", "5"),
        (
            "FALSO, NULO",
            "No se cumple la condición de «Asegurar», que no tiene un mensaje.",
        ),
        (
            "1, \"no\"",
            "El argumento «condicion» de «Asegurar» debe ser VERDAD o FALSO, y es 1.",
        ),
        (
            "NULO, \"no\"",
            "El argumento «condicion» de «Asegurar» debe ser VERDAD o FALSO, y es NULO.",
        ),
    ] {
        assert_eq!(problem(&format!("Asegurar({arguments})")).message, message);
    }
    assert_eq!(run("escribir Asegurar(1 < 2, \"no\")"), "NULO\n");
}

#[test]
fn a_program_ends_with_its_code() {
    for (source, code) in [
        ("TerminarPrograma(0)", 0),
        ("TerminarPrograma(255)", 255),
        // No lo atrapa nadie, tampoco desde dentro de otra función.
        ("Intentar(TerminarPrograma, [3])", 3),
        (
            "Salir(x)\n    TerminarPrograma(x)\nIntentar(Mapear, [[7, 8], Salir])",
            7,
        ),
        // Ni se avisa de lo que queda reservado.
        ("p = Reservar(Entero32, 1)\nTerminarPrograma(4)", 4),
    ] {
        let (written, result) = run_all(&format!("escribir 1\n{source}\nescribir 2"));
        let error = result.expect_err(source);

        assert_eq!(written, "1\n", "{source}");
        assert_eq!(
            (error.kind, error.exit_code()),
            (ErrorKind::Exited(code), code),
            "{source}"
        );
    }
    for (code, found) in [
        ("256", "256"),
        ("-1", "-1"),
        ("1.5", "1.5"),
        ("\"1\"", "una cadena"),
    ] {
        assert_eq!(
            problem(&format!("TerminarPrograma({code})")).message,
            format!(
                "El argumento «codigo» de «TerminarPrograma» debe ser un entero de 0 a 255, y es {found}."
            )
        );
    }
}

#[test]
fn a_line_goes_to_the_errors() {
    assert_eq!(
        run(
            "escribir 1\nEscribirError(\"ñ\")\nEscribirError([1, \"a\", VERDAD])\nescribir EscribirError(NULO)"
        ),
        "1\n!ñ\n![1, \"a\", VERDAD]\n!NULO\nNULO\n"
    );
}

/// Lo que tiene dueño se libera, y lo prestado termina. De lo manual se avisa al final.
#[test]
fn an_error_does_not_lose_memory() {
    const MEMORY: &str = "Nodo
    valor: Entero32
    sig: Puntero
Crear(n)
    p = ReservarConPropiedad(Nodo)
    p.valor = n
    retornar p
Dos(a, b)
    LanzarError(\"no\")
";

    for source in [
        // La de una variable, la que nadie llegó a guardar y la que ya estaba en otro bloque.
        "F()\n    p = Crear(1)\n    LanzarError(\"no\")\nIntentar(F, [])",
        "F()\n    Dos(Crear(1), Crear(2))\nIntentar(F, [])",
        "F()\n    Dos(Crear(1), LanzarError(\"no\"))\nIntentar(F, [])",
        "F()\n    p = Crear(1)\n    p.sig = Crear(2)\n    Dos(Transferir(p.sig), LanzarError(\"no\"))\nIntentar(F, [])",
        // Una compartida.
        "F()\n    p = ReservarCompartido(Entero32, 1)\n    q = Compartir(p)\n    Dos(Compartir(p), 1)\nIntentar(F, [])",
        // Dentro de otro que no falla.
        "F()\n    Dos(Crear(1), 1)\nG()\n    p = Crear(5)\n    Intentar(F, [])\n    retornar p\nq = Intentar(G, [])\nescribir q.valor\nLiberar(q)",
        // Lo que da la función es de quien la llamó.
        "F()\n    q = Intentar(Crear, [3])\n    escribir q.valor\nF()",
        "para i = 1 hasta 3\n    Intentar(Crear, [i])",
    ] {
        assert_eq!(
            run(&format!("{MEMORY}{source}\nescribir MemoriaEnUso()"))
                .lines()
                .last(),
            Some("0"),
            "{source}"
        );
    }
    // Lo que ya esperaba para guardarse antes de `Intentar` sigue ahí.
    assert_eq!(
        run(&format!(
            "{MEMORY}F()\n    Dos(Crear(1), 1)\nSumar(p, x, q)\n    retornar p.valor + q.valor\n\
             escribir Sumar(Crear(10), Intentar(F, []), Crear(20)), MemoriaEnUso()"
        )),
        "30 0\n"
    );
    // El préstamo terminó con su función: el dueño se puede cambiar.
    assert_eq!(
        run(&format!(
            "{MEMORY}Usar(r)\n    r.valor = 8\n    LanzarError(\"no\")\n\
             F()\n    p = Crear(1)\n    G()\n        Usar(PrestarMutable(p))\n    Intentar(G, [])\n    p.valor = p.valor + 1\n    escribir p.valor\nF()"
        )),
        "9\n"
    );

    let (_, result) = run_all(&format!(
        "{MEMORY}F()\n    p = Reservar(Entero32, 2)\n    LanzarError(\"no\")\nIntentar(F, [])"
    ));

    assert!(
        result
            .unwrap()
            .is_some_and(|notice| notice.contains("8 bytes")),
        "se avisa de la manual"
    );
}

#[test]
fn a_test_ends_alone() {
    let source = format!(
        "incluir \"clrs.lib.tst\"
{START}ProbarAviso()
    escribir \"uno\"
    EscribirError(\"dos\")
    escribir \"tres\"
    AfirmarIgual([\"uno\", \"tres\"], ObtenerSalida())
ProbarFin()
    Intentar(TerminarPrograma, [0])
ProbarAfirmacion()
    Falla()
        AfirmarIgual(1, 2)
    Intentar(Falla, [])
ProbarIntento()
    AfirmarIgual(NULO, Intentar(Retirar, [1, 2]))
    AfirmarIgual(\"Saldo insuficiente\", ObtenerError())
"
    );
    let program = compile(
        "/p/a.prueba.clrs",
        &source,
        &NoFiles,
        CompileOptions {
            tests: true,
            ..CompileOptions::default()
        },
    )
    .unwrap();
    let mut results = Vec::new();

    run_tests(&program, &TestSettings::default(), &mut |event| {
        if let TestEvent::Finished(result) = event {
            results.push((
                result.status,
                result.message.unwrap_or_default(),
                result.output,
            ));
        }
    })
    .unwrap();

    let told =
        |status, message: &str, output: &str| (status, message.to_owned(), output.to_owned());

    assert_eq!(
        results,
        [
            // Lo que escribió se ve todo en los resultados.
            told(TestStatus::Passed, "", "uno\ndos\ntres"),
            told(
                TestStatus::Errored,
                "La prueba no llegó a su final. Se terminó el programa con «TerminarPrograma(0)».",
                ""
            ),
            told(TestStatus::Failed, "Se esperaba  1\nSe obtuvo    2", ""),
            told(TestStatus::Passed, "", ""),
        ]
    );
}

/// Lo que ocurre en una ventana no cambia el error que todavía no consultó otra función.
#[test]
fn each_answer_to_an_event_has_its_own_error() {
    let played = play(
        "incluir \"clrs.lib.std\"
incluir \"clrs.lib.gui\"
Avisar(id)
    escribir \"al pulsar\", ObtenerError()
    Intentar(LanzarError, [\"el del botón\"])
    Establecer(\"texto\", \"texto\", \"Visto\")
    escribir ObtenerError()
Leer()
    dato = 0
    leer dato
    retornar dato
Ventana(\"v\", \"Prueba\")
Caja(\"c\", \"vertical\", 8)
Etiqueta(\"texto\", \"Nada\")
Boton(\"b\", \"Pulsar\")
Contener(\"v\", \"c\")
Anexar(\"c\", \"texto\")
Anexar(\"c\", \"b\")
Conectar(\"b\", \"clic\", Avisar)
Intentar(LanzarError, [\"el principal\"])
Mostrar(\"v\")
escribir ObtenerError()
escribir Intentar(Leer, []), ObtenerError()
",
        |person| {
            let window = person.window("Prueba");
            let start = "el principal\nNULO El programa pide un valor con «leer», pero la entrada ya terminó.\n";

            person.expect(start);
            person.click(window, Role::Button, "Pulsar");
            person.expect(&format!("{start}al pulsar NULO\nel del botón\n"));
            person.viewer.close(window);
        },
    );

    assert_eq!(played.error, None);
}

/// Las ventanas se cierran sin preguntar.
#[test]
fn a_program_with_windows_ends_when_asked() {
    let played = play(
        "incluir \"clrs.lib.std\"
incluir \"clrs.lib.gui\"
Salir(id)
    escribir \"salgo\"
    TerminarPrograma(5)
Cerrando(id)
    escribir \"no se pregunta\"
    retornar VERDAD
Ventana(\"v\", \"Prueba\")
Boton(\"b\", \"Salir\")
Contener(\"v\", \"b\")
Conectar(\"b\", \"clic\", Salir)
Conectar(\"v\", \"cerrar\", Cerrando)
Mostrar(\"v\")
",
        |person| {
            let window = person.window("Prueba");

            person.click(window, Role::Button, "Salir");
            person.expect("salgo\n");
        },
    );

    assert_eq!(played.output, "salgo\n");
    assert_eq!(
        played.error.as_deref(),
        Some("Se terminó el programa con «TerminarPrograma(5)».")
    );
}
