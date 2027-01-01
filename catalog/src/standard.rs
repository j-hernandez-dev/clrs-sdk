//! `clrs.lib.std`: archivos, matemáticas, cadenas y arreglos.

use crate::functions::{Accepts, Function, Returns, any, function, parameter};

/// La función que da cuántos elementos tiene un arreglo, o cuántas letras una cadena.
pub const LENGTH: &str = "Longitud";

/// La función que quita los decimales de un número.
pub const FLOOR: &str = "Piso";

/// La función que añade un elemento al final de un arreglo.
pub const APPEND: &str = "Agregar";

/// La función que añade un elemento en una posición de un arreglo.
pub const INSERT: &str = "Insertar";

/// La función que pone el mismo valor en las primeras posiciones de un arreglo.
pub const FILL: &str = "Rellenar";

/// La función que da el último elemento de un arreglo.
pub const LAST: &str = "Ultimo";

/// La función que quita el último elemento de un arreglo y lo da.
pub const TAKE_LAST: &str = "ExtraerUltimo";

/// La función que da un arreglo con lo que devuelve otra para cada elemento.
pub const MAP: &str = "Mapear";

/// La función que da un arreglo con los elementos que cumplen algo.
pub const FILTER: &str = "Filtrar";

/// La función que acumula los elementos en un solo valor.
pub const REDUCE: &str = "Reducir";

/// La función que dice si algún elemento cumple algo.
pub const ANY: &str = "Alguno";

/// La función que dice si todos los elementos cumplen algo.
pub const ALL: &str = "Todos";

/// La función que da dónde está el primer elemento que cumple algo.
pub const INDEX_WHERE: &str = "IndiceSi";

/// La función que llama a otra y sigue si falla.
pub const TRY: &str = "Intentar";

/// La función que produce un error si algo no se cumple.
pub const ENSURE: &str = "Asegurar";

/// La función que termina el programa.
pub const EXIT: &str = "TerminarPrograma";

/// Las que llaman con cada elemento a la función que reciben. Las escribe clrsc en cada programa que las usa.
pub const WALKERS: [&str; 6] = [MAP, FILTER, REDUCE, ANY, ALL, INDEX_WHERE];

/// Cómo se llama el parámetro donde se recibe una función.
pub const RECEIVED_FUNCTION: &str = "funcion";

/// Las que llaman a la función que reciben. Todas las escribe clrsc.
pub fn callers() -> impl Iterator<Item = &'static str> {
    WALKERS.into_iter().chain([TRY])
}

/// Cuál de sus argumentos es la función a la que llama una de ésas. Nada, si no es una de ellas.
pub fn received_argument(name: &str) -> Option<usize> {
    if name == TRY {
        Some(0)
    } else {
        WALKERS.contains(&name).then_some(1)
    }
}

/// Cuántos argumentos da a la función que recibe una de las que recorren un arreglo: el elemento y, en `Reducir`, antes lo
/// acumulado. Nada, si no es una de ellas.
pub fn arguments_given(name: &str) -> Option<u8> {
    WALKERS
        .contains(&name)
        .then_some(if name == REDUCE { 2 } else { 1 })
}

/// Las que cambian un arreglo o el disco, dan algo distinto cada vez, llaman a otra función o detienen el programa.
pub(crate) const WITH_EFFECTS: [&str; 31] = [
    "LeerArchivo",
    "ExisteArchivo",
    "PesoArchivo",
    "CrearArchivo",
    "AnexarTexto",
    "EliminarArchivo",
    "SobrescribirArchivo",
    "UltimaModificacion",
    "MoverArchivo",
    "CopiarArchivo",
    "LeerBytes",
    "EscribirBytes",
    "Aleatorio",
    "Agregar",
    "Eliminar",
    "Insertar",
    "Ordenar",
    "Invertir",
    "ExtraerUltimo",
    "Rellenar",
    MAP,
    FILTER,
    REDUCE,
    ANY,
    ALL,
    INDEX_WHERE,
    "LanzarError",
    ENSURE,
    TRY,
    EXIT,
    "EscribirError",
];

