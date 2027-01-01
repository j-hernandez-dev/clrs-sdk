//! Las estructuras que van dentro de otras: `nacimiento: Fecha`. La 3.0.0 no las tenía, así que no hay con qué compararlas. Se
//! comprueba lo que dice `docs/libraries/memory.md` y, con programas al azar, que cada campo guarda lo suyo y nada más.

use std::collections::HashMap;
use std::fmt::Write;
use std::io;

use bytecode::Instruction;
use clrs_vm::{Console, Environment};
use clrsc::{CompileOptions, Sources, compile};

const DATES: &str = r#"incluir "clrs.lib.mem"

Fecha
    dia: Entero8
    mes: Entero8
    anio: Entero16

Fecha.Ver()
    escribir este.dia, "/", este.mes, "/", este.anio

Fecha.Poner(d, m, a)
    este.dia = d
    este.mes = m
    este.anio = a

Boda
    letra: Caracter
    cuando: Fecha

Persona
    edad: Entero32
    nacimiento: Fecha
    boda: Boda
    datos: Puntero

"#;

struct Files(Vec<(String, String)>);

impl Sources for Files {
    fn find(&self, path: &str) -> Option<String> {
        self.0
            .iter()
            .find(|(known, _)| known == path)
            .map(|(known, _)| known.clone())
    }

