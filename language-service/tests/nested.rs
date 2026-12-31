//! El editor con estructuras que van dentro de otras: `nacimiento: Fecha`.

use std::io;

use clrsc::Sources;
use language_service::{
    Document, Position, correct, definitions, explain, outline, references, rename, suggest,
};

struct Files;

const DATES: &str = "incluir \"clrs.lib.mem\"\nHora\n    minuto: Entero8\n\nHora.Leer()\n    retornar este.minuto\n";

impl Sources for Files {
    fn find(&self, path: &str) -> Option<String> {
        (path == "/p/hora.clrs").then(|| path.to_owned())
    }

    fn read(&self, path: &str) -> io::Result<String> {
        if path == "/p/hora.clrs" {
            Ok(DATES.to_owned())
        } else {
            Err(io::ErrorKind::NotFound.into())
        }
    }
}

const PEOPLE: &str = r#"incluir "clrs.lib.mem"
incluir "./hora.clrs"

Fecha
    dia: Entero8
    hora: Hora

Fecha.Ver()
    escribir este.dia

Persona
    edad: Entero32
    nacimiento: Fecha

"#;

/// Abre un programa y da la posición de «|», que no es parte de él.
fn open(rest: &str) -> (Document, Position) {
    open_whole(&format!("{PEOPLE}{rest}"))
}

fn open_whole(source: &str) -> (Document, Position) {
    let before = source.split('|').next().unwrap();
    let position = Position {
        line: u32::try_from(before.matches('\n').count() + 1).unwrap(),
        column: u32::try_from(before.rsplit('\n').next().unwrap().chars().count() + 1).unwrap(),
    };

    (
        Document::open(Some("/p/a.clrs"), &source.replacen('|', "", 1), &Files),
        position,
    )
}

fn labels(source: &str) -> Vec<String> {
    let (document, position) = open(source);

    suggest(&document, position)
        .into_iter()
        .map(|suggestion| suggestion.label)
        .collect()
}

fn warnings(source: &str) -> Vec<(String, String)> {
    let (document, _) = open(source);

    assert!(document.is_correct(), "{source}");
    document
        .warnings()
        .iter()
        .filter(|warning| warning.code.starts_with("CLRS_MEMORY"))
        .map(|warning| (warning.code.to_owned(), warning.message.clone()))
        .collect()
}

#[test]
fn the_type_of_a_field_can_be_another_structure() {
    let types = labels("Casa\n    calle: |\n");

    for name in ["Entero32", "Puntero", "Fecha", "Persona", "Hora"] {
        assert!(types.iter().any(|label| label == name), "{name}: {types:?}");
    }
    assert!(!types.iter().any(|label| label == "Casa"));

    // Una que ya la lleva dentro no puede ir dentro de ella.
    let (document, position) = open_whole(
        &PEOPLE
            .replace("    dia: Entero8\n", "    dia: |\n")
            .replace("|\n    hora: Hora", "|\n    otra: Entero8"),
    );
    let types: Vec<_> = suggest(&document, position)
        .into_iter()
        .map(|suggestion| suggestion.label)
        .collect();

    assert!(types.contains(&"Hora".to_owned()));
    assert!(!types.contains(&"Persona".to_owned()));
    assert!(!types.contains(&"Fecha".to_owned()));
}

#[test]
fn a_type_that_is_almost_right_is_corrected() {
    for (written, expected) in [("fecha", "Fecha"), ("entero32", "Entero32")] {
        let (document, position) = open(&format!("Casa\n    calle: {written}|\n"));
        let corrections = correct(&document, position, position);

        assert_eq!(document.errors().len(), 1, "{written}");
        assert!(
            corrections
                .iter()
                .any(|correction| correction.edits.iter().any(|edit| edit.text == expected)),
            "{written}: {corrections:?}"
        );
    }
}