pub(crate) const FUNCTIONS: &[Function] = &[
    function("LeerArchivo", &[any("ruta")], Returns::Text).waiting(),
    function("ExisteArchivo", &[any("ruta")], Returns::Boolean).waiting(),
    function("PesoArchivo", &[any("ruta")], Returns::Number).waiting(),
    function("CrearArchivo", &[any("ruta")], Returns::Nothing).waiting(),
    function(
        "AnexarTexto",
        &[any("ruta"), any("contenido")],
        Returns::Nothing,
    )
    .waiting(),
    function("EliminarArchivo", &[any("ruta")], Returns::Nothing).waiting(),
    function(
        "SobrescribirArchivo",
        &[any("ruta"), any("contenido")],
        Returns::Nothing,
    )
    .waiting(),
    function("UltimaModificacion", &[any("ruta")], Returns::Unknown).waiting(),
    function(
        "MoverArchivo",
        &[any("origen"), any("destino")],
        Returns::Nothing,
    )
    .waiting(),
    function(
        "CopiarArchivo",
        &[any("origen"), any("destino")],
        Returns::Nothing,
    )
    .waiting(),
    function("LeerBytes", &[any("ruta")], Returns::Array).waiting(),
    function(
        "EscribirBytes",
        &[any("ruta"), any("bytes")],
        Returns::Nothing,
    )
    .waiting(),
    function("Absoluto", &[any("numero")], Returns::Number),
    function("Minimo", &[any("a"), any("b")], Returns::Number),
    function("Maximo", &[any("a"), any("b")], Returns::Number),
    function("Redondear", &[any("numero")], Returns::Number),
    function("Piso", &[any("numero")], Returns::Number),
    function("Techo", &[any("numero")], Returns::Number),
    function("Truncar", &[any("numero")], Returns::Number),
    function("RaizCuadrada", &[any("numero")], Returns::Number),
    function("RaizCubica", &[any("numero")], Returns::Number),
    function("Exponencial", &[any("numero")], Returns::Number),
    function("LogaritmoN", &[any("numero")], Returns::Number),
    function("Logaritmo10", &[any("numero")], Returns::Number),
    function("Logaritmo2", &[any("numero")], Returns::Number),
    function("Seno", &[any("radianes")], Returns::Number),
    function("Coseno", &[any("radianes")], Returns::Number),
    function("Tangente", &[any("radianes")], Returns::Number),
    function("Arcoseno", &[any("numero")], Returns::Number),
    function("Arcocoseno", &[any("numero")], Returns::Number),
    function("Arcotangente", &[any("numero")], Returns::Number),
    function("Arcotangente2", &[any("y"), any("x")], Returns::Number),
    function("SenoHiperbolico", &[any("numero")], Returns::Number),
    function("CosenoHiperbolico", &[any("numero")], Returns::Number),
    function("TangenteHiperbolica", &[any("numero")], Returns::Number),
    function("ArcosenoHiperbolico", &[any("numero")], Returns::Number),
    function("ArcocosenoHiperbolico", &[any("numero")], Returns::Number),
    function("ArcotangenteHiperbolica", &[any("numero")], Returns::Number),
    function("ARadianes", &[any("grados")], Returns::Number),
    function("AGrados", &[any("radianes")], Returns::Number),
    function("PI", &[], Returns::Number),
    function("E", &[], Returns::Number),
    function(
        "Aleatorio",
        &[any("minimo"), any("maximo")],
        Returns::Number,
    ),
    function("Longitud", &[any("estructura")], Returns::Number),
    function(
        "CaracterEn",
        &[any("cadena"), any("posicion")],
        Returns::Text,
    ),
    function(
        "Subcadena",
        &[any("cadena"), any("inicio"), any("fin")],
        Returns::Text,
    ),
    function("AMayusculas", &[any("cadena")], Returns::Text),
    function("AMinusculas", &[any("cadena")], Returns::Text),
    function("Recortar", &[any("cadena")], Returns::Text),
    function("RecortarInicio", &[any("cadena")], Returns::Text),
    function("RecortarFin", &[any("cadena")], Returns::Text),
    function(
        "Reemplazar",
        &[any("cadena"), any("viejo"), any("nuevo")],
        Returns::Text,
    ),
    function(
        "ReemplazarPrimero",
        &[any("cadena"), any("viejo"), any("nuevo")],
        Returns::Text,
    ),
    function(
        "Dividir",
        &[any("cadena"), any("separador")],
        Returns::Array,
    ),
    function("Lineas", &[any("cadena")], Returns::Array),
    function("Comparar", &[any("a"), any("b")], Returns::Number),
    function("Repetir", &[any("cadena"), any("veces")], Returns::Text),
    function(
        "RellenarInicio",
        &[any("cadena"), any("ancho"), any("relleno")],
        Returns::Text,
    ),
    function(
        "RellenarFin",
        &[any("cadena"), any("ancho"), any("relleno")],
        Returns::Text,
    ),
    function(
        "Formatear",
        &[any("numero"), any("decimales")],
        Returns::Text,
    ),
    function("EsCadenaNumerica", &[any("cadena")], Returns::Boolean),
    function("EsVacia", &[any("cadena")], Returns::Boolean),
    function(
        "EmpiezaCon",
        &[any("cadena"), any("texto")],
        Returns::Boolean,
    ),
    function(
        "TerminaCon",
        &[any("cadena"), any("texto")],
        Returns::Boolean,
    ),
    function("Agregar", &[any("arreglo"), any("valor")], Returns::Array),
    function("Eliminar", &[any("arreglo"), any("indice")], Returns::Array),
    function(
        "Insertar",
        &[any("arreglo"), any("indice"), any("valor")],
        Returns::Array,
    ),
    function("IndiceDe", &[any("arreglo"), any("valor")], Returns::Number),
    function(
        "Contiene",
        &[any("arreglo"), any("valor")],
        Returns::Boolean,
    ),
    function("Ordenar", &[any("arreglo")], Returns::Array),
    function("Invertir", &[any("arreglo")], Returns::Array),
    function("Copiar", &[any("arreglo")], Returns::Array),
    function("Unir", &[any("arreglo"), any("separador")], Returns::Text),
    function(
        "UltimoIndiceDe",
        &[any("arreglo"), any("valor")],
        Returns::Number,
    ),
    function(LAST, &[any("arreglo")], Returns::Unknown),
    function(TAKE_LAST, &[any("arreglo")], Returns::Unknown),
    function(
        FILL,
        &[any("arreglo"), any("valor"), any("cantidad")],
        Returns::Array,
    ),
    function(
        "BuscarBinario",
        &[any("arreglo"), any("valor")],
        Returns::Number,
    ),
    function(
        MAP,
        &[
            any("arreglo"),
            parameter(RECEIVED_FUNCTION, Accepts::Function),
        ],
        Returns::Array,
    ),
    function(
        FILTER,
        &[
            any("arreglo"),
            parameter(RECEIVED_FUNCTION, Accepts::Function),
        ],
        Returns::Array,
    ),
    function(
        REDUCE,
        &[
            any("arreglo"),
            parameter(RECEIVED_FUNCTION, Accepts::Function),
            any("inicial"),
        ],
        Returns::Unknown,
    ),
    function(
        ANY,
        &[
            any("arreglo"),
            parameter(RECEIVED_FUNCTION, Accepts::Function),
        ],
        Returns::Boolean,
    ),
    function(
        ALL,
        &[
            any("arreglo"),
            parameter(RECEIVED_FUNCTION, Accepts::Function),
        ],
        Returns::Boolean,
    ),
    function(
        INDEX_WHERE,
        &[
            any("arreglo"),
            parameter(RECEIVED_FUNCTION, Accepts::Function),
        ],
        Returns::Number,
    ),
    function("TipoDe", &[any("valor")], Returns::Text),
    function("EsNumero", &[any("valor")], Returns::Boolean),
    function("EsCadena", &[any("valor")], Returns::Boolean),
    function("EsLogico", &[any("valor")], Returns::Boolean),
    function("EsArreglo", &[any("valor")], Returns::Boolean),
    function("EsEntero", &[any("valor")], Returns::Boolean),
    function("EsFinito", &[any("valor")], Returns::Boolean),
    function("ANumero", &[any("valor")], Returns::Number),
    function("ACadena", &[any("valor")], Returns::Text),
    function("ALogico", &[any("valor")], Returns::Boolean),
    function("CodigoDeCaracter", &[any("caracter")], Returns::Number),
    function("CaracterDeCodigo", &[any("codigo")], Returns::Text),
    function(
        "ACadenaEnBase",
        &[any("numero"), any("base")],
        Returns::Text,
    ),
    function(
        "LeerEnteroEnBase",
        &[any("texto"), any("base")],
        Returns::Number,
    ),
    function("CodificarUTF8", &[any("cadena")], Returns::Array),
    function("DecodificarUTF8", &[any("bytes")], Returns::Text),
    function("LanzarError", &[any("mensaje")], Returns::Never),
    function(
        ENSURE,
        &[any("condicion"), any("mensaje")],
        Returns::Nothing,
    ),
    function(
        TRY,
        &[
            parameter(RECEIVED_FUNCTION, Accepts::Function),
            any("argumentos"),
        ],
        Returns::Unknown,
    ),
    function("ObtenerError", &[], Returns::Unknown),
    function(EXIT, &[any("codigo")], Returns::Never),
    function("EscribirError", &[any("mensaje")], Returns::Nothing),
];
