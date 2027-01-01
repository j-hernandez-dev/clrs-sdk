# Desarrollo del CLRS SDK

El SDK es un proyecto de Rust. No necesita Node.js ni nada de
[CLRS Kit](https://github.com/j-hernandez-dev/clrs-kit-esp), la extensión de VS Code, que lo usa como cualquier otro editor. Su alcance y sus bloques están en el [plan](https://github.com/j-hernandez-dev/clrs-kit-esp/blob/main/docs/plan-4.0.md).

## Piezas

| Carpeta | Qué es | Puede usar |
| --- | --- | --- |
| `bytecode` | Formato del bytecode | Nada |
| `clrsc` | Compilador | `bytecode`, `catalog` |
| `clrs-vm` | Máquina virtual | `bytecode`, `catalog` |
| `windowing` | Dibuja los componentes de `clrs.lib.gui` y [abre las ventanas](windowing.md) | `clrs-vm` |
| `language-service` | [Ayudas del editor](editors.md#cómo-está-hecho), sin protocolos | `clrsc`, `catalog` |
| `clrs` | [Comando](command.md) para la terminal, servidores de [ayuda](editors.md) y de [depuración](debugger.md) para los editores, y bases de los ejecutables que exporta | Todas menos `testkit` |
| `installer` | [Instala y quita el SDK](distribution.md) en Windows y en Linux | Nada |
| `testkit` | Comprueba el SDK con miles de [programas de referencia](reference-programs.md) | Todas |
| `catalog` | Funciones y tipos de las bibliotecas, sus ayudas, y cómo se nombran y se escriben los valores | Nada |

[`boundaries.rs`](../clrs/tests/boundaries.rs) comprueba esta tabla. También falla si una pieza usa un
archivo de fuera del repositorio o una dependencia externa que no esté aprobada en él. Antes de aprobar una se
revisa que su licencia, y las de lo que trae, sean compatibles con MIT.

## Compilar y probar

Con [Rust](https://www.rust-lang.org/tools/install) instalado, `rustup` toma de `rust-toolchain.toml` la
versión exacta. En Windows hacen falta además las herramientas de C++ de Visual Studio.

```powershell
cargo test --workspace
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo run --package clrs -- programa.clrs
```

Para usarlo como se publica, `cargo build --release --package clrs` deja en `target/release` los tres programas que van
juntos: `clrs`, `clrs-console` y `clrs-gui`.

En Windows, las bibliotecas de C van dentro de cada programa. Lo pide [`.cargo/config.toml`](../.cargo/config.toml): sin
eso, en un equipo recién instalado no se abriría ninguno.

GitHub hace lo mismo en Windows y en Ubuntu 22.04, con
[`sdk.yml`](../.github/workflows/sdk.yml). Además crea los [instaladores](distribution.md), los prueba, exporta un programa y lo
ejecuta en un Windows y en un Linux recién instalados, que no tienen nada más. Se usa el Ubuntu más antiguo que ofrece porque un programa
compilado en un Linux reciente puede no abrir en uno anterior.

## Cómo analiza un programa clrsc

`analyze`, en [`lib.rs`](../clrsc/src/lib.rs), recibe un archivo y da el programa y sus errores: lo lee, lo
une con los que incluye y busca lo que fallaría siempre. También da un `Index`, que dice a qué se refiere cada nombre: es lo que
usan los editores para navegar. Analiza 1000 líneas en unos 3.5 ms.

### Lectura

Va por pasos y se detiene en el primero que falla.

| Archivo | Qué hace |
| --- | --- |
| `lexer.rs` | Separa los símbolos. Es el único paso que reúne varios errores |
| `structure.rs` | Convierte la sangría en principios y finales de bloque, y marca dónde termina cada instrucción |
| `parser.rs`, `parser/expressions.rs` | La gramática, escrita al principio de cada archivo, y la construcción del árbol |
| `ast.rs` | El árbol |
| `lexer_messages.rs`, `syntax_messages.rs` | Los mensajes de error |

- **Gramática.** Está escrita a mano, sin generadores. Un error dice qué símbolo falló, qué cabía en su lugar y en
  qué regla; `syntax_messages` busca con eso los errores más comunes y, si no es ninguno, resume lo que se
  esperaba. Algunas decisiones miran hasta tres símbolos antes de empezar: así el error señala el lugar
  que se espera.
- **Árbol.** Es más simple que el que reciben los editores, donde un `para` son tres operaciones.
  [`tree.rs`](../clrs/src/tree.rs), en `clrs`, lo escribe con esa forma, que es la que usan los diagramas.
- **Niveles.** Un programa admite 5000, uno dentro de otro; también cuentan las operaciones seguidas, como
  `a + b + c`. Al pasar el límite da un error claro. Quien usa clrsc envuelve su trabajo en `with_deep_stack`,
  porque la pila normal de un programa no alcanza para tantos.

### Unión y significado

| Archivo | Qué hace |
| --- | --- |
| `paths.rs` | Las rutas: su forma normalizada y la de un archivo que se incluye desde otro |
| `program.rs` | Reúne los archivos, decide en qué orden se ejecutan y qué nombres ve cada uno |
| `semantics/binder.rs` | Da un símbolo a cada nombre, con sus ámbitos. En `binder/fields.rs`, de qué tipo es cada campo y que ninguna estructura se lleve dentro a sí misma |
| `semantics/usages.rs` | Reúne en un recorrido todo lo que revisan las reglas |
| `semantics/values.rs` | Qué clases de valor puede tener cada expresión |
| `semantics/rules/` | Una clase de error por archivo: tipos, llamadas, índices, punteros, campos y ventanas |

- **Archivos.** clrsc no toca el disco: pide los archivos a quien lo usa por medio de `Sources`. Así el editor da el
  texto que está sin guardar.
- **Lugares.** Cada lugar del programa dice en qué archivo está. A qué se refiere un nombre se apunta por su
  lugar, sin cambiar el árbol.
- **Valores.** `values.rs` reúne todo lo que se asigna a cada nombre, sin seguir el orden en que ocurre. Si a una
  variable nunca llega un arreglo, `x[0]` es un error; si no se puede saber, se comprueba al ejecutar.
- **Errores.** Cada uno lleva un código que no cambia, la explicación, su lugar y, si se puede corregir desde el
  editor, los datos para hacerlo. El mensaje está junto a la regla que lo da.
- **Catálogo.** Qué funciones hay, qué reciben y qué devuelven está en las tablas de `catalog`. clrsc y la máquina
  virtual usan las mismas, y también los mismos textos cuando algo falla con un valor.

### Generación

`compile` hace lo mismo que `analyze` y, si no hay errores, da el [bytecode](bytecode.md).

| Archivo | Qué hace |
| --- | --- |
| `codegen/captures.rs` | Qué variables comparte una función con las que declara dentro |
| `codegen/owners.rs` | Qué puede ser dueño de un bloque de memoria: variables, campos, posiciones y lo que devuelve cada función |
| `codegen/builder.rs` | Los registros, las constantes y las etiquetas de la función en curso |
| `codegen/expressions.rs`, `codegen/statements.rs` | Las instrucciones de cada expresión y de cada instrucción de CLRS |
| `codegen/places.rs`, `codegen/calls.rs` | Los sitios de los arreglos y de la memoria, y las llamadas |
| `codegen/endings.rs` | Lo que termina solo, con cada instrucción o con cada bloque de código |
| `codegen/following.rs` | Lo que hace falta para seguir el programa paso a paso |
| `codegen/walks.rs` | `Mapear`, `Filtrar` y las demás que llaman a una función con cada elemento de un arreglo |
| `codegen/guards.rs` | `Intentar` y `AfirmarError`, que llaman a una función que puede fallar |
| `codegen/testing.rs` | Lo que necesita un archivo para ejecutar sus pruebas y medir la cobertura |

- **Propiedad.** `owners.rs` reúne todo lo que llega a cada sitio, sin seguir el orden en que ocurre. Lo que nunca puede ser
  dueño no necesita ninguna instrucción más: un programa sin propiedad se compila igual que si no existiera.
- **Para qué se calcula un valor.** Un bloque con propiedad no se copia sin más. Por eso cada expresión que puede dar uno se
  genera sabiendo si se guarda en una variable, en un campo, en un parámetro… Es el tipo `Purpose`.

- **Para qué se compila.** `CompileOptions` dice si es para ejecutar sus pruebas, para medir la cobertura o para seguirlo. Un
  programa normal no lleva nada de eso, y por eso no va más lento. Con pruebas no se llama a `Principal`: al terminar da las
  funciones `Probar…` y `Casos…`.

[`watch.rs`](../clrsc/src/watch.rs) lee lo que se escribe en un punto de interrupción: su condición, en cuáles de las veces
cuenta y su mensaje. Rechaza lo que podría cambiar el programa, como llamar a una de sus funciones.

Cómo se ejecutan y se muestran los programas con ventanas está en [las ventanas del SDK](windowing.md).

## Cómo ejecuta CLRS VM las bibliotecas

El bytecode nombra las funciones de biblioteca que usa el programa, y CLRS VM las busca al empezar. Cuántos datos recibe cada
una está en `catalog`; lo que hace, en [`library.rs`](../clrs-vm/src/library.rs) y su carpeta. Una función es una
entrada de esa tabla: su nombre, de qué clase debe ser su primer dato y el código. Las más sencillas llevan además un
camino corto, que da el resultado sin preparar nada cuando los datos son los normales.

- **Matemáticas.** Cada sistema puede dar otra última cifra en `Seno` o `LogaritmoN`. [`math.rs`](../clrs-vm/src/math.rs)
  tiene sus propios cálculos, así que el resultado es igual en todos los equipos, hasta la última cifra.
- **Orden alfabético.** `Ordenar` usa siempre el del español, aunque el equipo esté en otro idioma. Los datos están en
  `collation.bin`, que se crea con `node scripts/update-unicode.mjs`. Sólo hay que repetirlo para cambiar a
  otra versión de Unicode.
- **Archivos.** Una ruta sin carpeta parte de la que indica `Environment`; si no indica ninguna, de aquella en la que se
  abrió el programa.
- **Números al azar.** Son distintos cada vez. `Environment` admite una semilla, que los repite.

Parte de esto viene de otros autores. Sus licencias están en [`NOTICES.md`](../NOTICES.md), y las de todo lo que lleva
dentro cada programa, en sus [avisos](command.md#los-avisos).

### La memoria

Cómo se comporta está en [la biblioteca de memoria](memory-library.md). En la máquina virtual,
[`memory/`](../clrs-vm/src/memory/) es un asignador de memoria de verdad, que comprueba cada acceso:

| Archivo | Qué hace |
| --- | --- |
| `space.rs` | Reparte las direcciones: qué partes están libres |
| `bytes.rs` | Lo que hay en cada dirección, y si ya tiene valor |
| `blocks.rs` | Qué bloques hay, quién los tiene y cómo terminaron |
| `pointers.rs` | Qué es un puntero, en una variable y guardado en la memoria |
| `types.rs` | Los tipos de la biblioteca y las estructuras del programa |
| `access.rs`, `quick.rs` | Leer y escribir. `quick.rs` tiene los caminos cortos, para lo corriente |
| `lifetime.rs`, `zones.rs` | Reservar, cambiar de tamaño y liberar; copiar, rellenar, comparar y buscar |
| `ownership.rs`, `variables.rs`, `loans.rs` | La propiedad, lo que termina con cada variable y los préstamos |
| `errors.rs`, `names.rs`, `report.rs` | Los mensajes y el aviso de lo que quedó sin liberar |
| `recovery.rs` | Lo que queda a medias cuando `Intentar` atrapa un error |
| `inspection.rs`, `view.rs` | Cómo se describe un puntero, y toda la memoria de un programa detenido |

- **Un puntero dice de qué bloque es, no en qué dirección está.** Por eso se reconoce el que caducó aunque otro bloque ocupe ya
  el mismo sitio. La ficha de un bloque que terminó se conserva mientras algo lleve a él.
- **Una estructura que va dentro de otra no tiene ficha propia**: es una parte del bloque de la primera. Un puntero a ella recuerda en qué
  dirección empieza y de qué tipo es.
- **Casi todos los punteros van en la propia variable** y crearlos no cuesta nada. Los que recuerdan algo más, como un
  préstamo, están en el almacén.
- **Un camino corto comprueba lo mismo que la operación entera.** Si algo no es lo corriente no hace nada, y la operación
  entera decide y lo explica.

### Los errores

- **Un error sabe qué es.** `ErrorKind` distingue un error del programa, una afirmación que no se cumple, una prueba omitida,
  `TerminarPrograma` y algo que se agotó. `Intentar` y `AfirmarError` sólo atrapan los primeros.
- **Atrapar un error termina lo que quedó a medias**, igual que si cada función hubiera acabado. Las funciones de un programa
  que usa `Intentar` o `AfirmarError` llevan apuntado en qué instrucciones tiene dueños cada bloque de código; no cuesta nada
  mientras no haya un error. Está en [`guards.rs`](../clrs-vm/src/machine/guards.rs).
- **Mientras una llamada puede fallar se apunta qué bloque se queda sin dueño**, aunque sea un momento. Si falla, sólo se miran ésos, y no toda
  la memoria. Está en [`recovery.rs`](../clrs-vm/src/memory/recovery.rs).
- **El último error es de cada actividad.** El programa principal y la respuesta a cada evento tienen el suyo, que se guarda con sus
  llamadas cuando quedan a medias.

### Las pruebas

Cómo se escriben está en [la biblioteca de pruebas](testing-library.md). En la máquina virtual están en
[`testing/`](../clrs-vm/src/testing/):

| Archivo | Qué hace |
| --- | --- |
| `functions.rs` | Las afirmaciones y las demás funciones de `clrs.lib.tst` |
| `values.rs` | Busca la primera diferencia entre dos valores, los muestra y explica en qué se distinguen |
| `session.rs`, `watch.rs` | Ejecuta las pruebas de un archivo, y el tiempo de cada paso |

- **Cada caso empieza de cero.** `run_tests` ejecuta otra vez el código de fuera de las funciones, pide los datos y llama a la
  prueba. Todo ocurre en el mismo proceso, también después de una que no terminaba.
- **El tiempo lo mira otro hilo.** Al agotarse cambia un aviso, que el programa consulta en cada función y en cada vuelta de un
  ciclo. Cancelar las pruebas es cambiar otro.

Los acentos que se ignoran al explicar una diferencia, y al leer las etiquetas de una prueba, están en el catálogo, en
`accents.bin`, que crea también `update-unicode.mjs`.

### Seguir un programa

El diagrama necesita los pasos de un programa, y el depurador, detenerlo. En los dos casos se compila con `steps` y se da a
CLRS VM un `Following`, que recibe lo que va pasando. Está en [`following/`](../clrs-vm/src/following/) y en dos archivos
de la máquina, [`machine/following.rs`](../clrs-vm/src/machine/following.rs) y
[`machine/evaluation.rs`](../clrs-vm/src/machine/evaluation.rs), que calcula las condiciones.

- **Pasos.** Cada instrucción, y cada función que empieza o termina. Se anotan los primeros 100,000, y 10,000 de cada prueba;
  después el programa sigue sin ellos.
- **Paradas.** Quien depura usa un `DebugControl` desde otro hilo: pausar, seguir, avanzar, terminar o cambiar los puntos de
  interrupción. El programa lo mira en cada paso, y detenido espera sin gastar nada.
- **Lo que se ve.** `ShownState` tiene las variables que ya tienen valor, las llamadas en marcha y la memoria. De un arreglo, hasta
  100 elementos y cuatro niveles. El contenido de cada bloque va aparte y los punteros dicen cuál es el suyo: así una lista
  enlazada se abre nodo a nodo.
- **Pruebas.** `TestSettings` admite lo mismo: guardar los pasos de cada una, o depurarlas. Entonces no hay límite de tiempo.
- **Ventanas.** La parte principal y la respuesta a cada evento son *actividades* distintas, cada una con sus llamadas, aunque
  queden a medias. Avanzar en una no se detiene en otra, salvo al entrar en una función. La que contesta a algo que pidió el
  programa, como cerrar una ventana, es la excepción: sus llamadas continúan las de quien lo pidió. Mientras el programa espera
  a la persona también se puede pausar.

Cómo le llega todo eso a un editor está en [depurar desde un editor](debugger.md).

## Un cambio que también necesita la extensión

CLRS Kit prueba con una versión concreta del SDK, que está en su
[`integral-corpus.yml`](https://github.com/j-hernandez-dev/clrs-kit-esp/blob/main/.github/workflows/integral-corpus.yml). Así un cambio
de aquí no la rompe sin avisar:

1. Se hace y se sube aquí, con sus pruebas.
2. En la extensión se cambia esa versión por el commit nuevo, junto con lo que lo use.
3. Si la extensión deja de funcionar con un SDK anterior, sube además la
   [versión mínima](https://github.com/j-hernandez-dev/clrs-kit-esp/blob/main/docs/extension/sdk.md#qué-versiones-sirven).

Con las dos carpetas una junto a otra, las pruebas de la extensión usan el SDK que haya compilado aquí.

## Convenciones

- **En inglés, lo que es desarrollo:** carpetas, archivos, piezas, funciones, variables, también las de entorno, y las órdenes de las
  herramientas internas, como `testkit measure`.
- **En español, lo que lee o escribe quien usa CLRS:** los mensajes, las órdenes de `clrs`, los archivos que abre al instalarlo, como
  `instalar.sh` o `LEEME.txt`, y los programas CLRS de ejemplo. También los comentarios y los documentos.
- `unsafe` está prohibido. Una pieza que lo necesite lo permite en el lugar exacto y explica por qué es seguro.
- Todo lo público lleva su documentación.
