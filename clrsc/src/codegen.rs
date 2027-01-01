//! Genera el bytecode de un programa sin errores.
//!
//! Cada variable tiene un registro mientras dura su bloque, y los resultados intermedios van en los siguientes. Con
//! muchas variables, o una expresión muy anidada, los demás datos van a las casillas lejanas de la función.
//!
//! Las variables del nivel principal se quedan en los registros del programa, y las funciones las leen de ahí. Una
//! variable de una función que otra usa dentro de ella va en una caja, que las dos comparten: ver `captures`.
//!
//! Un bloque de memoria con propiedad termina con su dueño. `owners` calcula qué puede ser dueño de alguno, y sólo eso
//! necesita más instrucciones: ver `endings`.

mod builder;
mod calls;
mod captures;
mod endings;
mod expressions;
mod following;
mod owners;
mod places;
mod statements;
mod testing;
mod walks;

use std::collections::{HashMap, HashSet};

use bytecode::{FunctionId, LibraryId, Line, MemberId, Note, NoteId, PointKind, TextId, TypeId};
use catalog::memory::Type;
use catalog::standard::WALKERS;
use catalog::testing::ASSERT_ERROR;
use catalog::{Library, grouped_text};

use crate::ast::Function;
use crate::errors::{Code, Error};
use crate::location::{FileId, Location, size};
use crate::semantics::symbols::{Names, SymbolId};
use crate::semantics::{Meaning, Pace};
use builder::Builder;
use captures::Captures;
use owners::{Owners, uses_function, uses_memory};
use testing::{Coverage, assert_error};
use walks::{Needs, walk};

/// Cuántos parámetros admite una función y cuántos índices seguidos, una posición.
const MAXIMUM_PARTS: usize = 100;

/// Cuántos campos y métodos puede tener un programa entre todas sus estructuras.
const MAXIMUM_MEMBERS: usize = 65_000;

/// Cuántos campos puede haber entre todas las estructuras si en cada una se cuentan los de las que lleva dentro.
const MAXIMUM_FIELDS: u32 = bytecode::Program::MAXIMUM_FIELDS;

/// Para qué se compila un programa. Sin nada, para ejecutarlo.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Options {
    /// Para ejecutar sus pruebas, que son sus funciones `Probar…`.
    pub tests: bool,
    /// Para saber además por dónde pasa cada una. Se mide el código de los archivos que incluye o, si no incluye ninguno, el
    /// del mismo archivo que no es de las pruebas.
    pub coverage: bool,
    /// Para seguirlo paso a paso: anotar por dónde va, o detenerlo.
    pub steps: bool,
}

type Generated<T> = Result<T, Box<Error>>;

/// El bytecode de un programa que ya se analizó y no tiene errores.
pub(crate) fn generate(
    meaning: &Meaning<'_>,
    options: Options,
) -> Result<bytecode::Program, Box<Error>> {
    let names = &meaning.names;
    // Las que escribe el compilador van después de todas las demás.
    let written: Vec<_> = std::iter::once(ASSERT_ERROR)
        .chain(WALKERS)
        .filter(|name| uses_function(names, &meaning.usages, name))
        .collect();
    let first_written = meaning.usages.functions.len() + 1;
    let mut generator = Generator {
        names,
        pace: names
            .program
            .uses(FileId::MAIN, Library::Gui)
            .then(|| Pace::find(names, &meaning.usages)),
        captures: Captures::find(meaning),
        owners: Owners::find(names, &meaning.usages),
        functions: HashMap::new(),
        closures: HashSet::new(),
        structures: HashMap::new(),
        program: bytecode::Program {
            files: names.program.runtime_names(),
            uses_memory: uses_memory(meaning),
            uses_testing: written.contains(&ASSERT_ERROR),
            is_test: options.tests,
            ..bytecode::Program::default()
        },
        texts: HashMap::new(),
        members: HashMap::new(),
        notes: HashMap::new(),
        library: HashMap::new(),
        written: written
            .iter()
            .enumerate()
            .map(|(index, &name)| (name, FunctionId(size(first_written + index))))
            .collect(),
        coverage: (options.tests && options.coverage).then(|| Coverage::new(names.program)),
        follows: options.steps,
        builders: Vec::new(),
    };

    // El principal es la primera, y las demás van en el orden en que se declaran.
    generator.program.functions =
        vec![bytecode::Function::default(); meaning.usages.functions.len() + 1];
    for (index, function) in meaning.usages.functions.iter().enumerate() {
        if let Some(symbol) = names.at(function.name.location) {
            let id = FunctionId(size(index + 1));

            generator.functions.insert(symbol, id);
            if generator.captures.is_closure(names.scope_of(function)) {
                generator.closures.insert(id);
            }
        }
    }

    for name in written {
        let text = generator.text(name);
        let function = if name == ASSERT_ERROR {
            assert_error(text)
        } else {
            walk(
                name,
                text,
                Needs {
                    checks_stop: generator.is_test(),
                    checks_owners: generator.program.uses_memory,
                },
            )
        };

        generator.program.functions.push(function);
    }
    generator
        .declare_structures()
        .and_then(|()| generator.main())
        .map_err(|failure| *failure)?;
    debug_assert!(
        generator.program.is_valid(),
        "el bytecode generado es válido"
    );
    Ok(generator.program)
}

