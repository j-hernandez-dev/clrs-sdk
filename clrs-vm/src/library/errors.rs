//! Lo que hacen `LanzarError`, `Asegurar` y las demás de errores. `Intentar` no está: la escribe clrsc en cada programa.

use catalog::standard::{ENSURE, EXIT};

use super::{Answer, Context};
use crate::error::ErrorKind;
use crate::following::TraceEvent;
use crate::machine::explain_console;
use crate::value::{Packed, Value};

/// El código más alto que puede recibir quien ejecuta un programa.
const LAST_CODE: u32 = 255;

/// `LanzarError(mensaje)`
pub(super) fn throw(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    Err(context
        .message(arguments[0])
        .unwrap_or_else(|| "El programa se detuvo con «LanzarError», sin un mensaje.".to_owned()))
}

/// `Asegurar(condicion, mensaje)`
pub(super) fn ensure(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    match arguments[0].value() {
        Value::Boolean(true) => Ok(Value::Null),
        Value::Boolean(false) => Err(context.message(arguments[1]).unwrap_or_else(|| {
            format!("No se cumple la condición de «{ENSURE}», que no tiene un mensaje.")
        })),
        _ => Err(context.explain_kind(0, "VERDAD o FALSO", arguments[0])),
    }
}

/// `TerminarPrograma(codigo)`
pub(super) fn exit(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    let code = context.integer(arguments, 0, 0, LAST_CODE)?;

    context.testing.kind =
        ErrorKind::Exited(u8::try_from(code).expect("no es mayor que el último"));
    // Sólo lo ve quien ejecuta una prueba.
    Err(format!("Se terminó el programa con «{EXIT}({code})»."))
}

/// `EscribirError(mensaje)`
pub(super) fn write(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    let line = context.text_of(arguments[0]);
    let text = context.written(line);

    if context.testing.is_test {
        let units = context.heap.units(line).clone();

        context.testing.record_error(&units, context.heap)?;
        if context.testing.echoes
            && let Some(follower) = &mut context.follower
        {
            follower.tell(TraceEvent::Output {
                text,
                is_error: true,
            });
        }
    } else {
        context
            .console
            .write_error(&text)
            .map_err(|error| explain_console(&error))?;
    }
    Ok(Value::Null)
}

impl Context<'_, '_> {
    /// El mensaje que da un programa a un error. Nada, si es NULO.
    fn message(&mut self, value: Packed) -> Option<String> {
        if matches!(value.value(), Value::Null | Value::Unset) {
            return None;
        }

        let text = self.text_of(value);

        Some(self.written(text))
    }
}
