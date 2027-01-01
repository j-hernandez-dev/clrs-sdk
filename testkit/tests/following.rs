//! Seguir un programa: lo que pide otro hilo mientras se ejecuta, y depurar sus pruebas.

use std::cell::RefCell;
use std::io;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use bytecode::Watch;
use clrs_vm::{
    Breakpoint, Console, DebugControl, DebugOrder, Environment, ErrorKind, Following, RuntimeError,
    StepKind, Stop, StopReason, TestEvent, TestSettings, TestStatus, TraceEvent, run, run_tests,
};
use clrsc::{CompileOptions, Sources, WatchSource, compile, read_watch};

struct NoFiles;

impl Sources for NoFiles {
    fn find(&self, _path: &str) -> Option<String> {
        None
    }

    fn read(&self, _path: &str) -> io::Result<String> {
        Err(io::ErrorKind::NotFound.into())
    }
}

struct Silent;

impl Console for Silent {
    fn write_line(&mut self, _line: &str) -> io::Result<()> {
        Ok(())
    }

    fn read_line(&mut self) -> io::Result<Option<String>> {
        Ok(None)
    }
}

const STEPS: CompileOptions = CompileOptions {
    tests: false,
    coverage: false,
    steps: true,
};

fn follow(
    source: &str,
    options: CompileOptions,
    control: Option<&DebugControl>,
    listen: &mut dyn FnMut(TraceEvent),
) -> Result<Option<String>, RuntimeError> {
    let program = compile("/p/a.clrs", source, &NoFiles, options).unwrap();
    // Guardarlo y leerlo no cambia nada.
    let program = bytecode::Program::from_bytes(&program.to_bytes()).unwrap();

    run(
        &program,
        Environment {
            following: Some(Following {
                listen,
                limit: 1000,
                control,
            }),
            ..Environment::new(&mut Silent)
        },
    )
}

fn breakpoint(id: u32, line: u32, condition: Option<&str>) -> Breakpoint {
    let source = WatchSource {
        condition,
        ..WatchSource::default()
    };

    Breakpoint {
        id,
        file: 0,
        line,
        watch: read_watch(source, &|_| false).unwrap(),
    }
}

/// Las variables del programa principal, como `nombre = valor`.
fn variables(stop: &Stop) -> Vec<String> {
    stop.state
        .variables
        .iter()
        .map(|variable| format!("{} = {}", variable.name, variable.value))
        .collect()
}

const ENDLESS: &str = "n = 0\nmientras VERDAD\n    n = n + 1\n    si n > 10\n        n = 0\n";

#[test]
fn a_program_that_never_ends_can_be_paused_and_ended() {
    let control = DebugControl::new(Vec::new(), false);
    let (sender, stops) = mpsc::channel();

    thread::scope(|scope| {
        let program = scope.spawn(|| {
            follow(ENDLESS, STEPS, Some(&control), &mut |event| {
                if let TraceEvent::Stopped(stop) = event {
                    sender.send(stop).unwrap();
                }
            })
        });
        let wait = || stops.recv_timeout(Duration::from_secs(20)).unwrap();

        thread::sleep(Duration::from_millis(30));
        control.send(DebugOrder::Pause);
        assert_eq!(wait().reason, StopReason::Pause);

        // Un punto que se pone con el programa detenido vale desde que sigue.
        control.set_breakpoints(vec![breakpoint(7, 5, Some("n == 11"))]);
        control.send(DebugOrder::Continue);

        let stop = wait();

        assert_eq!(
            (stop.reason, stop.breakpoints.as_slice()),
            (StopReason::Breakpoint, &[7][..])
        );
        assert_eq!(variables(&stop), ["n = 11"]);

        // Y se puede quitar mientras corre.
        control.set_breakpoints(Vec::new());
        control.send(DebugOrder::StepOver);
        assert_eq!(wait().place.start_line, 2);
        control.send(DebugOrder::Continue);
        thread::sleep(Duration::from_millis(30));
        assert!(stops.try_recv().is_err());

        control.send(DebugOrder::Terminate);

        let error = program.join().unwrap().unwrap_err();

        assert_eq!((error.kind, error.exit_code()), (ErrorKind::Cancelled, 0));
    });
}

#[test]
fn a_breakpoint_that_does_not_change_keeps_its_count() {
    let third = Breakpoint {
        watch: read_watch(
            WatchSource {
                hits: Some("3"),
                ..WatchSource::default()
            },
            &|_| false,
        )
        .unwrap(),
        ..breakpoint(1, 2, None)
    };
    let every = |id| Breakpoint {
        id,
        file: 0,
        line: 3,
        watch: Watch::default(),
    };
    let control = DebugControl::new(vec![third.clone(), every(2)], false);
    let mut seen = Vec::new();

    follow(
        "para i = 1 hasta 5\n    x = i\n    x = 0\n",
        STEPS,
        Some(&control),
        &mut |event| {
            if let TraceEvent::Stopped(stop) = event {
                seen.push((stop.breakpoints.clone(), variables(&stop)[0].clone()));
                // El otro es nuevo cada vez.
                control.set_breakpoints(vec![third.clone(), every(stop.breakpoints[0] + 1)]);
                control.send(DebugOrder::Continue);
            }
        },
    )
    .unwrap();

    let lines: Vec<_> = seen
        .iter()
        .map(|(points, first)| format!("{points:?} {first}"))
        .collect();

    assert_eq!(
        lines,
        [
            "[2] i = 1",
            "[3] i = 2",
            "[1] i = 3",
            "[2] i = 3",
            "[3] i = 4",
            "[4] i = 5"
        ]
    );
}