    fn read(&self, path: &str) -> io::Result<String> {
        self.0
            .iter()
            .find(|(known, _)| known == path)
            .map(|(_, source)| source.clone())
            .ok_or_else(|| io::ErrorKind::NotFound.into())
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

fn program_of(source: &str, files: &Files) -> bytecode::Program {
    let program = compile("/p/a.clrs", source, files, CompileOptions::default())
        .unwrap_or_else(|failure| panic!("no compila: {failure:?}\n{source}"));

    // Guardarlo y leerlo no cambia nada.
    bytecode::Program::from_bytes(&program.to_bytes()).unwrap()
}

/// Lo que escribe un programa y, si se detiene, por qué.
fn run_with(source: &str, files: &Files) -> (String, Option<String>) {
    let program = program_of(source, files);
    let mut console = Written::default();
    let error = clrs_vm::run(&program, Environment::new(&mut console))
        .err()
        .map(|error| error.message);

    (console.0, error)
}

/// Lo que escribe un programa que usa las fechas.
fn output(rest: &str) -> String {
    let (output, error) = run_with(&format!("{DATES}{rest}"), &Files(Vec::new()));

    assert_eq!(error, None, "{rest}");
    output
}

fn error(rest: &str) -> String {
    run_with(&format!("{DATES}{rest}"), &Files(Vec::new()))
        .1
        .unwrap_or_else(|| panic!("no se detiene: {rest}"))
}

#[test]
fn an_inner_structure_is_part_of_its_block() {
    let used = output(
        r#"p = Reservar(Persona)
p.nacimiento.dia = 5
p.nacimiento.mes = 12
p.nacimiento.anio = 1999
p.nacimiento.Ver()
p.boda.cuando.Poner(1, 2, 2020)
p.boda.cuando.Ver()
f = p.nacimiento
f.dia = 6
f.Poner(f.dia + 1, f.mes, f.anio)
p.nacimiento.Ver()
CopiarMemoria(f, p.boda.cuando, 1)
p.nacimiento.Ver()
escribir CompararMemoria(p.nacimiento, p.boda.cuando, 1), " ", f == p.nacimiento, " ", f == p.boda.cuando
anio = Direccion(p.boda.cuando.anio)
*anio = 2021
escribir p.boda.cuando.anio, " ", (*p).boda.cuando.anio, " ", (*f).dia, " ", p.nacimiento == Direccion(p.nacimiento)
Liberar(p)
"#,
    );

    assert_eq!(
        used,
        "5 / 12 / 1999\n1 / 2 / 2020\n7 / 12 / 1999\n1 / 2 / 2020\n0   VERDAD   FALSO\n2021   2021   1   VERDAD\n"
    );
}

/// Como en C: cada estructura empieza en un múltiplo del mayor de sus campos y conserva su hueco del final.
#[test]
fn its_size_and_its_fields_are_those_of_c() {
    assert_eq!(
        output(
            "escribir Tamano(Fecha), Tamano(Boda), Tamano(Persona), Alineacion(Fecha), Alineacion(Boda), Alineacion(Persona)\n\
             escribir Desplazamiento(Persona.nacimiento), Desplazamiento(Persona.boda), Desplazamiento(Persona.datos)\n\
             escribir Desplazamiento(Persona.boda.cuando), Desplazamiento(Persona.boda.cuando.anio)\n"
        ),
        "4 8 24 2 4 8\n4 8 16\n12 14\n"
    );
}

#[test]
fn every_element_of_a_block_has_its_own() {
    assert_eq!(
        output(
            "v = ReservarEnCero(Persona, 3)\n\
             para i = 0 hasta 2\n    v[i].nacimiento.dia = i\n    v[i].boda.cuando.Poner(i * 2, i, 2000 + i)\n\
             v = Redimensionar(v, 5)\n\
             para i = 0 hasta 2\n    escribir v[i].nacimiento.dia, v[i].nacimiento.mes\n    v[i].boda.cuando.Ver()\n\
             q = v + 1\n\
             escribir (*q).boda.cuando.anio, q.boda.cuando.dia\n\
             Liberar(v)\nescribir MemoriaEnUso()\n"
        ),
        "0 0\n0 / 0 / 2000\n1 0\n2 / 1 / 2001\n2 0\n4 / 2 / 2002\n2001 2\n0\n"
    );
}

/// `cita` es una fecha en una estructura y un puntero en otra: a cuál lleva `x.cita` sólo se sabe al ejecutar.
#[test]
fn a_field_may_be_a_pointer_in_another_structure() {
    assert_eq!(
        output(
            "Dentro\n    cita: Fecha\n\nFuera\n    cita: Puntero\n\n\
             Mostrar(x)\n    x.cita.dia = x.cita.dia + 1\n    x.cita.Ver()\n\n\
             a = Reservar(Dentro)\nb = Reservar(Fuera)\nb.cita = Reservar(Fecha)\n\
             a.cita.Poner(1, 1, 1)\nb.cita.Poner(2, 2, 2)\nMostrar(a)\nMostrar(b)\n\
             Liberar(b.cita)\nLiberar(b)\nLiberar(a)\nescribir MemoriaEnUso()\n"
        ),
        "2 / 1 / 1\n3 / 2 / 2\n0\n"
    );
}

#[test]
fn a_structure_of_an_included_file_can_go_inside() {
    let files = Files(vec![(
        "/p/fecha.clrs".to_owned(),
        "incluir \"clrs.lib.mem\"\nFecha\n    dia: Entero8\n\nFecha.Doble()\n    retornar este.dia * 2\n"
            .to_owned(),
    )]);
    let source = "incluir \"clrs.lib.mem\"\nincluir \"./fecha.clrs\"\n\nPersona\n    nacimiento: Fecha\n\n\
                  p = Reservar(Persona)\np.nacimiento.dia = 4\nescribir p.nacimiento.Doble()\nLiberar(p)\n";

    assert_eq!(run_with(source, &files), ("8\n".to_owned(), None));
}

/// Un bloque con dueño termina con lo que posee, también lo que cuelga de lo que lleva dentro.
#[test]
fn an_owned_block_owns_what_hangs_from_its_inner_structures() {
    assert_eq!(
        output(
            "Lista\n    inicio: Puntero\n    total: Entero32\n\nCaja\n    precio: Real64\n    lista: Lista\n\n\
             Usar()\n\
             \x20   c = ReservarConPropiedad(Caja)\n\
             \x20   c.precio = 1.5\n    c.lista.total = 3\n\
             \x20   c.lista.inicio = ReservarConPropiedad(Entero32, 3)\n\
             \x20   c.lista.inicio[1] = 7\n\
             \x20   d = Clonar(c)\n    d.lista.inicio[1] = 8\n\
             \x20   escribir c.lista.inicio[1], d.lista.inicio[1], d.lista.total\n\
             \x20   suelto = Transferir(d.lista.inicio)\n\
             \x20   escribir suelto[1], d.lista.inicio == NULO\n\
             \x20   r = PrestarMutable(c)\n    r.lista.total = 4\n    FinalizarPrestamo(r)\n\
             \x20   escribir c.lista.total\n\
             \x20   retornar Transferir(c)\n\n\
             c = Usar()\nescribir c.lista.inicio[1], MemoriaEnUso() > 0\nLiberar(c)\nescribir MemoriaEnUso()\n"
        ),
        "7 8 3\n8 VERDAD\n4\n7 VERDAD\n0\n"
    );
}

#[test]
fn a_mistake_says_what_to_do() {
    for (source, expected) in [
        (
            "p = Reservar(Persona)\nescribir p.boda.cuando.dia",
            "«p.boda.cuando.dia» no tiene ningún valor todavía.",
        ),
        (
            "p = Reservar(Persona)\nf = p.nacimiento\nLiberar(p)\nf.dia = 1",
            "«f» apunta a un bloque que se liberó en la línea",
        ),
        (
            "p = Reservar(Persona)\nLiberar(p.nacimiento)",
            "«Liberar» necesita el comienzo del bloque, y recibió un puntero a su campo «nacimiento».",
        ),
        (
            "p = Reservar(Persona)\nf = p.boda.cuando\nf = Redimensionar(f, 2)",
            "recibió un puntero a su campo «boda.cuando».",
        ),
        (
            "p = Reservar(Persona)\nescribir p.nacimiento[0]",
            "«p.nacimiento[0]» es una estructura «Fecha» entera.",
        ),
        (
            "p = Reservar(Persona)\nescribir p.nacimiento[1].dia",
            "«p.nacimiento» apunta sólo al campo «nacimiento»: no llega a los demás.",
        ),
        (
            "p = Reservar(Fecha)\np.boda.cuando.dia = 1",
            "«p» apunta a una estructura «Fecha», que no tiene el campo «boda».",
        ),
        (
            "p = Reservar(Puntero)\n*p = NULO\nescribir (*p).nacimiento.dia",
            "«*p» vale NULO: no apunta a ninguna estructura, y no tiene el campo «nacimiento».",
        ),
        (
            "p = ReservarConPropiedad(Persona)\nf = p.nacimiento",
            "«p» tiene la propiedad de su bloque, y no da punteros a sus elementos, que podrían usarse después de \
             liberarlo. Usa sus campos, como en «p.nacimiento.dia».",
        ),
        (
            "p = ReservarConPropiedad(Persona)\nr = Prestar(p)\nr.nacimiento.dia = 3",
            "es un préstamo de lectura",
        ),
        (
            "p = ReservarConPropiedad(Persona)\nr = Prestar(p.nacimiento)",
            "«Prestar» necesita el comienzo del bloque",
        ),
        (
            "Lista\n    inicio: Puntero\n\nCaja\n    lista: Lista\n\nc = Reservar(Caja)\na = \
             ReservarConPropiedad(Entero8)\nc.lista.inicio = a",
            "Un bloque de la memoria manual no puede ser dueño de otro",
        ),
        (
            "p = Reservar(Persona)\nq = Reservar(Boda)\nCopiarMemoria(p.nacimiento, q, 1)",
            "necesita dos bloques del mismo tipo, y recibió uno de «Fecha» y otro de «Boda».",
        ),
        (
            "p = Reservar(Persona)\nq = Reservar(Persona)\nescribir CompararMemoria(p, q, 1)",
            "llegó a un campo sin valor: «edad»",
        ),
        (
            "p = Reservar(Boda)\nq = Reservar(Boda)\np.letra = \"x\"\nq.letra = \"x\"\nescribir CompararMemoria(p, q, 1)",
            "llegó a un campo sin valor: «cuando.dia»",
        ),
        (
            "A\n    cita: Fecha\n\nB\n    cita: Puntero\n\na = Reservar(A)\na.cita = NULO",
            "«a.cita» es una estructura «Fecha» entera. Se usa campo a campo, como en «a.cita.dia», y se copia con \
             «CopiarMemoria».",
        ),
        (
            "A\n    cita: Fecha\n\nB\n    cita: Puntero\n\na = ReservarConPropiedad(A)\nx = Transferir(a.cita)",
            "«a.cita» es una estructura «Fecha» entera.",
        ),
        (
            "Fecha.Soltar(p)\n    Liberar(p)\n\np = ReservarConPropiedad(Persona)\nQuitar()\n    Liberar(p)\n\
             Fecha.Mal()\n    Quitar()\np.nacimiento.Mal()",
            "tiene en marcha el método que se llamó en la línea",
        ),
    ] {
        let problem = error(source);

        assert!(problem.contains(expected), "{source}\n  {problem}");
    }
}

/// Llegar a un campo de dentro no cuesta más que llegar a uno de fuera: no hace falta un puntero intermedio.
#[test]
fn a_field_of_an_inner_structure_is_reached_at_once() {
    let source = format!(
        "{DATES}p = Reservar(Persona, 2)\np[1].boda.cuando.dia = 1\nescribir p[1].boda.cuando.dia\n"
    );
    let program = program_of(&source, &Files(Vec::new()));
    let code = &program.functions[0].code;

    assert!(
        code.iter()
            .any(|instruction| matches!(instruction, Instruction::ReadItemField { .. }))
    );
    assert!(
        !code
            .iter()
            .any(|instruction| matches!(instruction, Instruction::PointToField { .. }))
    );
}

// ---- Programas al azar

/// Números al azar, siempre los mismos con la misma semilla.
struct Random(u64);

impl Random {
    fn below(&mut self, limit: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 >> 33).unwrap() % limit
    }

    fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len())]
    }
}

