//! La firma de cada función: qué es, sus parámetros y lo que devuelve.

use std::io;

use clrsc::Sources;
use language_service::{Document, Position, explain, explain_call, suggest};

/// Un programa con otro archivo, `/p/otro.clrs`.
struct Other(&'static str);

impl Sources for Other {
    fn find(&self, path: &str) -> Option<String> {
        (path == "/p/otro.clrs").then(|| path.to_owned())
    }

    fn read(&self, _path: &str) -> io::Result<String> {
        Ok(self.0.to_owned())
    }
}

fn open(source: &str) -> Document {
    Document::open(Some("/p/a.clrs"), source, &Other(""))
}

const fn at(line: u32, column: u32) -> Position {
    Position { line, column }
}

/// La firma de cada función del documento, en orden.
fn signatures(document: &Document) -> Vec<String> {
    let source = document.text().as_str();

    source
        .lines()
        .zip(1..)
        .filter(|(line, _)| line.starts_with(|first: char| first.is_ascii_uppercase()))
        .filter(|(line, _)| line.ends_with(')'))
        .filter_map(|(line, number)| {
            let column = line.find('.').map_or(1, |dot| dot + 2);

            explain(document, at(number, u32::try_from(column).unwrap()))?.signature
        })
        .collect()
}

#[track_caller]
fn assert_signatures(source: &str, expected: &[&str]) {
    assert_eq!(signatures(&open(source)), expected, "{source}");
}

#[test]
fn a_function_returns_something_and_a_procedure_does_not() {
    assert_signatures(
        "\
incluir \"clrs.lib.mem\"
Persona
    edad: Entero32
    siguiente: Puntero
Persona.Crecer()
    este.edad = este.edad + 1
Persona.EsAdulta()
    retornar este.edad >= 18
Persona.Siguiente()
    retornar este.siguiente
Mostrar(titulo, valores[])
    escribir titulo, valores
Doble(n)
    retornar n * 2
",
        &[
            "Método Persona.Crecer()",
            "Método Persona.EsAdulta() → Lógico",
            "Método Persona.Siguiente() → Puntero o NULO",
            "Procedimiento Mostrar(titulo, valores[])",
            "Función Doble(n) → Número",
        ],
    );
}

#[test]
fn what_is_returned_comes_from_what_is_stored_and_from_the_calls() {
    assert_signatures(
        "\
incluir \"clrs.lib.std\"
Maximo2(A)
    m = A[0]
    para i = 1 hasta Longitud(A) - 1
        si A[i] > m
            m = A[i]
    retornar m
Matriz(n)
    M = []
    para i = 0 hasta n - 1
        M[i] = []
        M[i][0] = i
    retornar M
Celda(M)
    retornar M[1][0]
Partes(texto)
    B = Dividir(texto, \",\")
    Agregar(B, 5)
    retornar B[0]
Entrada()
    x = 0
    leer x
    retornar x
escribir Maximo2([\"a\", \"b\"]), Celda(Matriz(3))
",
        &[
            "Función Maximo2(A) → Cadena",
            "Función Matriz(n) → Arreglo",
            "Función Celda(M) → Número",
            "Función Partes(texto) → Número o Cadena",
            "Función Entrada() → Número, Cadena o Lógico",
        ],
    );
}

/// De una función de biblioteca que da un elemento se sabe lo que hay en el arreglo.
#[test]
fn an_element_is_what_was_stored_in_the_array() {
    assert_signatures(
        "\
incluir \"clrs.lib.std\"
Cima()
    pila = []
    Agregar(pila, \"a\")
    retornar Ultimo(pila)
Sacar()
    pila = [1, 2]
    retornar ExtraerUltimo(pila)
Celda(n)
    M = Rellenar([], Rellenar([], 0, n), n)
    retornar M[0][0]
Fila(n)
    retornar Ultimo(Rellenar([], [VERDAD], n))
Donde(A, x)
    retornar BuscarBinario(A, x)
Byte(texto)
    retornar CodificarUTF8(texto)[0]
Primero(ruta)
    B = LeerBytes(ruta)
    retornar B[0]
",
        &[
            "Función Cima() → Cadena o NULO",
            "Función Sacar() → Número o NULO",
            "Función Celda(n) → Número",
            "Función Fila(n) → Arreglo o NULO",
            "Función Donde(A, x) → Número",
            "Función Byte(texto) → Número",
            "Función Primero(ruta) → Número",
        ],
    );
}

/// Lo que recibe y devuelve la función de una que recorre un arreglo también se sabe.
#[test]
fn a_received_function_gets_the_elements() {
    assert_signatures(
        "\
incluir \"clrs.lib.std\"
Mismo(x)
    retornar x
Doble(n)
    retornar 2 * n
EsLargo(t)
    retornar Longitud(t) > 3
Juntar(a, b)
    retornar [a, b]
Mapas()
    retornar Mapear([\"a\"], Mismo)[0]
Dobles(A)
    retornar Mapear(A, Doble)[0]
Codigos()
    retornar Mapear([\"a\"], CodigoDeCaracter)[0]
Largos()
    retornar Filtrar([\"abcd\"], EsLargo)[0]
Total(A)
    retornar Reducir(A, Maximo, 0)
Pares()
    retornar Reducir([VERDAD], Juntar, NULO)
Hay(A)
    retornar Alguno(A, EsNumero)
Lugar(A)
    retornar IndiceSi(A, EsNumero)
Otra(A, f)
    retornar Mapear(A, f)[0]
",
        &[
            "Función Mismo(x) → Cadena",
            "Función Doble(n) → Número",
            "Función EsLargo(t) → Lógico",
            "Función Juntar(a, b) → Arreglo",
            "Función Mapas() → Cadena",
            "Función Dobles(A) → Número",
            "Función Codigos() → Número",
            "Función Largos() → Cadena",
            "Función Total(A) → Número",
            "Función Pares() → Arreglo o NULO",
            "Función Hay(A) → Lógico",
            "Función Lugar(A) → Número",
            "Función Otra(A, f) → Valor",
        ],
    );
}

/// Lo que recibe y devuelve la función de `Intentar`, que también da NULO.
#[test]
fn an_attempt_gives_what_its_function_returns() {
    assert_signatures(
        "\
incluir \"clrs.lib.std\"
Retirar(saldo, motivo)
    Asegurar(saldo > 0, motivo)
    retornar saldo - 1
Cobrar()
    retornar Intentar(Retirar, [5, \"luz\"])
Abrir(ruta)
    retornar Intentar(LeerArchivo, [ruta])
Avisar()
    EscribirError(ObtenerError())
Salir()
    TerminarPrograma(1)
Motivo()
    retornar ObtenerError()
Otra(f)
    retornar Intentar(f, [])
",
        &[
            "Función Retirar(saldo, motivo) → Número",
            "Función Cobrar() → Número o NULO",
            "Función Abrir(ruta) → Cadena o NULO",
            "Procedimiento Avisar()",
            "Procedimiento Salir()",
            "Función Motivo() → Cadena o NULO",
            "Función Otra(f) → Valor",
        ],
    );
}

/// Donde va una función se sugieren las que hay, sin paréntesis.
#[test]
fn only_functions_are_suggested_where_one_is_received() {
    let document = open(
        "incluir \"clrs.lib.std\"\nDoble(n)\n    retornar 2 * n\nSumar(a, b)\n    retornar a + b\ntotal = 1\nB = Mapear([1], )\nC = Reducir([1], , 0)\nD = Intentar(, [])\n",
    );
    let found = |line, column| -> Vec<String> {
        suggest(&document, at(line, column))
            .into_iter()
            .inspect(|suggestion| assert_eq!(suggestion.arguments, None))
            .map(|suggestion| suggestion.label)
            .collect()
    };
    let (mapped, reduced) = (found(7, 17), found(8, 18));
    let has = |names: &[String], name: &str| names.iter().any(|known| known == name);

    // También las de la biblioteca, si admiten lo que se les da.
    assert!(
        has(&mapped, "Doble") && has(&mapped, "Absoluto"),
        "{mapped:?}"
    );
    assert!(
        has(&reduced, "Sumar") && has(&reduced, "Maximo"),
        "{reduced:?}"
    );
    for name in ["Sumar", "Maximo", "PI", "total", "B"] {
        assert!(!has(&mapped, name), "{name}");
    }
    assert!(!has(&reduced, "Doble") && !has(&reduced, "Absoluto"));

    // `Intentar` admite cualquiera.
    let attempted = found(9, 14);

    for name in ["Doble", "Sumar", "LeerArchivo", "Maximo"] {
        assert!(has(&attempted, name), "{name}");
    }
    assert!(!has(&attempted, "total"));
}

/// Un archivo de funciones que usan otros: nadie las llama en él.
#[test]
fn without_calls_a_parameter_is_what_its_use_asks_for() {
    assert_signatures(
        "\
incluir \"clrs.lib.std\"
Fibonacci(n)
    si n <= 1
        retornar n
    retornar Fibonacci(n - 1) + Fibonacci(n - 2)
Ordenada(A)
    A[0] = 1
    retornar A
Igual(A[])
    retornar A
Saludo(nombre)
    retornar \"Hola, \" + nombre
Sumar(a, b)
    retornar a + b
Mismo(x)
    retornar x
Aplicar(f, x)
    retornar f(x)
",
        &[
            "Función Fibonacci(n) → Número",
            "Función Ordenada(A) → Arreglo",
            "Función Igual(A[]) → Arreglo",
            "Función Saludo(nombre) → Cadena",
            "Función Sumar(a, b) → Número o Cadena",
            "Función Mismo(x) → Valor",
            "Función Aplicar(f, x) → Valor",
        ],
    );
}

/// Lo que no se sabe de una llamada no tapa lo que dicen las demás.
#[test]
fn an_unknown_argument_does_not_hide_the_known_ones() {
    assert_signatures(
        "\
Mayor(A)
    retornar A[0]
Probar(caso)
    escribir Mayor(caso)
escribir Mayor([1, 2])
",
        &["Función Mayor(A) → Número", "Procedimiento Probar(caso)"],
    );
}

/// Una función que puede terminar sin `retornar` da NULO.
#[test]
fn a_function_that_can_reach_its_end_also_returns_null() {
    assert_signatures(
        "\
incluir \"clrs.lib.std\"
Buscar(A, x)
    para i = 0 hasta 9
        si A[i] == x
            retornar i
Signo(n)
    si n > 0
        retornar 1
    sino si n < 0
        retornar -1
    sino
        retornar 0
Raiz(n)
    si n >= 0
        retornar RaizCuadrada(n)
    LanzarError(\"no\")
Esperar(n)
    mientras VERDAD
        si n > 3
            retornar n
        n = n + 1
",
        &[
            "Función Buscar(A, x) → Número o NULO",
            "Función Signo(n) → Número",
            "Función Raiz(n) → Número",
            "Función Esperar(n) → Número",
        ],
    );
}

#[test]
fn memory_is_followed_through_its_pointers() {
    assert_signatures(
        "\
incluir \"clrs.lib.mem\"
Nodo
    clave: Caracter
    siguiente: Puntero
Crear(clave)
    p = Reservar(Nodo)
    si p == NULO
        retornar NULO
    p.clave = clave
    retornar p
Avanzar(p, n)
    retornar p + n
Leer(p)
    retornar *p
Distancia(p, q)
    retornar q - p
Clave(p)
    retornar p.siguiente.clave
datos = ReservarConPropiedad(Logico, 4)
escribir Leer(datos), Distancia(datos, Avanzar(datos, 2))
",
        &[
            "Función Crear(clave) → Puntero o NULO",
            "Función Avanzar(p, n) → Puntero",
            "Función Leer(p) → Lógico",
            "Función Distancia(p, q) → Número",
            "Función Clave(p) → Cadena",
        ],
    );
}

/// Mientras se escribe, el resto del programa puede no estar bien.
#[test]
fn a_program_with_errors_still_has_its_signatures() {
    assert_signatures(
        "Doble(n)\n    retornar n * 2\nTriple(n)\n    retornar n * (3\nx = = Doble(\n",
        &["Función Doble(n) → Número", "Función Triple(n) → Número"],
    );
}

#[test]
fn an_explanation_goes_from_the_signature_to_the_place() {
    let document = Document::open(
        Some("/p/a.clrs"),
        "incluir \"clrs.lib.mem\"\nincluir \"./otro.clrs\"\nPropia()\n    escribir Ajena(1)\nPropia()\np = Reservar(Entero32)\nLiberar(p)\n",
        &Other("\nAjena(n)\n    retornar n\n"),
    );
    let explained = |line, column| {
        let explanation = explain(&document, at(line, column)).expect("hay algo");

        (
            explanation.signature.expect("es una función"),
            explanation.documentation,
        )
    };

    assert_eq!(
        explained(5, 1),
        (
            "Procedimiento Propia()".to_owned(),
            "Definición: procedimiento definido en este documento, línea 3, columna 1.".to_owned()
        )
    );
    assert_eq!(
        explained(4, 14),
        (
            "Función Ajena(n) → Número".to_owned(),
            "Devuelve: **Número**.\n\nDefinición: otro.clrs, línea 2, columna 1.".to_owned()
        )
    );

    let (signature, documentation) = explained(6, 5);

    assert_eq!(
        signature,
        "Función Reservar(tipo, cantidad) → Puntero o NULO"
    );
    assert!(documentation.starts_with("Reserva un bloque de memoria"));
    assert!(
        documentation.ends_with("\n\nDevuelve: **Puntero o NULO**.\n\nBiblioteca: `clrs.lib.mem`.")
    );

    let (signature, documentation) = explained(7, 1);

    assert_eq!(signature, "Procedimiento Liberar(bloque)");
    assert!(!documentation.contains("Devuelve:"));
}

/// Lo mismo se lee en la explicación, en la sugerencia y al escribir la llamada.
#[test]
fn every_help_says_the_same() {
    let document = open("Sumar(numero, n)\n    retornar numero - n\nx = Sumar(1, 2)\n");
    let explanation = explain(&document, at(3, 6)).expect("es una función");
    let call = explain_call(&document, at(3, 14)).expect("se está llamando");
    let suggestions = suggest(&document, at(3, 6));
    let suggestion = suggestions
        .iter()
        .find(|suggestion| suggestion.label == "Sumar")
        .expect("se ofrece");

    assert_eq!(explanation.signature.as_ref(), Some(&call.signature));
    assert_eq!(explanation.documentation, call.documentation);
    assert_eq!(explanation.documentation, suggestion.documentation);
    // Junto a su nombre no se repite nada.
    assert_eq!(suggestion.detail, "");

    // El lugar de cada parámetro no se confunde con la «n» de «Función».
    let units: Vec<_> = call.signature.encode_utf16().collect();
    let places: Vec<_> = call
        .parameters
        .iter()
        .map(|parameter| {
            String::from_utf16(&units[parameter.place.start as usize..parameter.place.end as usize])
                .unwrap()
        })
        .collect();

    assert_eq!(places, ["numero", "n"]);
    assert_eq!(call.active, 1);
}

/// El panel de las sugerencias es estrecho, y VS Code corta el código que no cabe.
#[test]
fn a_long_signature_is_suggested_in_several_lines() {
    let document =
        open("incluir \"clrs.lib.std\"\nincluir \"clrs.lib.mem\"\nincluir \"clrs.lib.tst\"\n\n");
    let suggestions = suggest(&document, at(4, 1));

    for (name, signature) in [
        ("PI", "Función PI() → Número"),
        ("Longitud", "Función Longitud(estructura)\n    → Número"),
        ("ObtenerSalida", "Función ObtenerSalida()\n    → Arreglo"),
        (
            "Reservar",
            "Función Reservar(\n    tipo,\n    cantidad\n) → Puntero o NULO",
        ),
        ("Liberar", "Procedimiento Liberar(\n    bloque\n)"),
    ] {
        let suggestion = suggestions
            .iter()
            .find(|suggestion| suggestion.label == name)
            .expect("se ofrece");

        assert_eq!(suggestion.signature.as_deref(), Some(signature));
    }
}

#[test]
fn a_method_of_several_structures_lists_them() {
    let document = open(
        "\
incluir \"clrs.lib.mem\"
Gato
    vidas: Entero32
Perro
    edad: Entero32
Gato.Ver(a)
    retornar este.vidas
Perro.Ver(a)
    escribir a
Mirar(x)
    x.Ver(1)
",
    );
    let explanation = explain(&document, at(11, 7)).expect("es un método");

    assert_eq!(explanation.signature.as_deref(), Some("Método Ver(a)"));
    assert_eq!(
        explanation.documentation,
        "Método de 2 estructuras:\n\n- `Método Gato.Ver(a) → Número`. Definición: método definido en este documento, línea 6, columna 6.\n- `Método Perro.Ver(a)`. Definición: método definido en este documento, línea 8, columna 7."
    );
}

/// El resultado no puede depender del orden en que se guardan las cosas por dentro.
#[test]
fn the_answer_is_always_the_same() {
    let source = "\
incluir \"clrs.lib.mem\"
Mover(p, n)
    q = NULO
    q = p
    q = q + n
    retornar q - 1
Mezcla(a, b)
    si a
        retornar b
    retornar a + b
escribir Mover(Reservar(Entero32, 3), 1), Mezcla(1, \"x\"), Mezcla(NULO, [2])
";
    let first = signatures(&open(source));

    for _ in 0..20 {
        assert_eq!(signatures(&open(source)), first);
    }
}
