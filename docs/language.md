# El lenguaje

Las reglas de CLRS. Las aplica [`clrsc`](internals/architecture.md#cómo-analiza-un-programa-clrsc), con el mismo resultado en la terminal,
en los editores y en el depurador. Lo que añaden las bibliotecas está con cada una: [estándar](libraries/standard.md),
[ventanas](libraries/gui.md), [pruebas](libraries/testing.md) y [memoria](libraries/memory.md).

```clrs
incluir "clrs.lib.std"

/* El promedio de un arreglo
   que no está vacío. */
Promedio(datos[])
    suma = 0
    para i = 0 hasta Longitud(datos) - 1
        suma = suma + datos[i]
    retornar suma / Longitud(datos)

Principal()
    notas = [8, 9, 10]

    si Promedio(notas) >= 9  // un comentario de una línea
        escribir "Muy bien"
    sino
        escribir "Sigue así"
```

## Forma

- **La sangría hace los bloques.** Una instrucción termina con su línea y sólo continúa en la siguiente dentro de `()` o `[]`. Una
  cadena también termina en su línea.
- **Un comentario** va desde `//` hasta el final de la línea, o entre `/*` y `*/`, en una línea o en varias.
- **Un nombre** empieza con una letra o `_` y sigue con letras, números o `_`. Distingue las mayúsculas, y no lleva acentos ni `ñ`.
- **Son palabras reservadas** `si`, `sino`, `mientras`, `para`, `hasta`, `bajahasta`, `paso`, `retornar`, `leer`, `escribir`, `incluir`, `y`,
  `o`, `no`, `VERDAD`, `FALSO` y `NULO`.

## Instrucciones

| Instrucción | Qué hace |
| --- | --- |
| `x = 5`, `datos[i] = 5` | Guarda un valor en una variable o en una posición |
| `escribir a, b` | Muestra uno o varios valores, separados por espacios |
| `leer a, b` | Pide una línea para cada variable, que ya tiene que existir. Da un número o un lógico si lo escrito lo es; si no, una cadena |
| `si`, `sino si`, `sino` | Ejecuta un bloque u otro |
| `mientras condición` | Repite su bloque mientras la condición se cumple |
| `para i = 0 hasta n` | [Repite contando](#ciclo-para) |
| `Nombre(a, b)` y debajo un bloque | Declara una función |
| `Nombre(1, 2)` | La llama |
| `retornar valor` | Termina la función y da un valor. Siempre lleva uno |
| `incluir "ruta"` | Usa [otro archivo](#inclusión-de-archivos) o una [biblioteca](#inclusión-de-bibliotecas) |

Las instrucciones de fuera de las funciones también se ejecutan, en su orden. `Principal` se llama sola, en el lugar donde está declarada.

### Ciclo `para`

La regla es `para id = expr (hasta | bajahasta) expr [paso expr]`. Las cuatro formas siguen a CLRS: `hasta` (*to*), `bajahasta`
(*downto*) y la cláusula opcional `paso` (*by*), siempre al final del encabezado.

- El límite también cuenta, si el paso llega a él. Se vuelve a calcular en cada vuelta.
- El paso es un número mayor que cero, también con `bajahasta`. Uno escrito que no lo es se señala al analizar; uno calculado se comprueba
  en cada vuelta.

### Operadores

De mayor a menor precedencia: los índices y los campos (`x.datos[0].clave`), `*` delante de un puntero, `^` (asocia por la derecha y admite
un exponente con signo), los signos `-` y `+`, `*` `/` `%`, `+` `-`, las comparaciones (no se encadenan), `no`, `y`, `o`.

- `==` y `!=` son opuestos y estrictos: `1 == "1"` es `FALSO`, y dos arreglos sólo son iguales si son el mismo.
- `+` con una cadena une los dos textos: `"a" + 1` es `"a1"`.
- `y` y `o` sólo calculan el segundo lado si hace falta, y dan uno de los dos: `NULO o 5` es `5`.
- En una condición, `0`, `""`, `NULO` y lo que no es un número (`NaN`) valen como `FALSO`. Lo demás, como `VERDAD`, también `[]`.

## Valores

| Clase | Cómo se escribe |
| --- | --- |
| Número | `12`, `3.5`, `1e3`. Los enteros son exactos hasta 2⁵³ |
| Cadena | `"hola"`, con `\n`, `\t`, `\"`, `\r` y `\b`. Sus caracteres se leen con `texto[i]`, pero no se cambian |
| Lógico | `VERDAD`, `FALSO` |
| Nulo | `NULO`. Es lo que hay en una posición sin valor y lo que da una función sin `retornar` |
| Arreglo | `[1, "dos", [3, 4]]`, con valores de cualquier clase |
| Función | Su nombre sin paréntesis: `f = Doble`, y después `f(2)` o `Mapear(datos, f)` |
| Puntero | Sólo con [`clrs.lib.mem`](libraries/memory.md) |

Una variable puede cambiar de clase con una asignación, pero nada se convierte en arreglo por usarlo como si lo fuera. `escribir` muestra
los valores como se escriben en CLRS.

### Arreglos

- **Se crean** con `[]` o con sus valores antes de escribir en sus posiciones. Escribir en una posición lee la variable: no la declara.
- **Un índice** es un entero desde cero. Leer donde no hay valor da `NULO`. Escribir más allá del final alarga el arreglo.
- **No se copian solos.** Asignarlos o pasarlos a una función da el mismo arreglo: dentro de ella, `datos[0] = 1` cambia el de fuera.
- **Sus literales** separan los elementos con comas, sin huecos ni una coma final. `matriz[fila][columna]` es un acceso sobre un nombre:
  `[1, 2][0]` no es válido.

## Variables

El programa y cada función son regiones. Los cuerpos de `si`, `sino si`, `sino`, `mientras` y `para`, y el propio `para` para su
variable, abren bloques.

- **Asignar un nombre que ya se ve** en la misma región lo cambia; uno nuevo se declara en el bloque donde está.
- **Leer** una variable antes de su primera asignación, o fuera de su bloque, es un error.
- **Una función** lee las variables de fuera, pero un nombre que ella asigna es suyo en toda la función.

## Funciones

- **Se pueden llamar** antes de declararse. No se pueden declarar dos veces.
- **Una llamada da un argumento por parámetro**, también a un método y a una función de biblioteca. Si no, el error es
  `CLRS_ARGUMENT_COUNT` y señala los que sobran o, si faltan, la llamada. Sólo se puede omitir la `cantidad` de `Reservar` y de las que
  reservan como ella.
- **`datos[]` y `matriz[][]`** en un parámetro dicen a quien lee que se espera un arreglo o una matriz. No lo comprueban.
- **`Principal`** no puede tener parámetros.
- **Una función dentro de otra** usa también las variables de la que la contiene.
- **Una función sin instrucciones** se escribe con el comentario `// Subproceso sin instrucciones` debajo de su encabezado, más adentro. Es
  la marca que pone el [diagrama](https://github.com/j-hernandez-dev/clrs-kit-esp/blob/main/docs/tools/diagrams.md#cómo-cambia-el-código) de
  CLRS Kit Español.

## Estructuras y campos

Son de `clrs.lib.mem`; sus reglas están en [su documento](libraries/memory.md#estructuras). La gramática las lee siempre, y el análisis
avisa con `CLRS_LIBRARY_NOT_INCLUDED` si el archivo no ve la biblioteca. `y` y `o` son operadores, salvo con un punto delante o con `:`
detrás: entonces son el nombre de un campo.

## Inclusión de archivos

La cabecera de un programa sólo admite inclusiones: `incluir "ruta"`. En otro lugar es un error. La ruta termina en `.clrs` y empieza con
`./` o `../`, desde la carpeta del archivo que la escribe, o con `/`, desde la raíz de su unidad.

- **Identidad:** dos escrituras de una ruta que llegan al mismo archivo son el mismo archivo. Repetirlo en una cabecera es un error;
  llegar a él por dos caminos, no.
- **Orden:** cada archivo se ejecuta una vez, después de los que incluye. Su `Principal` termina antes de que empiece el siguiente.
- **Visibilidad:** un archivo ve lo que incluye, de forma transitiva, y nunca al que lo incluye.
- **Choques:** si dos archivos que no se ven declaran el mismo nombre global, el error está en el `incluir` que los reúne.

### Inclusión de bibliotecas

`incluir "clrs.lib.std"` usa la misma instrucción. Un nombre sin carpetas ni extensión `.clrs` es el de una biblioteca.

- **Sin archivos:** una biblioteca no se lee del disco. Un programa que sólo incluye bibliotecas funciona sin guardar.
- **Visibilidad:** cada función pertenece a una biblioteca, y un archivo la ve si la incluye él o uno de los que incluye.
- **Nombres libres:** declarar una función con el nombre de una de biblioteca la oculta sólo en los archivos que ven esa versión. Los
  demás siguen usando la de la biblioteca.

## Errores

Lo que fallaría siempre se dice al analizar, y el programa no se ejecuta. Lo que depende de un parámetro, de otro archivo o de un cálculo se
dice al ejecutar, con las mismas palabras.

**Los de sintaxis** dicen qué se esperaba y reconocen las equivocaciones más comunes: una palabra reservada usada como nombre, `=` en lugar
de `==`, comparaciones encadenadas, dos instrucciones en una línea, cadenas sin cerrar, letras con acento en un nombre, símbolos de otros
lenguajes y caracteres invisibles. Se señala siempre algo escrito: si falta el final de una línea, lo último que hay en ella.

**Los de un archivo incluido** señalan la línea `incluir` por la que se llegó a él, y llevan aparte el mensaje y el lugar de verdad. La
terminal los presenta con `↳ Archivo x, línea N, columna M`.

| Código | Qué pasó |
| --- | --- |
| `CLRS_INCLUDE_INVALID_PATH` | La forma de la ruta no se admite, o no hay una biblioteca con ese nombre |
| `CLRS_INCLUDE_NOT_FOUND` | El archivo no existe |
| `CLRS_INCLUDE_UNREADABLE` | El archivo existe, pero no se pudo leer |
| `CLRS_INCLUDE_DUPLICATE` | El archivo o la biblioteca se repite en la misma cabecera |
| `CLRS_INCLUDE_CYCLE` | La inclusión cierra un ciclo; el mensaje muestra el recorrido |
| `CLRS_INCLUDE_COLLISION` | Dos archivos que no se ven declaran el mismo nombre global |
| `CLRS_INCLUDE_FAILED` | Un archivo incluido tiene errores propios |
| `CLRS_INCLUDE_UNSAVED` | El documento del editor no se ha guardado y no tiene carpeta |
| `CLRS_LIBRARY_NOT_INCLUDED` | Se usa una función de una biblioteca que el archivo no ve. Dice cuál, y de ahí sale la corrección rápida |
