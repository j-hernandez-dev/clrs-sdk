//! Las ayudas de `clrs.lib.std`.

use super::{Entry, entry};
use crate::values::Kind;

pub(super) const ENTRIES: &[Entry] = &[
    entry("LeerArchivo", "Lee todo el texto de un archivo. Si no existe, devuelve una cadena vacía."),
    entry("ExisteArchivo", "Determina si un archivo existe."),
    entry("PesoArchivo", "Obtiene el tamaño de un archivo en bytes. Si no existe, devuelve 0."),
    entry("CrearArchivo", "Crea un archivo vacío. Si ya existe, borra lo que tenía."),
    entry(
        "AnexarTexto",
        "Agrega contenido al final de un archivo. Si no existe, lo crea.",
    ),
    entry("EliminarArchivo", "Elimina un archivo. Si no existe, no hace nada."),
    entry(
        "SobrescribirArchivo",
        "Sustituye todo el contenido de un archivo. Si no existe, lo crea.",
    ),
    entry(
        "UltimaModificacion",
        "Obtiene la fecha y la hora en que se cambió un archivo, como `\"2026-12-31 14:50:24\"`. Si no existe, devuelve NULO.",
    )
    .returning(&[Kind::Text, Kind::Null]),
    entry(
        "MoverArchivo",
        "Cambia un archivo de lugar o de nombre. Si el destino ya existe, se produce un error.",
    ),
    entry(
        "CopiarArchivo",
        "Crea una copia de un archivo. Si el destino ya existe, se produce un error.",
    ),
    entry(
        "LeerBytes",
        "Obtiene los bytes de un archivo como un arreglo de números de 0 a 255. Si no existe, devuelve un arreglo vacío.",
    ),
    entry(
        "EscribirBytes",
        "Sustituye todo el contenido de un archivo por los bytes de un arreglo. Si no existe, lo crea.",
    ),
    entry("Absoluto", "Obtiene el valor absoluto de un número."),
    entry("Minimo", "Obtiene el menor de dos números."),
    entry("Maximo", "Obtiene el mayor de dos números."),
    entry("Redondear", "Redondea un número al entero más cercano. Justo en medio, sube: `Redondear(2.5)` es 3."),
    entry("Piso", "Obtiene el entero inferior de un número."),
    entry("Techo", "Obtiene el entero superior de un número."),
    entry("Truncar", "Quita los decimales de un número."),
    entry("RaizCuadrada", "Calcula la raíz cuadrada de un número."),
    entry("RaizCubica", "Calcula la raíz cúbica de un número."),
    entry(
        "Exponencial",
        "Calcula el número de Euler elevado al valor indicado.",
    ),
    entry("LogaritmoN", "Calcula el logaritmo natural."),
    entry("Logaritmo10", "Calcula el logaritmo en base 10."),
    entry("Logaritmo2", "Calcula el logaritmo en base 2."),
    entry("Seno", "Calcula el seno de un ángulo en radianes."),
    entry("Coseno", "Calcula el coseno de un ángulo en radianes."),
    entry("Tangente", "Calcula la tangente de un ángulo en radianes."),
    entry("Arcoseno", "Calcula el arcoseno."),
    entry("Arcocoseno", "Calcula el arcocoseno."),
    entry("Arcotangente", "Calcula la arcotangente, entre -π/2 y π/2."),
    entry(
        "Arcotangente2",
        "Calcula el ángulo del punto `(x, y)`, entre -π y π. Distingue los cuatro cuadrantes y admite `x = 0`.",
    ),
    entry("SenoHiperbolico", "Calcula el seno hiperbólico."),
    entry("CosenoHiperbolico", "Calcula el coseno hiperbólico."),
    entry("TangenteHiperbolica", "Calcula la tangente hiperbólica."),
    entry("ArcosenoHiperbolico", "Calcula el arcoseno hiperbólico."),
    entry(
        "ArcocosenoHiperbolico",
        "Calcula el arcocoseno hiperbólico de un número desde 1.",
    ),
    entry(
        "ArcotangenteHiperbolica",
        "Calcula la arcotangente hiperbólica de un número entre -1 y 1.",
    ),
    entry("ARadianes", "Convierte grados a radianes."),
    entry("AGrados", "Convierte radianes a grados."),
    entry("PI", "Obtiene el valor de π."),
    entry("E", "Obtiene el número de Euler."),
    entry("Aleatorio", "Genera un número aleatorio con decimales, desde el mínimo y sin llegar al máximo. Para un dado: `Piso(Aleatorio(1, 7))`."),
    entry(
        "Longitud",
        "Obtiene la longitud de una cadena o un arreglo.",
    ),
    entry("CaracterEn", "Obtiene el carácter ubicado en una posición. Si no hay ninguno, devuelve una cadena vacía."),
    entry("Subcadena", "Obtiene la parte de una cadena que va desde `inicio` y no llega a `fin`. Con un arreglo, da otro arreglo."),
    entry("AMayusculas", "Convierte una cadena a mayúsculas."),
    entry("AMinusculas", "Convierte una cadena a minúsculas."),
    entry("Recortar", "Elimina los espacios al inicio y al final."),
    entry("RecortarInicio", "Elimina los espacios al inicio."),
    entry("RecortarFin", "Elimina los espacios al final."),
    entry("Reemplazar", "Reemplaza todas las apariciones de un texto."),
    entry(
        "ReemplazarPrimero",
        "Reemplaza sólo la primera aparición de un texto.",
    ),
    entry("Dividir", "Divide una cadena utilizando un separador. Con `\"\"`, da sus caracteres."),
    entry(
        "Lineas",
        "Obtiene las líneas de una cadena. También separa las de un archivo de Windows.",
    ),
    entry(
        "Comparar",
        "Compara dos cadenas por orden alfabético, como `Ordenar`: -1 si `a` va antes, 1 si va después y 0 si van juntas.",
    ),
    entry("Repetir", "Repite una cadena varias veces seguidas."),
    entry(
        "RellenarInicio",
        "Añade el relleno al inicio hasta llegar al ancho: `RellenarInicio(\"7\", 3, \"0\")` es `\"007\"`.",
    ),
    entry(
        "RellenarFin",
        "Añade el relleno al final hasta llegar al ancho. Si ya lo tiene, la cadena no cambia.",
    ),
    entry(
        "Formatear",
        "Escribe un número con esa cantidad de decimales: `Formatear(2.5, 2)` es `\"2.50\"`.",
    ),
    entry(
        "EsCadenaNumerica",
        "Determina si una cadena representa un número.",
    ),
    entry("EsVacia", "Determina si una cadena no tiene caracteres, o un arreglo, elementos."),
    entry(
        "EmpiezaCon",
        "Determina si una cadena comienza con otro texto.",
    ),
    entry(
        "TerminaCon",
        "Determina si una cadena termina con otro texto.",
    ),
    entry("Agregar", "Agrega un elemento al final de un arreglo."),
    entry("Eliminar", "Elimina el elemento ubicado en un índice. Uno negativo cuenta desde el final."),
    entry("Insertar", "Inserta un elemento en un índice y mueve los siguientes. Uno negativo cuenta desde el final."),
    entry("IndiceDe", "Obtiene el índice donde un elemento está por primera vez, o un texto dentro de otro. Si no está, devuelve -1."),
    entry("Contiene", "Determina si un arreglo contiene un elemento, o una cadena, otro texto."),
    entry("Ordenar", "Ordena un arreglo de menor a mayor: los números por su valor, y lo demás, por orden alfabético."),
    entry(
        "Invertir",
        "Invierte el orden de los elementos de un arreglo.",
    ),
    entry(
        "Copiar",
        "Crea una copia independiente de un arreglo y de todos los que contiene.",
    ),
    entry(
        "Unir",
        "Une los elementos de un arreglo mediante un separador.",
    ),
    entry("UltimoIndiceDe", "Obtiene el índice donde un elemento está por última vez, o un texto dentro de otro. Si no está, devuelve -1."),
    entry(
        "Ultimo",
        "Obtiene el último elemento de un arreglo, sin quitarlo. Si está vacío, devuelve NULO.",
    ),
    entry(
        "ExtraerUltimo",
        "Quita el último elemento de un arreglo y lo devuelve. Si está vacío, devuelve NULO.",
    ),
    entry(
        "Rellenar",
        "Pone un valor en las primeras posiciones de un arreglo, que crece si es más corto: `Rellenar([], 0, 3)` es \
         `[0, 0, 0]`. Si el valor es un arreglo, cada posición recibe su propia copia.",
    ),
    entry(
        "BuscarBinario",
        "Obtiene el índice de un elemento en un arreglo que ya está ordenado, como lo deja `Ordenar`. Si no está, devuelve \
         -1.",
    ),
    entry(
        "Mapear",
        "Llama a una función con cada elemento de un arreglo y obtiene otro con lo que devuelve: `Mapear([1, 2], Doble)` es \
         `[2, 4]`.",
    ),
    entry(
        "Filtrar",
        "Obtiene un arreglo con los elementos para los que la función devuelve VERDAD.",
    ),
    entry(
        "Reducir",
        "Acumula los elementos en un solo valor. Llama a la función con lo acumulado, que al empezar es el valor inicial, y con cada \
         elemento: `Reducir([3, 5], Sumar, 0)` es 8.",
    ),
    entry(
        "Alguno",
        "Determina si la función devuelve VERDAD con algún elemento. Si el arreglo está vacío, devuelve FALSO.",
    ),
    entry(
        "Todos",
        "Determina si la función devuelve VERDAD con todos los elementos. Si el arreglo está vacío, devuelve VERDAD.",
    ),
    entry(
        "IndiceSi",
        "Obtiene el índice del primer elemento con el que la función devuelve VERDAD. Si no hay ninguno, devuelve -1.",
    ),
    entry(
        "TipoDe",
        "Obtiene de qué tipo es un valor: `\"numero\"`, `\"cadena\"`, `\"logico\"`, `\"nulo\"`, `\"arreglo\"`, `\"funcion\"` o \
         `\"puntero\"`.",
    ),
    entry("EsNumero", "Determina si un valor es de tipo número."),
    entry("EsCadena", "Determina si un valor es de tipo cadena."),
    entry("EsLogico", "Determina si un valor es de tipo lógico."),
    entry("EsArreglo", "Determina si un valor es un arreglo."),
    entry(
        "EsEntero",
        "Determina si un valor es un número sin decimales.",
    ),
    entry(
        "EsFinito",
        "Determina si un valor es un número y no es infinito ni `NaN`.",
    ),
    entry("ANumero", "Convierte un valor a número. Si no se puede, devuelve `NaN`."),
    entry("ACadena", "Convierte un valor a cadena, como lo muestra `escribir`."),
    entry("ALogico", "Convierte un valor a lógico. Da FALSO con `0`, `\"\"`, `NULO` y `NaN`."),
    entry(
        "CodigoDeCaracter",
        "Obtiene el número de un carácter en Unicode. El de `\"A\"` es 65.",
    ),
    entry(
        "CaracterDeCodigo",
        "Obtiene el carácter que tiene un número en Unicode, de 0 a 1114111.",
    ),
    entry(
        "ACadenaEnBase",
        "Escribe un entero en una base de 2 a 36: `ACadenaEnBase(5, 2)` es `\"101\"`.",
    ),
    entry(
        "LeerEnteroEnBase",
        "Obtiene el entero escrito en una base de 2 a 36: `LeerEnteroEnBase(\"101\", 2)` es 5. Si no hay uno, da `NaN`.",
    ),
    entry(
        "CodificarUTF8",
        "Obtiene los bytes de una cadena, de 0 a 255.",
    ),
    entry(
        "DecodificarUTF8",
        "Obtiene la cadena que forman unos bytes, de 0 a 255.",
    ),
    entry(
        "LanzarError",
        "Produce un error con un mensaje. Si nadie lo atrapa con `Intentar`, el programa se detiene.",
    ),
    entry(
        "Asegurar",
        "Produce un error con un mensaje si una condición es FALSO: `Asegurar(monto > 0, \"El monto debe ser positivo\")`.",
    ),
    entry(
        "Intentar",
        "Llama a una función y obtiene lo que devuelve. Si falla, devuelve NULO y el programa sigue: `ObtenerError` dice por qué \
         falló. Sus argumentos van en un arreglo, o `[]` si no recibe ninguno: `Intentar(Retirar, [100, 500])`.",
    ),
    entry(
        "ObtenerError",
        "Obtiene el mensaje del error que atrapó el último `Intentar`. Si no hubo ninguno, devuelve NULO.",
    )
    .returning(&[Kind::Text, Kind::Null]),
    entry(
        "TerminarPrograma",
        "Termina el programa en ese momento. El código es un entero de 0 a 255 que recibe quien lo ejecutó: 0 dice que todo \
         salió bien.",
    ),
    entry(
        "EscribirError",
        "Escribe una línea en la salida de errores, aparte de lo que muestra `escribir`. No detiene el programa.",
    ),
];