struct Generator<'a> {
    names: &'a Names<'a>,
    /// Cuándo se atiende lo que ocurre en sus ventanas, si las tiene.
    pace: Option<Pace>,
    captures: Captures,
    owners: Owners<'a>,
    /// La función que declara cada símbolo.
    functions: HashMap<SymbolId, FunctionId>,
    /// Las que usan variables de otra, y hay que crear al ejecutar.
    closures: HashSet<FunctionId>,
    /// El tipo que declara cada estructura.
    structures: HashMap<SymbolId, TypeId>,
    program: bytecode::Program,
    texts: HashMap<String, TextId>,
    /// Los campos y los métodos, por su nombre.
    members: HashMap<TextId, MemberId>,
    notes: HashMap<Note, NoteId>,
    /// Las funciones de biblioteca que ya usa.
    library: HashMap<SymbolId, LibraryId>,
    /// Las funciones de biblioteca que llaman a otra, por su nombre: son del programa, y las escribe el compilador. Con
    /// `AfirmarError`, el programa puede seguir después de un error.
    written: HashMap<&'static str, FunctionId>,
    /// Nada, si no se mide.
    coverage: Option<Coverage>,
    /// Si se podrá seguir paso a paso.
    follows: bool,
    /// La función que se genera, precedida por las que la contienen.
    builders: Vec<Builder>,
}

impl<'a> Generator<'a> {
    /// Los tipos que declara el programa, con sus campos y sus métodos. Cada uno va después de los que lleva dentro.
    fn declare_structures(&mut self) -> Generated<()> {
        let names = self.names;
        let mut count = names.methods.len();
        // Cuántos datos tiene cada una, con los de las que lleva dentro.
        let mut sizes: HashMap<SymbolId, usize> = HashMap::new();
        let mut total = 0;

        for (index, &(symbol, structure)) in names.nested_order.iter().enumerate() {
            let kinds: Vec<_> = structure
                .fields
                .iter()
                .map(|field| self.symbol_at(field.value_type.location))
                .collect();
            let data: usize = kinds
                .iter()
                .map(|kind| sizes.get(kind).copied().unwrap_or(1))
                .sum();

            total += data;
            if total > MAXIMUM_FIELDS as usize {
                return Err(too_large(
                    structure.name.location,
                    &format!(
                        "Entre todas las estructuras del programa hay más de {} campos, contando \
                         los de las que llevan dentro, y no se admiten tantos.",
                        grouped_text(f64::from(MAXIMUM_FIELDS))
                    ),
                ));
            }
            sizes.insert(symbol, data);
            count += structure.fields.len();
            if count > MAXIMUM_MEMBERS {
                return Err(too_large(
                    structure.name.location,
                    &format!(
                        "Las estructuras del programa tienen más de {MAXIMUM_MEMBERS} campos y \
                         métodos, y no se admiten tantos."
                    ),
                ));
            }

            let name = self.text(&structure.name.text);
            let fields = structure
                .fields
                .iter()
                .zip(kinds)
                .map(|(field, kind)| {
                    let kind = self.type_of(kind).expect("el programa no tiene errores");

                    (self.member(&field.name.text), kind)
                })
                .collect();
            let methods = names
                .methods_of(symbol)
                .map(|method| (self.member(method.name), self.functions[&method.symbol]))
                .collect();

            self.structures.insert(
                symbol,
                TypeId::structure(index).expect("tienen algún campo, y ya se contaron"),
            );
            self.program.structures.push(bytecode::Structure {
                name,
                fields,
                methods,
            });
        }
        Ok(())
    }

    fn main(&mut self) -> Generated<()> {
        let name = self.text("<programa>");

        let mut builder = Builder::new(name, Names::PROGRAM);

        builder.attends = self.pace.is_some();
        self.builders.push(builder);
        self.outline(None, &[]);

        let statements: Vec<_> = self.names.program.statements().collect();

        self.program_block(&statements)?;
        if self.is_test() {
            self.return_tests()?;
        }
        self.finish(FunctionId(0));
        Ok(())
    }