#[test]
fn only_a_program_compiled_for_it_can_be_followed() {
    let count = |options| {
        let mut count = 0;

        follow("x = 1\nescribir x\n", options, None, &mut |_| count += 1).unwrap();
        count
    };

    assert_eq!(count(CompileOptions::default()), 0);
    assert_eq!(count(STEPS), 2);
}

#[test]
fn steps_stop_being_noted_at_their_limit() {
    let mut events = Vec::new();

    follow(
        "para i = 1 hasta 1000\n    x = i\n",
        STEPS,
        None,
        &mut |event| events.push(event),
    )
    .unwrap();
    assert_eq!(events.len(), 1001);
    assert_eq!(events.last(), Some(&TraceEvent::Truncated));
}

const TESTS: &str = "incluir \"clrs.lib.tst\"
base = 1
CasosDoble()
    retornar [[1, 2], [2, 5]]
ProbarDoble(n, doble)
    escribir n
    AfirmarIgual(doble, n * 2)
ProbarLargo()
    para i = 1 hasta 6000
        base2 = i
";

#[test]
fn a_test_can_be_debugged() {
    let options = CompileOptions {
        tests: true,
        ..STEPS
    };
    let program = compile("/p/a.prueba.clrs", TESTS, &NoFiles, options).unwrap();
    let control = DebugControl::new(vec![breakpoint(1, 4, None)], true);
    let log = RefCell::new(Vec::new());
    let settings = TestSettings {
        // Detenido no hay límite de tiempo.
        step_limit: Duration::from_millis(1),
        file_limit: Duration::ZERO,
        control: Some(&control),
        ..TestSettings::default()
    };
    let run = run_tests(&program, &settings, &mut |event| {
        let mut log = log.borrow_mut();

        match event {
            TestEvent::Started { name, .. } => log.push(format!("empieza {name}")),
            TestEvent::Finished(result) => log.push(format!("{:?}", result.status)),
            TestEvent::Debug(TraceEvent::Stopped(stop)) => {
                log.push(format!("{:?} en {}", stop.reason, stop.place.start_line));
                if stop.place.start_line == 9 {
                    control.send(DebugOrder::Terminate);
                } else {
                    thread::sleep(Duration::from_millis(5));
                    control.send(DebugOrder::Continue);
                }
            }
            TestEvent::Debug(TraceEvent::Output { text, .. }) => {
                log.push(format!("escribe {text}"))
            }
            TestEvent::Debug(_) => {}
        }
    })
    .unwrap();

    // Al empezar se detiene en la prueba, y no en lo que se ejecuta antes. Un punto sí vale siempre.
    assert_eq!(
        *log.borrow(),
        [
            "Breakpoint en 4",
            "empieza ProbarDoble",
            "Entry en 6",
            "escribe 1",
            "Passed",
            "Breakpoint en 4",
            "empieza ProbarDoble",
            "Entry en 6",
            "escribe 2",
            "Failed",
            "empieza ProbarLargo",
            "Entry en 9",
        ]
    );
    assert!(run.is_cancelled);
}

#[test]
fn the_steps_of_a_test_are_only_its_own() {
    let options = CompileOptions {
        tests: true,
        ..STEPS
    };
    let program = compile("/p/a.prueba.clrs", TESTS, &NoFiles, options).unwrap();
    let settings = TestSettings {
        records_steps: true,
        ..TestSettings::default()
    };
    let mut found = Vec::new();

    run_tests(&program, &settings, &mut |event| {
        if let TestEvent::Finished(result) = event {
            let steps = result.steps.unwrap();

            found.push((
                result.status,
                steps.steps.len(),
                steps.steps[0].place.unwrap().start_line,
                steps.is_truncated,
            ));
        }
    })
    .unwrap();
    // Entrar, dos instrucciones y salir, también por un error.
    assert_eq!(
        found,
        [
            (TestStatus::Passed, 4, 5, false),
            (TestStatus::Failed, 4, 5, false),
            (TestStatus::Passed, 10_000, 8, true),
        ]
    );
}

/// Un programa que llama a una función con cada elemento de un arreglo.
const WALK: &str = "incluir \"clrs.lib.std\"
Doble(n)
    r = 2 * n
    retornar r
