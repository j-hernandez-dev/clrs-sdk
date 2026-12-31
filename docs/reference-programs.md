# Programas de referencia

Un cambio en el SDK no debe alterar lo que hacen los programas. Para comprobarlo hay miles guardados, con el resultado exacto de cada uno.

Esos resultados se grabaron con el primer compilador de CLRS, el de la versión 3.0.0 de la extensión, que ya no está en uso. Aquí se dice
qué se compara y cómo se usan. Donde el SDK se aparta de ellos a propósito, manda lo que dicen [el lenguaje](language.md) y los documentos de
cada biblioteca.

## Qué se compara

| Resultado | Clave | Qué es |
| --- | --- | --- |
| Árbol | `tree` | El árbol del programa, o `null` si tiene un error de sintaxis |
| Errores | `errors` | Los que se encuentran antes de ejecutarlo, en orden, con su código, su texto y su posición |
| Ejecución | `run` | Lo que escribe, el error con el que se detiene y su código de salida |
| Pasos | `steps` | Por dónde pasa: cada instrucción, y cada función que empieza o termina |
| Paradas | `stops` | Dónde se detiene al depurarlo, por qué, y todo lo que se ve entonces |
| Pruebas | `tests` | Cómo termina cada una de sus pruebas, qué escribe y por dónde pasa |

Son JSON, y se comparan como texto: un número escrito de otra forma o dos claves en otro orden son
una diferencia. `run` falta en los programas que no se ejecutan, porque tienen errores o abren ventanas. `stops` sólo está en los que
llevan una sesión de depuración, y `tests`, en los archivos `.prueba.clrs`.

- De los errores se guarda lo que recibe quien usa el lenguaje: código, texto, lugar, datos para corregirlo y los de un archivo incluido.
- El programa se ejecuta con `CLRS_TEST_MODE=1` y la semilla 1, así que `Aleatorio` da siempre los mismos
  números. No lleva el encabezado ni el tiempo que muestra la terminal.
- Las pruebas se ejecutan todas y midiendo la cobertura. `points` son los puntos que se miden, por archivo y en el orden de su
  texto: qué son, su nombre si son una función, y su archivo, sus líneas y sus columnas. La `coverage` de una prueba son
  ternas: la posición de un punto, las veces que se pasó por él y, si es una condición, las que no se cumplió. Cada paso
  tiene 2.5 segundos en lugar de 5, para no esperar a los que no terminan.
- Una sesión de depuración, `debug`, dice si se detiene al empezar, qué puntos de interrupción tiene y qué orden recibe cada vez
  que se detiene: `stepIn`, `stepOver`, `stepOut`, `continue` o `terminate`. Cuando se acaban, sigue hasta el final. De cada
  parada se comparan todas las variables, todas las llamadas y toda la memoria.
- Las ventanas se comparan [aparte](#los-programas-con-ventanas).

## Los casos guardados

Están en [`testkit/cases/`](../testkit/cases/), con un archivo por grupo y un programa por línea:

| Grupo | Programas | Contenido |
| --- | ---: | --- |
| `syntax` | 1,400 | Programas con un error de sintaxis |
| `language` | 1,813 | Sin bibliotecas |
| `std`, `mem`, `tst`, `gui` | 971, 1,194, 361 y 442 | Los que usan cada biblioteca |
| `include` | 399 | De varios archivos |

```json
{"id":"std/5f0c…","files":{"/p/programa.clrs":"…"},"input":"7\n3\n","tree":"85944171f73967e8","errors":[],"run":{"status":0,"output":"10\n","error":""}}
```

El primer archivo de `files` es el que se ejecuta. `fragment` marca unas líneas sueltas, como las que se
eligen para ver su diagrama. Del árbol, de los pasos y de las paradas sólo se guarda la huella, FNV-1a de 64 bits, porque ocupan
mucho más que su programa.

Se eligieron entre más de 23,000 programas distintos, con cientos escritos al azar. Hay al menos un ejemplo de cada
mensaje de error que apareció: más de 470 distintos.

Dos cambiaron con el SDK, en lo que se dice de un campo: ahora puede ser [otra
estructura](memory-library.md#una-estructura-dentro-de-otra). Lo que eso añade se comprueba aparte, también con programas al azar, en
[`nested.rs`](../testkit/tests/nested.rs).

Otros 160 usaban funciones que ya no están en la [biblioteca estándar](standard-library.md) o que cambiaron de nombre, como `AnexarTexto` y
`ElegirArchivo`. Se reescribieron con las que hay, y sus resultados los dio el SDK de antes de ese cambio, que coincidía en todos los casos.

Quedaron fuera los que no terminan, los de más de 6,000 caracteres, los que tienen cientos de niveles, uno dentro de otro, y los que se
llaman a sí mismos sin fin. Los [límites](bytecode.md#límites) tienen sus propias pruebas.

## Comparar con el SDK

```powershell
cargo run --package testkit
```

Compara todos los casos y dice cuántos son iguales y cuáles no. `cargo test` hace lo mismo, y falla si algo es distinto.

## Los programas con ventanas

Sus resultados se guardan aparte, en [`testkit/gui`](../testkit/gui/), sin que nadie use las ventanas:

| Archivo | Qué guarda |
| --- | --- |
| `operations.jsonl` | 16 sesiones con operaciones al azar sobre 44 componentes. De cada una, lo que da y de qué avisa |
| `programs.jsonl` | 158 programas, con lo que escriben y cómo terminan: uno por cada componente, evento y combinación básica, y 120 con eventos al azar |

`SelectorColor`, `BotonMenu`, `BarraEstado` y `Medidor` tienen sus propias pruebas, en
[`additions.rs`](../testkit/tests/additions.rs). Lo que hace una persona con cada componente, en
[`windows.rs`](../testkit/tests/windows.rs).

## El editor

[`testkit/editor/`](../testkit/editor/) guarda 330 programas y más de 10,000 preguntas para [`clrs lsp`](editors.md), con la huella de cada
respuesta. Las de la ayuda de las funciones son [las de este SDK](editors.md#la-ayuda-de-una-función), y también las del tipo de un campo. [`differences.rs`](../language-service/tests/differences.rs) comprueba aparte lo que ahí no se puede guardar.

## El depurador

Lo que se ve en cada parada de [`clrs dap`](debugger.md) está en los casos, en `stops`. La conversación con el editor, y los programas con
ventanas, tienen sus propios ensayos: [cómo se comprueban](debugger.md#comprobarlo).