    /// Genera una función declarada en la que está en curso. `place`: lo que abarca su declaración.
    fn function(
        &mut self,
        id: FunctionId,
        function: &'a Function,
        place: Location,
    ) -> Generated<()> {
        if function.parameters.len() > MAXIMUM_PARTS {
            return Err(too_large(
                function.name.location,
                &format!(
                    "«{}» tiene {} parámetros, y una función admite hasta {MAXIMUM_PARTS}.",
                    function.name.text,
                    function.parameters.len()
                ),
            ));
        }

        let name = self.text(&function.full_name());
        let mut builder = Builder::new(name, self.names.scope_of(function));
        // El primero de un método es la estructura con la que se le llama.
        let parameters: Vec<_> = self
            .names
            .receiver(function)
            .into_iter()
            .chain(
                function
                    .parameters
                    .iter()
                    .map(|parameter| self.symbol_at(parameter.name.location)),
            )
            .collect();

        builder.set_parameters(parameters.len());
        if let Some(pace) = &self.pace
            && let Some(symbol) = self.names.at(function.name.location)
        {
            if pace.waiting.contains(&symbol) {
                builder.set_waiting();
            }
            builder.attends = pace.attends(symbol);
        }
        self.builders.push(builder);
        self.check_stop();
        self.count(PointKind::Function, place, Some(&function.full_name()));
        for (index, &symbol) in parameters.iter().enumerate() {
            self.declare_parameter(symbol, index);
        }
        self.outline(Some(place), &parameters);

        let statements: Vec<_> = function.body.statements.iter().collect();

        self.block(&statements, &parameters, &[])?;
        self.finish(id);
        Ok(())
    }

    /// Termina la función en curso, que devuelve NULO si no hizo otra cosa.
    fn finish(&mut self, id: FunctionId) {
        if !self.builder().ends_with_return() {
            let null = self.constant_operand(bytecode::Constant::Null);

            self.leave();
            self.emit(bytecode::Instruction::Return { value: null });
        }

        let builder = self.builders.pop().expect("hay una función en curso");

        self.program.functions[id.0 as usize] = builder.finish();
    }

    fn builder(&mut self) -> &mut Builder {
        self.builders.last_mut().expect("hay una función en curso")
    }

    /// Un texto del programa. Los que se repiten se guardan una vez.
    fn text(&mut self, text: &str) -> TextId {
        if let Some(&id) = self.texts.get(text) {
            return id;
        }

        let id = TextId(size(self.program.texts.len()));

        self.program.texts.push(text.to_owned());
        self.texts.insert(text.to_owned(), id);
        id
    }

    /// El nombre de un campo o de un método.
    fn member(&mut self, name: &str) -> MemberId {
        let name = self.text(name);

        if let Some(&id) = self.members.get(&name) {
            return id;
        }

        let id = MemberId(
            u16::try_from(self.program.members.len()).expect("ya se comprobó cuántos son"),
        );

        self.program.members.push(name);
        self.members.insert(name, id);
        id
    }

    /// Si cabe un nombre más. Los de los campos y los métodos ya se contaron, pero no los que llevan a una estructura que va
    /// dentro de otra, como `nacimiento.dia`.
    fn can_add_member(&self, name: &str) -> bool {
        self.program.members.len() < usize::from(u16::MAX)
            || self
                .texts
                .get(name)
                .is_some_and(|text| self.members.contains_key(text))
    }

    /// Cómo se escribió algo y en qué línea, para explicar un error al ejecutar.
    fn note(&mut self, name: &str, label: &str, place: Option<Location>) -> NoteId {
        let note = Note {
            name: self.text(name),
            label: self.text(label),
            line: place.map_or_else(Line::default, |place| Line {
                file: size(place.file.index()),
                line: place.start_line,
            }),
        };

        if let Some(&id) = self.notes.get(&note) {
            return id;
        }

        let id = NoteId(size(self.program.notes.len()));

        self.program.notes.push(note);
        self.notes.insert(note, id);
        id
    }

    /// El tipo que nombra un símbolo, si es uno de la memoria o una estructura.
    fn type_of(&self, id: SymbolId) -> Option<TypeId> {
        let symbol = self.names.symbol(id);

        if symbol.library == Some(Library::Memory) {
            Type::from_name(&symbol.name).map(library_type)
        } else {
            self.structures.get(&id).copied()
        }
    }

    /// La función de biblioteca que nombra un símbolo, si es una.
    fn library_function(&mut self, id: SymbolId) -> Generated<Option<LibraryId>> {
        let symbol = self.names.symbol(id);

        match symbol.library {
            None => return Ok(None),
            Some(Library::Standard | Library::Memory | Library::Gui) => {}
            Some(Library::Testing) => self.program.uses_testing = true,
        }
        if let Some(&known) = self.library.get(&id) {
            return Ok(Some(known));
        }

        let function = LibraryId(
            u16::try_from(self.program.library.len()).expect("las bibliotecas no son tan grandes"),
        );

        self.program.library.push(symbol.name.clone());
        self.library.insert(id, function);
        Ok(Some(function))
    }

    /// El símbolo del nombre que está en un lugar. Un programa sin errores los tiene todos.
    fn symbol_at(&self, place: Location) -> SymbolId {
        self.names.at(place).expect("el programa no tiene errores")
    }
}

/// Un tipo de la biblioteca: los primeros números son los suyos, en el orden del catálogo.
const fn library_type(kind: Type) -> TypeId {
    TypeId(kind as u16)
}

fn too_large(place: Location, message: &str) -> Box<Error> {
    Box::new(Error::new(Code::TooLarge, message, place))
}
