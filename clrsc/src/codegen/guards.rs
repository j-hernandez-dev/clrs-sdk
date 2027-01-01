//! `Intentar` y `AfirmarError`: llaman a una función que puede fallar, y el programa sigue después.
//!
//! Son funciones del programa, como las de [`walks`](super::walks): así, la que reciben se llama como cualquier otra.

use bytecode::{Constant, ConstantId, Function, Instruction, Label, Operand, Register, TextId};

const CALLEE: Operand = Operand::register(Register(0));
const ARGUMENTS: Operand = Operand::register(Register(1));
/// Lo que devuelve la función o, si falla, el mensaje del error.
const RESULT: Register = Register(2);

/// Llama a la función. Si falla, sigue en esa instrucción.
const fn call(to: u32) -> Instruction {
    Instruction::CallGuarded {
        target: RESULT,
        callee: CALLEE,
        arguments: ARGUMENTS,
        to: Label(to),
    }
}

/// `Intentar(funcion, argumentos)`: da lo que devuelve la función. Si falla, guarda el mensaje y da NULO.
pub(super) fn attempt(name: TextId) -> Function {
    let null = Operand::constant(ConstantId(0)).expect("es la primera");

    Function {
        name,
        parameters: 2,
        // Depende de la función que reciba.
        can_wait: true,
        constants: vec![Constant::Null],
        code: vec![
            call(3),
            Instruction::EndGuard {},
            Instruction::Return {
                value: Operand::register(RESULT),
            },
            Instruction::KeepError {
                message: Operand::register(RESULT),
            },
            Instruction::Return { value: null },
        ],
        ..Function::default()
    }
}

/// `AfirmarError(funcion, argumentos)`: da el mensaje del error, o falla si no hay ninguno.
pub(super) fn assert_error(name: TextId) -> Function {
    Function {
        name,
        parameters: 2,
        code: vec![
            call(2),
            Instruction::RejectSuccess {
                callee: CALLEE,
                result: Operand::register(RESULT),
            },
            Instruction::Return {
                value: Operand::register(RESULT),
            },
        ],
        ..Function::default()
    }
}
