//! `Mapear`, `Filtrar` y las demás que llaman a una función con cada elemento de un arreglo.
//!
//! Son funciones del programa, y no de la biblioteca: así, la que reciben se llama como cualquier otra. Se puede entrar en ella
//! al depurar, puede esperar a una persona, y sus errores señalan su línea.

use bytecode::{
    Constant, ConstantId, Count, Function, Instruction, Label, Operand, Register, TextId,
};
use catalog::standard::{ALL, ANY, FILTER, INDEX_WHERE, MAP, REDUCE, arguments_given};

use crate::location::size;

/// Para qué se compila el programa.
#[derive(Clone, Copy)]
pub(super) struct Needs {
    /// Hay que mirar si se agotó el tiempo de una prueba.
    pub checks_stop: bool,
    /// Lo que devuelve una función puede ser un bloque con propiedad, que no se guarda en un arreglo.
    pub checks_owners: bool,
}

const ARRAY: Operand = Operand::register(Register(0));
const CALLEE: Operand = Operand::register(Register(1));

/// Lo que se escribe de una de ellas.
struct Walk {
    function: Function,
    needs: Needs,
    /// Cuántos argumentos da a la función que recibe.
    given: u8,
    /// El siguiente registro libre.
    free: u8,
    length: Register,
    index: Register,
}

/// La función que hace lo que dice una de la biblioteca, que se llama `text`.
pub(super) fn walk(name: &str, text: TextId, needs: Needs) -> Function {
    let walk = Walk::new(name, text, needs);

    match name {
        MAP => walk.map(),
        FILTER => walk.filter(),
        REDUCE => walk.reduce(),
        ANY => walk.look(true, Some(true), Constant::Boolean(false)),
        ALL => walk.look(false, Some(false), Constant::Boolean(true)),
        INDEX_WHERE => walk.look(true, None, Constant::Number(-1.0)),
        _ => unreachable!("no es de las que recorren un arreglo"),
    }
}

impl Walk {
    fn new(name: &str, text: TextId, needs: Needs) -> Self {
        let given = arguments_given(name).expect("recorre un arreglo");
        // El arreglo y la función. `Reducir` recibe además por dónde empieza.
        let parameters = 1 + given;
        let mut walk = Self {
            function: Function {
                name: text,
                parameters,
                // Depende de la función que reciba.
                can_wait: true,
                ..Function::default()
            },
            needs,
            given,
            free: parameters + 2,
            length: Register(parameters),
            index: Register(parameters + 1),
        };

        walk.emit(Instruction::StartWalk {
            target: walk.length,
            first: Register(0),
            count: Count(given),
            name: text,
        });
        walk
    }

    // ---- Cada una

    fn map(mut self) -> Function {
        let result = self.new_array();
        let value = self.register();

        self.each(|walk| {
            walk.visit(value);
            walk.call(value, value);
            walk.check_element(value);
            walk.append(result, value);
        });
        self.finish(Operand::register(result))
    }

    fn filter(mut self) -> Function {
        let result = self.new_array();
        let item = self.register();
        let answer = self.register();

        self.each(|walk| {
            // La función puede cambiar el arreglo, y lo que se guarda es lo que recibió.
            walk.visit(item);
            walk.copy(answer, Operand::register(item));
            walk.ask(answer);
            walk.when(answer, true, |walk| walk.append(result, item));
        });
        self.finish(Operand::register(result))
    }

    fn reduce(mut self) -> Function {
        let total = Register(2);
        let [given, item] = [self.register(), self.register()];

        self.check_element(total);
        self.each(|walk| {
            walk.copy(given, Operand::register(total));
            walk.visit(item);
            walk.call(total, given);
            walk.check_element(total);
        });
        self.finish(Operand::register(total))
    }

    /// Las que terminan en cuanto una respuesta es la que buscan. `found` es lo que dan entonces o, si no se dice, la posición;
    /// `missing`, lo que dan si llegan al final.
    fn look(mut self, wanted: bool, found: Option<bool>, missing: Constant) -> Function {
        let answer = self.register();
        let found = match found {
            Some(found) => self.constant(Constant::Boolean(found)),
            None => Operand::register(self.index),
        };
        let missing = self.constant(missing);

        self.each(|walk| {
            walk.visit(answer);
            walk.ask(answer);
            walk.when(answer, wanted, |walk| {
                walk.emit(Instruction::Return { value: found });
            });
        });
        self.finish(missing)
    }