#[test]
fn what_goes_inside_is_known_after_each_dot() {
    for (source, expected) in [
        ("p = Reservar(Persona)\np.|\n", &["edad", "nacimiento"][..]),
        (
            "p = Reservar(Persona)\np.nacimiento.|\n",
            &["Ver", "dia", "hora"],
        ),
        (
            "p = Reservar(Persona)\np.nacimiento.hora.|\n",
            &["Leer", "minuto"],
        ),
        (
            "p = Reservar(Persona)\nf = p.nacimiento\nf.|\n",
            &["Ver", "dia", "hora"],
        ),
        (
            "Dar(p)\n    retornar p.nacimiento\n\nx = Dar(Reservar(Persona))\nx.|\n",
            &["Ver", "dia", "hora"],
        ),
    ] {
        let mut found = labels(source);

        found.sort();
        assert_eq!(found, expected, "{source}");
    }
}

#[test]
fn a_structure_says_what_it_measures_with_what_goes_inside() {
    let (document, position) = open("x = Reservar(Per|sona)\n");
    let explained = explain(&document, position).unwrap();

    assert_eq!(
        explained.signature.as_deref(),
        Some("Persona\n    edad: Entero32\n    nacimiento: Fecha")
    );
    assert!(
        explained.documentation.contains("Cada una ocupa 8 bytes."),
        "{}",
        explained.documentation
    );

    // Sobre el tipo de un campo se explica la estructura, y sobre el campo, su tipo.
    let (document, position) = open("Casa\n    calle: Fe|cha\n");
    let explained = explain(&document, position).unwrap();

    assert_eq!(
        explained.signature.as_deref(),
        Some("Fecha\n    dia: Entero8\n    hora: Hora")
    );
    assert!(explained.documentation.contains("Cada una ocupa 2 bytes."));

    let (document, position) = open("p = Reservar(Persona)\np.nacim|iento.dia = 1\n");

    assert_eq!(
        explain(&document, position).unwrap().signature.as_deref(),
        Some("nacimiento: Fecha")
    );

    // Mientras se escribe puede haber una que se lleve a sí misma: no se sabe cuánto ocupa.
    let (document, position) =
        open_whole("incluir \"clrs.lib.mem\"\n\nA\n    b: B\n\nB\n    a: A\n\nx = Reservar(|A)\n");

    assert!(
        !explain(&document, position)
            .unwrap()
            .documentation
            .contains("ocupa")
    );
}

#[test]
fn the_type_of_a_field_is_one_more_use_of_the_structure() {
    let (document, position) = open("x = Reservar(Fe|cha)\n");
    let lines = |document: &Document, places: Vec<clrsc::Location>| -> Vec<u32> {
        let mut lines: Vec<_> = places
            .into_iter()
            .filter(|place| place.file == clrsc::FileId::MAIN)
            .map(|place| place.start_line)
            .collect();

        assert!(document.is_correct());
        lines.sort_unstable();
        lines
    };

    assert_eq!(lines(&document, definitions(&document, position)), [4]);
    assert_eq!(
        lines(&document, references(&document, position, true)),
        [4, 8, 13, 15]
    );
    assert_eq!(
        lines(
            &document,
            rename(&document, position, "Dia").unwrap().places
        ),
        [4, 8, 13, 15]
    );

    let (document, position) = open("Casa\n    calle: Fec|ha\n");

    assert_eq!(lines(&document, definitions(&document, position)), [4]);
    assert!(
        outline(&document)
            .iter()
            .find(|item| item.name == "Persona")
            .unwrap()
            .children
            .iter()
            .any(|field| field.name == "nacimiento" && field.detail == "Fecha")
    );
}

