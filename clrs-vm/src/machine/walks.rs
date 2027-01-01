//! Lo que necesitan `Mapear`, `Filtrar` y las demás que llaman a una función con cada elemento de un arreglo. El ciclo lo escribe
//! clrsc, como si fueran funciones del programa.

use bytecode::{Count, TextId};
use catalog::standard::RECEIVED_FUNCTION;
use catalog::values::{Kind, explain_argument, explain_received_function};

use super::Machine;
use crate::library::{check_first, describe};
use crate::value::Packed;

impl Machine<'_> {
    /// Comprueba lo que recibe la función que se llama así, que da esa cantidad de argumentos a la suya. Da cuántos elementos tiene
    /// el arreglo.
    pub(super) fn start_walk(
        &self,
        [array, callee]: [Packed; 2],
        count: Count,
        name: TextId,
    ) -> Result<Packed, String> {
        let name = self.name(name);
        let given = usize::from(count.0);

        check_first(name, &[Kind::Array], array.value())?;

        let Some((_, function, minimum, maximum)) = self.callee(callee.value()) else {
            return Err(explain_argument(
                name,
                RECEIVED_FUNCTION,
                "el nombre de una función, sin paréntesis",
                &format!("es {}", describe(callee)),
            ));
        };

        if !(minimum..=maximum).contains(&given) {
            return Err(explain_received_function(
                name, given, function, minimum, maximum,
            ));
        }

        let length = self
            .heap
            .array(array.as_array().expect("es un arreglo"))
            .len();

        #[allow(clippy::cast_precision_loss, reason = "ninguno es tan largo")]
        Ok(Packed::number(length as f64))
    }

    /// El elemento de una posición. La función recibida puede haber quitado los últimos: entonces es NULO.
    pub(super) fn visit_item(&mut self, array: Packed, index: Packed) -> Packed {
        let (Some(array), Some(index)) = (array.as_array(), index.as_number()) else {
            return Packed::NULL;
        };

        self.heap.library_work += 1;
        self.heap.array(array).get(super::whole(index)).or_null()
    }

    /// Por qué no sirve lo que respondió una función.
    #[cold]
    pub(super) fn explain_answer(&self, callee: Packed, answer: Packed, index: Packed) -> String {
        let name = self.callee(callee.value()).map_or("", |(_, name, ..)| name);
        let place = super::whole(index.as_number().unwrap_or_default());

        format!(
            "«{name}» devolvió {} con el elemento de la posición {place}, y se necesita VERDAD o FALSO.",
            describe(answer.or_null())
        )
    }
}