A = [5, 6]
B = Mapear(A, Doble)
escribir B
";

/// Lo que se ve en cada parada: la línea y las llamadas que hay a medias. Después de cada una se da la orden que toca.
fn stops(source: &str, start: u32, orders: &[DebugOrder]) -> Vec<String> {
    let control = DebugControl::new(vec![breakpoint(1, start, None)], false);
    let mut orders = orders.iter();
    let mut seen = Vec::new();

    follow(source, STEPS, Some(&control), &mut |event| {
        if let TraceEvent::Stopped(stop) = event {
            let calls: Vec<_> = stop
                .state
                .frames
                .iter()
                .map(|frame| {
                    let values: Vec<_> = frame
                        .parameters
                        .iter()
                        .map(|variable| variable.value.as_str())
                        .collect();

                    format!("{}({})", frame.name, values.join(", "))
                })
                .collect();

            seen.push(format!("{} {}", stop.place.start_line, calls.join(" > ")));
            control.send(orders.next().map_or(DebugOrder::Continue, Clone::clone));
        }
    })
    .unwrap();
    seen
}

/// Se entra en la función que recibe `Mapear` como en cualquier otra. `Mapear` no se ve: no tiene código que enseñar.
#[test]
fn a_received_function_can_be_entered() {
    use DebugOrder::{StepIn, StepOut, StepOver};

    assert_eq!(
        stops(WALK, 6, &[StepIn, StepOver, StepIn, StepOver, StepOver]),
        [
            "6 ",
            "3 Doble(5)",
            "4 Doble(5)",
            "3 Doble(6)",
            "4 Doble(6)",
            "7 ",
        ]
    );
    // Desde fuera es una sola instrucción, y al salir de la función se acaba con todos los elementos.
    assert_eq!(stops(WALK, 6, &[StepOver]), ["6 ", "7 "]);
    assert_eq!(
        stops(WALK, 6, &[StepIn, StepOut]),
        ["6 ", "3 Doble(5)", "7 "]
    );
    // Un punto en la función se encuentra con cada elemento.
    assert_eq!(stops(WALK, 4, &[]), ["4 Doble(5)", "4 Doble(6)"]);
}

/// Al fallar, sus llamadas terminan, y se sigue después de `Intentar`.
#[test]
fn a_function_that_fails_can_be_followed() {
    use DebugOrder::{StepIn, StepOver};

    let source = "incluir \"clrs.lib.std\"
Dentro(n)
    LanzarError(n)
Fuera(n)
    Dentro(n + 1)
    escribir n
Intentar(Fuera, [5])
escribir ObtenerError()
";

    assert_eq!(
        stops(source, 7, &[StepIn, StepIn, StepOver]),
        ["7 ", "5 Fuera(5)", "3 Fuera(5) > Dentro(6)", "8 "]
    );
    assert_eq!(stops(source, 7, &[StepOver]), ["7 ", "8 "]);
}

#[test]
fn a_walk_notes_each_call() {
    let mut steps = Vec::new();

    follow(WALK, STEPS, None, &mut |event| {
        if let TraceEvent::Step(step) = event {
            steps.push(match step.kind {
                StepKind::Enter(_) => "entra".to_owned(),
                StepKind::Leave(_) => "sale".to_owned(),
                _ => step.place.map_or(0, |place| place.start_line).to_string(),
            });
        }
    })
    .unwrap();
    assert_eq!(
        steps,
        [
            "5", "6", "entra", "3", "4", "sale", "entra", "3", "4", "sale", "7"
        ]
    );
}

/// Una prueba espera que falle, y otra no termina a tiempo.
#[test]
fn a_walk_can_fail_and_run_out_of_time() {
    let source = "incluir \"clrs.lib.std\"
incluir \"clrs.lib.tst\"
Codigo(x)
    retornar CodigoDeCaracter(x)
ProbarFalla()
    AfirmarContiene(\"varios\", AfirmarError(Mapear, [[\"a\", \"ab\"], Codigo]))
    AfirmarIgual([97], Mapear([\"a\"], Codigo))
ProbarLargo()
    A = Rellenar([], 1, 5000000)
    mientras VERDAD
        Reducir(A, Maximo, 0)
";
    let options = CompileOptions {
        tests: true,
        ..CompileOptions::default()
    };
    let program = compile("/p/a.prueba.clrs", source, &NoFiles, options).unwrap();
    let settings = TestSettings {
        step_limit: Duration::from_millis(300),
        ..TestSettings::default()
    };
    let mut found = Vec::new();

    run_tests(&program, &settings, &mut |event| {
        if let TestEvent::Finished(result) = event {
            found.push((result.name.clone(), result.status));
        }
    })
    .unwrap();
    assert_eq!(found[0].1, TestStatus::Passed, "{found:?}");
    assert!(
        found
            .get(1)
            .is_none_or(|(_, status)| *status != TestStatus::Passed),
        "{found:?}"
    );
}