const NUMBERS: [&str; 5] = ["Entero8", "Entero16", "Entero32", "Real64", "Natural8"];

/// Una estructura al azar: el nombre de cada campo y, si es otra, cuál.
struct Shape {
    fields: Vec<(String, Option<usize>)>,
}

/// Los campos que guardan un número, y los que son una estructura, con el camino que lleva a cada uno.
fn paths(shapes: &[Shape], shape: usize, start: &str) -> (Vec<String>, Vec<(String, usize)>) {
    let (mut numbers, mut inner) = (Vec::new(), Vec::new());

    for (name, kind) in &shapes[shape].fields {
        let path = format!("{start}.{name}");

        match kind {
            None => numbers.push(path),
            Some(kind) => {
                let (more, others) = paths(shapes, *kind, &path);

                inner.push((path, *kind));
                numbers.extend(more);
                inner.extend(others);
            }
        }
    }
    (numbers, inner)
}

/// Un programa al azar y lo que debe escribir. `owned`: sus bloques tienen dueño.
fn random_program(seed: u64, owned: bool) -> (String, String) {
    let mut random = Random(seed * 2 + 1);
    let mut source = "incluir \"clrs.lib.mem\"\n\n".to_owned();
    let mut shapes: Vec<Shape> = Vec::new();

    for shape in 0..2 + random.below(4) {
        writeln!(source, "E{shape}").unwrap();

        let mut fields = Vec::new();

        for field in 0..1 + random.below(4) {
            let inner = (shape > 0 && random.below(5) < 2).then(|| random.below(shape));
            // Algunos nombres se repiten, y son un número en unas y una estructura en otras.
            let name = if random.below(3) == 0 {
                format!("c{field}")
            } else {
                format!("e{shape}c{field}")
            };
            let kind = inner.map_or_else(
                || (*random.pick(&NUMBERS)).to_owned(),
                |inner| format!("E{inner}"),
            );

            writeln!(source, "    {name}: {kind}").unwrap();
            fields.push((name, inner));
        }
        shapes.push(Shape { fields });
        writeln!(
            source,
            "\nE{shape}.Leer(quien)\n    escribir quien, este{}\n",
            paths(&shapes, shape, "").0[0]
        )
        .unwrap();
    }

    let mut expected = String::new();
    // Lo que vale cada número, por su camino desde la variable.
    let mut values: HashMap<String, usize> = HashMap::new();
    let reserve = if owned {
        "ReservarConPropiedad"
    } else {
        "Reservar"
    };
    let root = shapes.len() - 1;
    let places: Vec<String> = ["a", "b[0]", "b[1]", "b[2]"].map(str::to_owned).to_vec();
    let mut all = Vec::new();

    writeln!(source, "a = {reserve}(E{root})\nb = {reserve}(E{root}, 3)").unwrap();
    for place in &places {
        for path in paths(&shapes, root, place).0 {
            let value = random.below(60);

            writeln!(source, "{path} = {value}").unwrap();
            values.insert(path.clone(), value);
            all.push(path);
        }
    }

    let inner: Vec<_> = places
        .iter()
        .flat_map(|place| paths(&shapes, root, place).1)
        .collect();

    for step in 0..60 {
        match random.below(6) {
            0 => {
                let path = random.pick(&all).clone();
                let value = random.below(60);

                writeln!(source, "{path} = {value}").unwrap();
                values.insert(path, value);
            }
            1 => {
                let path = random.pick(&all).clone();

                writeln!(source, "{path} = {path} + 1").unwrap();
                *values.get_mut(&path).unwrap() += 1;
            }
            2 if !inner.is_empty() => {
                let (path, shape) = random.pick(&inner).clone();
                let (numbers, _) = paths(&shapes, shape, &path);

                writeln!(source, "{path}.Leer({step})").unwrap();
                writeln!(expected, "{step} {}", values[&numbers[0]]).unwrap();
            }
            // Copiar una entera sobre otra del mismo tipo.
            3 if !inner.is_empty() => {
                let (from, shape) = random.pick(&inner).clone();
                let same: Vec<_> = inner
                    .iter()
                    .filter(|(path, kind)| *kind == shape && *path != from)
                    .collect();

                if same.is_empty() {
                    continue;
                }

                let to = &random.pick(&same).0;

                writeln!(source, "CopiarMemoria({to}, {from}, 1)").unwrap();
                writeln!(source, "escribir CompararMemoria({to}, {from}, 1)").unwrap();
                writeln!(expected, "0").unwrap();
                for (target, origin) in paths(&shapes, shape, to)
                    .0
                    .into_iter()
                    .zip(paths(&shapes, shape, &from).0)
                {
                    values.insert(target, values[&origin]);
                }
            }
            // Con un puntero a ella. A un bloque con dueño no se guarda ninguno.
            4 if !inner.is_empty() && !owned => {
                let (path, shape) = random.pick(&inner).clone();
                let field = random.pick(&paths(&shapes, shape, "").0).clone();
                let value = random.below(60);

                writeln!(source, "f = {path}\nf{field} = {value}\nescribir f{field}").unwrap();
                writeln!(expected, "{value}").unwrap();
                values.insert(format!("{path}{field}"), value);
            }
            _ => {
                let path = random.pick(&all);

                writeln!(source, "escribir {path}").unwrap();
                writeln!(expected, "{}", values[path]).unwrap();
            }
        }
    }
    // Al final, todo está donde debe.
    for path in &all {
        writeln!(source, "escribir {path}").unwrap();
        writeln!(expected, "{}", values[path]).unwrap();
    }
    source += "Liberar(a)\nLiberar(b)\nescribir MemoriaEnUso()\n";
    expected += "0\n";
    (source, expected)
}

#[test]
fn random_programs_keep_every_value_in_its_place() {
    for seed in 0..400 {
        for owned in [false, true] {
            let (source, expected) = random_program(seed, owned);
            let (output, error) = run_with(&source, &Files(Vec::new()));

            assert_eq!(error, None, "{seed} {owned}\n{source}");
            assert_eq!(output, expected, "{seed} {owned}\n{source}");
        }
    }
}