/// Dos estructuras tienen un campo con el mismo nombre: se cambia el de la que va dentro.
#[test]
fn a_field_of_what_goes_inside_is_renamed_alone() {
    let (document, position) = open(
        "Otra\n    dia: Entero8\n\np = Reservar(Persona)\np.nacimiento.d|ia = 1\nq = Reservar(Otra)\nq.dia = 2\n",
    );
    let mut lines: Vec<_> = rename(&document, position, "jornada")
        .unwrap()
        .places
        .into_iter()
        .map(|place| place.start_line)
        .collect();

    lines.sort_unstable();
    assert_eq!(lines, [5, 9, 19]);
}

#[test]
fn memory_warnings_follow_what_goes_inside() {
    for (source, code, message) in [
        (
            "p = Reservar(Persona)\nf = p.nacimiento\nLiberar(p)\nescribir f.dia\n",
            "CLRS_MEMORY_ENDED",
            "«f» apunta a un bloque que se liberó en la línea 17.",
        ),
        (
            "p = Reservar(Persona)\nf = p.nacimiento\nescribir f.edad\n",
            "CLRS_MEMORY_MEMBER",
            "«f» apunta a una estructura «Fecha», que no tiene el campo «edad».",
        ),
        (
            "p = ReservarConPropiedad(Persona)\nf = p.nacimiento\n",
            "CLRS_MEMORY_LOOSE",
            "«p» tiene la propiedad de su bloque, y no da punteros a sus elementos, que podrían usarse después de \
             liberarlo. Usa sus campos, como en «p.nacimiento.dia».",
        ),
        (
            "Mirar(f)\n    escribir f.dia\n\np = ReservarConPropiedad(Persona)\nr = Prestar(p)\nMirar(r.nacimiento)\n",
            "CLRS_MEMORY_LOOSE",
            "«r» es un préstamo, y no da punteros a sus elementos, que podrían usarse después de liberarlo. Usa sus \
             campos, como en «r.nacimiento.dia».",
        ),
        (
            "p = ReservarConPropiedad(Persona)\nr = Prestar(p)\nr.nacimiento.dia = 1\n",
            "CLRS_MEMORY_READ_ONLY",
            "«r» es un préstamo de lectura, que no permite cambiar el bloque. Para eso está «PrestarMutable».",
        ),
        (
            "p = Reservar(Persona)\nLiberar(p.nacimiento)\n",
            "CLRS_MEMORY_INNER",
            "«Liberar» necesita un bloque entero, y «p.nacimiento» es una estructura que va dentro de otra.",
        ),
        (
            "p = Reservar(Persona)\nf = p.nacimiento\nf = Redimensionar(f, 2)\n",
            "CLRS_MEMORY_INNER",
            "«Redimensionar» necesita un bloque entero, y «f» es una estructura que va dentro de otra.",
        ),
        (
            "p = Reservar(Persona)\np.nacimiento.dia = 300\n",
            "CLRS_MEMORY_MISFIT",
            "«Entero8» guarda enteros de -128 a 127, y recibió 300.",
        ),
    ] {
        assert_eq!(
            warnings(source),
            [(code.to_owned(), message.to_owned())],
            "{source}"
        );
    }

    for source in [
        "p = Reservar(Persona)\nf = p.nacimiento\nf.dia = 1\nf.Ver()\nf.hora.minuto = 2\nescribir f.hora.Leer(), Direccion(p.nacimiento).dia\nLiberar(p)\n",
        "p = ReservarConPropiedad(Persona)\np.nacimiento.dia = 1\np.nacimiento.Ver()\nq = Clonar(p)\nCopiarMemoria(p.nacimiento, q.nacimiento, 1)\n",
        "v = Reservar(Persona, 3)\nv[1].nacimiento.hora.minuto = 5\nf = v[1].nacimiento\nescribir f.hora.minuto\nLiberar(v)\n",
        "Persona.Nacer()\n    este.nacimiento.dia = 1\n    este.nacimiento.Ver()\n\np = ReservarConPropiedad(Persona)\np.Nacer()\n",
    ] {
        assert_eq!(warnings(source), [], "{source}");
    }
}
