# El lenguaje

Las reglas de CLRS que hay que conservar al cambiar algo. Las aplica [`clrsc`](development.md#cómo-analiza-un-programa-clrsc), con el
mismo resultado en la terminal, en los editores y en el depurador. Sus bibliotecas tienen documentos aparte:
[estándar](standard-library.md), [ventanas](gui-library.md), [pruebas](testing-library.md) y [memoria](memory-library.md).

## Sintaxis

```clrs
resultado = Sumar(10, 20)  // asignación
frutas = ["manzana", "pera", "uva"]
matriz = [[1, 2], [3, 4]]

si resultado == 30         // comparación de igualdad
    escribir resultado
```

- **La sangría hace los bloques.** Una instrucción termina con su línea y sólo continúa en la siguiente dentro de `()` o `[]`. Una
  cadena también termina en su línea.
- **Los literales de arreglo** separan sus elementos con comas. Admiten `[]`, valores de distinta clase y otros arreglos dentro; no
  admiten huecos ni una coma final. `matriz[fila][columna]` es un acceso sobre un nombre, y `[1, 2][0]` no es válido.
- **Una función sin instrucciones** se escribe con el comentario `// Subproceso sin instrucciones` debajo de su encabezado, más
  adentro. Es la marca que pone el [diagramador](https://github.com/j-hernandez-dev/clrs-kit-esp/blob/main/docs/visualization/flow-diagrams.md#cómo-cambia-el-código) de CLRS Kit.

### Precedencia de los operadores

De mayor a menor: los índices y los campos (`x.datos[0].clave`), `*` delante de un puntero, `^` (asocia por la derecha y admite un
exponente con signo), los signos `-` y `+`, `*` `/` `%`, `+` `-`, las comparaciones (no se encadenan), `no`, `y`, `o`.

`==` y `!=` son opuestos y estrictos. Una posición sin valor y una función sin retorno dan `NULO`.

### Ciclo `para`

La regla es `para id = expr (hasta | bajahasta) expr [paso expr]`. Las cuatro formas siguen a CLRS: `hasta` (*to*), `bajahasta`
(*downto*) y la cláusula opcional `paso` (*by*), siempre al final del encabezado. `paso` y `bajahasta` son palabras reservadas.

Un paso literal que no es un número mayor que cero es un error al analizar; uno calculado se comprueba en cada vuelta.

### Estructuras y campos

Son de `clrs.lib.mem`; sus reglas están en [su documento](memory-library.md#estructuras). La gramática las lee siempre, y el análisis
avisa con `CLRS_LIBRARY_NOT_INCLUDED` si el archivo no ve la biblioteca. `y` y `o` son operadores, salvo con un punto delante o con `:`
detrás: entonces son el nombre de un campo.

## Inclusión de archivos

La cabecera de un programa sólo admite inclusiones: `incluir "ruta"`. En otro lugar es un error. Las rutas parten de la carpeta del
archivo que las escribe, y `/` de la raíz de su unidad.

- **Identidad:** dos escrituras de una ruta que llegan al mismo archivo son el mismo archivo. Repetirlo en una cabecera es un error;
  llegar a él por dos caminos, no.
- **Orden:** cada archivo se ejecuta una vez, después de los que incluye. Su `Principal` termina antes de que empiece el siguiente.
- **Visibilidad:** un archivo ve lo que incluye, de forma transitiva, y nunca al que lo incluye.
- **Choques:** si dos archivos que no se ven declaran el mismo nombre global, el error está en el `incluir` que los reúne.
- **Errores:** los de un archivo incluido señalan la línea `incluir` por la que se llegó a él, y llevan su lugar de verdad.

### Inclusión de bibliotecas

`incluir "clrs.lib.std"` usa la misma instrucción. Un nombre sin carpetas ni extensión `.clrs` es el de una biblioteca.

- **Sin archivos:** una biblioteca no se lee del disco. Un programa que sólo incluye bibliotecas funciona sin guardar.
- **Visibilidad:** cada función pertenece a una biblioteca, y un archivo la ve si la incluye él o uno de los que incluye.
- **Nombres libres:** declarar una función con el nombre de una de biblioteca la oculta sólo en los archivos que ven esa versión. Los
  demás siguen usando la de la biblioteca.

## Variables

El programa y cada función son regiones. Los cuerpos de `si`, `sino si`, `sino`, `mientras` y `para`, y el propio `para` para su
variable, abren bloques.

- **Asignar un nombre que ya se ve** en la misma región lo cambia; uno nuevo se declara en el bloque donde está.
- **Leer** una variable antes de su primera asignación, o fuera de su bloque, es un error.
- **Una función** lee las variables de fuera, pero un nombre que ella asigna es suyo en toda la función.
- **Las funciones** se pueden llamar antes de declararse, y no se pueden declarar dos veces.

## Valores y arreglos

Una variable puede cambiar de clase con una asignación, pero nada se convierte en arreglo por usarlo como si lo fuera.

- **Un arreglo se crea** con `[]` o con sus valores antes de escribir en sus posiciones. Escribir en una posición lee la variable: no
  la declara, y dentro de una función cambia el arreglo de fuera.
- **Un índice** es un entero desde cero. Leer donde no hay valor da `NULO`.
- **`escribir`** muestra los valores como se escriben en CLRS.
- **Lo que fallaría siempre** se dice al analizar; lo que depende de un parámetro, de otro archivo o de un cálculo, al ejecutar, y con
  las mismas palabras.

## Argumentos

Una llamada da un argumento por parámetro, también a un método y a una función de biblioteca. Si no, el error es
`CLRS_ARGUMENT_COUNT` y señala los que sobran o, si faltan, la llamada. Sólo se puede omitir la `cantidad` de `Reservar` y de las que
reservan como ella. `Principal` se llama sola, así que no puede tener parámetros.

## Errores de sintaxis

Además de decir qué se esperaba, los de sintaxis reconocen las equivocaciones más comunes: una palabra reservada usada como nombre,
`=` en lugar de `==`, comparaciones encadenadas, dos instrucciones en una línea, cadenas sin cerrar, letras con acento en un nombre,
símbolos de otros lenguajes y caracteres invisibles. Se señala siempre algo escrito: si falta el final de una línea, lo último que hay
en ella.

## Errores de inclusión

El lugar principal siempre está en el archivo que se analiza. Si el problema está en uno incluido, señala la línea `incluir` por la
que se llegó a él y lleva aparte el mensaje y el lugar de verdad. La terminal los presenta con `↳ Archivo x, línea N, columna M`.

| Código | Situación |
|---|---|
| `CLRS_INCLUDE_INVALID_PATH` | La forma de la ruta no se admite, o no hay una biblioteca con ese nombre |
| `CLRS_INCLUDE_NOT_FOUND` | El archivo no existe |
| `CLRS_INCLUDE_UNREADABLE` | El archivo existe, pero no se pudo leer |
| `CLRS_INCLUDE_DUPLICATE` | El archivo o la biblioteca se repite en la misma cabecera |
| `CLRS_INCLUDE_CYCLE` | La inclusión cierra un ciclo; el mensaje muestra el recorrido |
| `CLRS_INCLUDE_COLLISION` | Dos archivos que no se ven declaran el mismo nombre global |
| `CLRS_INCLUDE_FAILED` | Un archivo incluido tiene errores propios |
| `CLRS_INCLUDE_UNSAVED` | El documento del editor no se ha guardado y no tiene carpeta |

`CLRS_LIBRARY_NOT_INCLUDED` está en cada uso de una función cuya biblioteca no ve el archivo. Dice cuál falta, y eso usa la corrección
rápida.
