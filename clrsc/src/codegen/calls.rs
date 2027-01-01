//! Las llamadas a funciones del programa, a las de las bibliotecas y a métodos.

use bytecode::{Count, FunctionId, Instruction, Register};
use catalog::memory::{ADDRESS, OFFSET, TRANSFER};
use catalog::standard::{APPEND, FILL, INSERT, received_argument};
use catalog::{Library, find_function};

use super::builder::Held;
use super::expressions::{Purpose, Row};
use super::{Generated, Generator, MAXIMUM_PARTS, too_large};
use crate::ast::{Expression, ExpressionKind, Name};
use crate::location::Location;
use crate::semantics::symbols::SymbolId;

impl Generator<'_> {
    /// Llama a una función o a un método.
    pub(super) fn call(
        &mut self,
        call: &Expression,
        target: Register,
        scratch: Option<Register>,
    ) -> Generated<()> {
        self.call_only(call, target, scratch)?;
        if self.builder().attends && self.may_provoke(call) {
            self.emit(Instruction::Attend {});
        }
        Ok(())
    }

    /// Si después de una llamada hay que atender lo que ocurrió en las ventanas.
    fn may_provoke(&self, call: &Expression) -> bool {
        let Some(pace) = &self.pace else {
            return false;
        };

        match &call.kind {
            ExpressionKind::Call { function, .. } => {
                let id = self.symbol_at(function.location);
                let symbol = self.names.symbol(id);

                match symbol.library {
                    Some(Library::Gui) => true,
                    // La función que recibe puede provocar algo.
                    Some(_) if received_argument(&symbol.name).is_some() => true,
                    Some(_) => find_function(&symbol.name).is_some_and(|function| function.waits),
                    None => !symbol.is_only_function() || pace.follows(id),
                }
            }
            // Podría ser cualquiera de los que se llaman así.
            ExpressionKind::MethodCall { method, .. } => self
                .names
                .methods
                .iter()
                .any(|own| own.name == method.text && pace.follows(own.symbol)),
            _ => false,
        }
    }

    fn call_only(
        &mut self,
        call: &Expression,
        target: Register,
        scratch: Option<Register>,
    ) -> Generated<()> {
        match &call.kind {
            ExpressionKind::Call {
                function,
                arguments,
            } => {
                let id = self.symbol_at(function.location);

                if let Some(library) = self.names.symbol(id).library {
                    self.call_library(library, id, call.location, arguments, target, scratch)
                } else {
                    self.call_function(function, arguments, target, scratch)
                }
            }
            ExpressionKind::MethodCall {
                object,
                method,
                arguments,
            } => {
                self.check_count(method, arguments)?;

                let mut values = vec![(&**object, Purpose::Structure)];

                values.extend(Purpose::Parameter.of(arguments));

                let Row { first, count } = self.row(&values, scratch)?;
                let method = self.member(&method.text);
                let note = self.note(&object.to_string(), "", Some(call.location));

                self.emit(Instruction::CallMethod {
                    target,
                    method,
                    first,
                    count,
                    note,
                });
                Ok(())
            }
            _ => unreachable!("sólo se llama a funciones y a métodos"),
        }
    }

    /// La función que escribe el compilador para una de biblioteca, si es de las que llaman a otra.
    pub(super) fn written_function(&self, id: SymbolId) -> Option<FunctionId> {
        let symbol = self.names.symbol(id);

        symbol.library?;
        self.written.get(symbol.name.as_str()).copied()
    }

    /// Llama a una función de biblioteca, que sólo usa lo que recibe.
    fn call_library(
        &mut self,
        library: Library,
        id: SymbolId,
        place: Location,
        arguments: &[Expression],
        target: Register,
        scratch: Option<Register>,
    ) -> Generated<()> {
        let names = self.names;
        let name = names.symbol(id).name.as_str();

        if let Some(function) = self.written_function(id) {
            let first = self.row(&Purpose::Use.of(arguments), scratch)?.first;
            let call = Instruction::Call {
                target,
                function,
                first,
            };

            // El error de una afirmación es de su llamada, que puede ser una parte de la instrucción.
            if library == Library::Testing {
                self.emit_at(place, call);
            } else {
                self.emit(call);
            }
            return Ok(());
        }

        // Las que no reciben un valor, sino un sitio.
        if library == Library::Memory {
            match name {
                ADDRESS => return self.address_of(&arguments[0], target, scratch),
                TRANSFER => return self.transfer(&arguments[0], place, target, scratch),
                OFFSET => return self.offset_of(&arguments[0], target),
                _ => {}
            }
        }

        let function = self
            .library_function(id)?
            .expect("es una función de biblioteca");
        // Las que guardan un valor en un arreglo, y cuál de sus argumentos es.
        let element = match name {
            APPEND | FILL => Some(1),
            INSERT => Some(2),
            _ => None,
        };
        let values: Vec<_> = arguments
            .iter()
            .enumerate()
            .map(|(index, argument)| {
                let purpose = if element == Some(index) {
                    Purpose::Element
                } else if library == Library::Memory {
                    self.memory_purpose(argument)
                } else {
                    Purpose::Use
                };

                (argument, purpose)
            })
            .collect();
        let Row { first, count } = self.row(&values, scratch)?;

        if library == Library::Testing {
            self.emit_at(
                place,
                Instruction::CallLibrary {
                    target,
                    function,
                    first,
                    count,
                },
            );
            return Ok(());
        }

        // Las de memoria necesitan saber desde dónde se las llama, para sus mensajes.
        if library == Library::Memory {
            let note = self.note("", "", Some(place));

            self.emit(Instruction::CallLibraryFrom {
                target,
                function,
                first,
                count,
                note,
            });
        } else {
            self.emit(Instruction::CallLibrary {
                target,
                function,
                first,
                count,
            });
        }
        Ok(())
    }

    /// `Desplazamiento(Estructura.campo)`, o de un campo de una estructura que lleva dentro.
    fn offset_of(&mut self, place: &Expression, target: Register) -> Generated<()> {
        let mut names = Vec::new();
        let mut start = place;

        while let ExpressionKind::Field { object, field, .. } = &start.kind {
            names.push(field.text.as_str());
            start = object;
        }
        names.reverse();

        let structure = self
            .type_of(self.symbol_at(start.location))
            .expect("el programa no tiene errores");
        let path = names.join(".");

        if !self.can_add_member(&path) {
            return Err(too_large(
                place.location,
                "El programa usa demasiados campos distintos de estructuras que van dentro de otras.",
            ));
        }

        let field = self.member(&path);

        self.emit(Instruction::OffsetOf {
            target,
            structure,
            field,
        });
        Ok(())
    }

    /// Llama a una función del programa, o a la que tenga una variable.
    pub(super) fn call_function(
        &mut self,
        function: &Name,
        arguments: &[Expression],
        target: Register,
        scratch: Option<Register>,
    ) -> Generated<()> {
        let id = self.symbol_at(function.location);
        let values = Purpose::Parameter.of(arguments);

        if let Some(function) = self.direct_function(id) {
            let Row { first, .. } = self.row(&values, scratch)?;

            self.emit(Instruction::Call {
                target,
                function,
                first,
            });
            return Ok(());
        }

        let level = self.level();
        let callee = self.name(function.location, scratch)?;
        let count = Count(u8::try_from(arguments.len()).unwrap_or(u8::MAX));

        // Qué función contiene una variable sólo se sabe al llamarla, antes de calcular sus argumentos.
        if !self.names.symbol(id).is_only_function() {
            let name = self.text(&function.text);

            self.emit(Instruction::CheckCallable {
                callee,
                count,
                name,
            });
        }
        self.check_count(function, arguments)?;

        let (held, scratch) = self.hold(callee, level, scratch);
        let Row { first, .. } = self.row(&values, scratch)?;
        let callee = match held {
            Held::Near(callee) => callee,
            // La función se lee antes de que la llamada use los registros que siguen a los argumentos.
            Held::Far(_) => self.recall(held),
        };

        self.emit(Instruction::CallValue {
            target,
            callee,
            first,
            count,
        });
        Ok(())
    }

    /// Que los argumentos quepan en los registros de una llamada.
    fn check_count(&self, function: &Name, arguments: &[Expression]) -> Generated<()> {
        if arguments.len() <= MAXIMUM_PARTS {
            return Ok(());
        }
        Err(too_large(
            function.location,
            &format!(
                "La llamada a «{}» tiene {} argumentos, y una función admite hasta \
                 {MAXIMUM_PARTS}.",
                function.text,
                arguments.len()
            ),
        ))
    }
}
