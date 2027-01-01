//! Lo que el editor de la 3.0.0 hacía mal y aquí funciona. La ayuda de las funciones está en `signatures.rs`, y lo demás, que es igual,
//! se comprueba en `testkit`.

use std::io;

use clrsc::Sources;
use language_service::{Document, Position, caller_at, explain, outgoing_calls};

struct NoFiles;

impl Sources for NoFiles {
    fn find(&self, _path: &str) -> Option<String> {
        None
    }

    fn read(&self, _path: &str) -> io::Result<String> {
        Err(io::ErrorKind::NotFound.into())
    }
}

fn open(source: &str) -> Document {
    Document::open(Some("/p/a.clrs"), source, &NoFiles)
}

const fn at(line: u32, column: u32) -> Position {
    Position { line, column }
}

/// La 3.0.0 fallaba por dentro, y el editor se quedaba sin ningún aviso.
#[test]
fn two_blocks_can_have_a_function_with_the_same_name() {
    let document = open(
        "si VERDAD\n    F()\n        retornar 1\n    escribir F()\nsi VERDAD\n    F()\n        retornar 2\n    escribir F()\nNadie()\n    retornar 1\n",
    );
    let codes: Vec<_> = document
        .warnings()
        .iter()
        .map(|warning| warning.code)
        .collect();

    assert!(document.is_correct());
    assert_eq!(codes, ["CLRS_UNUSED_FUNCTION"]);
}

/// La 3.0.0 enseñaba el nivel principal sin sus llamadas.
#[test]
fn the_program_says_whom_it_calls() {
    let document = open("escribir Doble(2) + Doble(3)\nDoble(n)\n    retornar n * 2\n");
    let program = caller_at(&document, at(1, 1)).expect("es el programa");
    let calls = outgoing_calls(&document, &program.name);

    assert!(!program.is_function);
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].other.name, "Doble");
    assert_eq!(calls[0].places.len(), 2);
}

/// La 3.0.0 sólo lo decía si el programa incluía otros archivos.
/// Después de `Asegurar` se sabe que su condición se cumple, y después de `TerminarPrograma` no hay nada.
#[test]
fn what_is_ensured_is_known() {
    for (line, warns) in [
        ("Asegurar(p != NULO, \"no hay memoria\")", false),
        ("Asegurar(p == NULO, \"ya hay memoria\")", true),
        ("Asegurar(x == 1 y p == NULO, \"no\")", true),
        ("Asegurar(x == 1 o p == NULO, \"no\")", false),
        (
            "si x == 1\n    Liberar(p)\nsino\n    TerminarPrograma(1)",
            true,
        ),
        (
            "si x == 1\n    Liberar(p)\nsino\n    EscribirError(\"no\")",
            false,
        ),
    ] {
        let source = format!(
            "incluir \"clrs.lib.std\"\nincluir \"clrs.lib.mem\"\nx = 1\np = Reservar(Entero32, 1)\n{line}\n*p = 5\nLiberar(p)\n"
        );
        let document = open(&source);

        assert_eq!(
            document
                .warnings()
                .iter()
                .any(|warning| warning.code.starts_with("CLRS_MEMORY")),
            warns,
            "{line}"
        );
    }
}

#[test]
fn a_memory_warning_says_where_it_began() {
    let document =
        open("incluir \"clrs.lib.mem\"\np = Reservar(Entero32)\nLiberar(p)\nescribir p[0]\n");
    let [warning] = document.warnings() else {
        panic!("hay un aviso");
    };

    assert_eq!(warning.code, "CLRS_MEMORY_ENDED");
    assert_eq!(warning.related[0].message, "Aquí se liberó.");
    assert_eq!(
        warning.related[0].location.map(|place| place.start_line),
        Some(3)
    );
}

/// La 3.0.0 decía «a este método de undefined».
#[test]
fn a_method_without_a_body_already_knows_its_structure() {
    let document = open("incluir \"clrs.lib.mem\"\nNodo\n    clave: Entero32\nNodo.Ver()\n    \n");
    let suggestions = language_service::suggest(&document, at(5, 5));
    let receiver = suggestions
        .iter()
        .find(|suggestion| suggestion.label == "este")
        .expect("se puede usar «este»");

    assert!(receiver.documentation.ends_with("este método de Nodo."));
}

/// Los nombres de JavaScript no son de CLRS.
#[test]
fn a_name_of_javascript_is_like_any_other() {
    assert_eq!(explain(&open("x = parseInt\n"), at(1, 6)), None);
}