    // ---- Sus partes

    fn register(&mut self) -> Register {
        let register = Register(self.free);

        self.free += 1;
        register
    }

    fn constant(&mut self, constant: Constant) -> Operand {
        let constants = &mut self.function.constants;

        constants.push(constant);
        Operand::constant(ConstantId(size(constants.len() - 1))).expect("son muy pocas")
    }

    fn emit(&mut self, instruction: Instruction) {
        self.function.code.push(instruction);
    }

    fn next(&self) -> Label {
        Label(size(self.function.code.len()))
    }

    /// Un salto hacia delante. Se dice adónde con [`land`](Self::land).
    fn jump(&mut self, instruction: impl FnOnce(Label) -> Instruction) -> usize {
        let place = self.function.code.len();

        self.emit(instruction(Label(0)));
        place
    }

    fn land(&mut self, jump: usize) {
        let here = self.next();

        *self.function.code[jump].label_mut().expect("es un salto") = here;
    }

    /// Lo que se hace con cada elemento, del primero al último de los que había al empezar.
    fn each(&mut self, turn: impl FnOnce(&mut Self)) {
        let [start, step] = [0.0, 1.0].map(|number| self.constant(Constant::Number(number)));
        let (index, length) = (self.index, self.length);

        self.copy(index, start);

        let top = self.next();
        let exit = self.jump(|to| Instruction::JumpIfNotLess {
            left: Operand::register(index),
            right: Operand::register(length),
            to,
        });

        if self.needs.checks_stop {
            self.emit(Instruction::CheckStop {});
        }
        turn(self);
        self.emit(Instruction::StepUp {
            variable: index,
            step,
        });
        self.emit(Instruction::Jump { to: top });
        self.land(exit);
    }

    /// Lo que sólo se hace si una respuesta es la que se espera.
    fn when(&mut self, answer: Register, wanted: bool, then: impl FnOnce(&mut Self)) {
        let condition = Operand::register(answer);
        let skip = self.jump(|to| {
            if wanted {
                Instruction::JumpIfFalse { condition, to }
            } else {
                Instruction::JumpIfTrue { condition, to }
            }
        });

        then(self);
        self.land(skip);
    }

    /// El elemento de la posición en curso.
    fn visit(&mut self, target: Register) {
        self.emit(Instruction::VisitItem {
            target,
            array: ARRAY,
            index: Operand::register(self.index),
        });
    }

    /// Llama a la función. Sus argumentos van en los últimos registros: los que siguen los usa ella.
    fn call(&mut self, target: Register, first: Register) {
        debug_assert_eq!(first.0 + self.given, self.free, "son los últimos");
        self.emit(Instruction::CallValue {
            target,
            callee: CALLEE,
            first,
            count: Count(self.given),
        });
    }

    /// Llama a la función con un valor, que se cambia por su respuesta: `VERDAD` o `FALSO`.
    fn ask(&mut self, answer: Register) {
        self.call(answer, answer);
        self.emit(Instruction::CheckAnswer {
            answer: Operand::register(answer),
            callee: CALLEE,
            index: Operand::register(self.index),
        });
    }

    fn copy(&mut self, target: Register, source: Operand) {
        self.emit(Instruction::Copy { target, source });
    }

    fn check_element(&mut self, value: Register) {
        if self.needs.checks_owners {
            self.emit(Instruction::CheckElement {
                source: Operand::register(value),
            });
        }
    }

    fn new_array(&mut self) -> Register {
        let target = self.register();

        self.emit(Instruction::NewArray {
            target,
            first: target,
            count: Count(0),
        });
        target
    }

    fn append(&mut self, array: Register, value: Register) {
        self.emit(Instruction::Extend {
            array,
            first: value,
            count: Count(1),
        });
    }

    fn finish(mut self, value: Operand) -> Function {
        self.emit(Instruction::Return { value });
        self.function
    }
}
