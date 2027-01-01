# Las ventanas del SDK

Cómo ejecuta y muestra el SDK los programas con `clrs.lib.gui`. Qué hace cada función está en el
[biblioteca de ventanas](../libraries/gui.md), y cómo se ve cada cosa, en [apariencia](../libraries/gui-appearance.md).

## Quién hace qué

| Pieza | Qué hace |
| --- | --- |
| `catalog` | Qué componentes hay, con sus propiedades, sus eventos y lo que se les puede pedir |
| `clrsc` | Revisa los nombres y los valores escritos, y calcula qué funciones pueden tener que esperar |
| `clrs-vm` | Guarda los componentes, decide de qué se avisa y ejecuta las respuestas. No dibuja nada |
| `windowing` | Dibuja los componentes y cuenta lo que hace la persona. No sabe nada del programa |

CLRS VM y `windowing` comparten un `Shared`: los componentes, y una forma de avisarse. Quien ejecuta un programa le da una
`Screen`, que tiene tres órdenes: abrir, mirar si hay algo distinto y cerrar. Hay dos:

- **`SystemScreen`** abre ventanas de verdad.
- **`Offscreen`** las dibuja en una imagen, sin tarjeta gráfica ni escritorio. La usan las pruebas.

## El programa y la ventana van en hilos distintos

Un cálculo largo no congela la ventana, y `ElegirAlerta` o `ElegirArchivo` sólo detienen al programa. Las ventanas de
todos los programas de un proceso las maneja un mismo hilo, porque el sistema no admite otro.

## En qué orden se responde

- **Una respuesta empieza cuando termina la anterior**, o mientras ésa espera a una persona con un diálogo o con `leer`.
- **Lo que provoca el programa se atiende enseguida.** Después de cada llamada que puede provocar algo, clrsc pone la
  instrucción `atender`: si hay algo pendiente, lo que se ejecutaba queda a medias, con sus registros guardados, y sigue
  después. Un programa sin ventanas no lleva esa instrucción.
- **`cerrar`, `activar_enlace` y `tecla_presionada` se deciden en el momento**, porque la respuesta puede oponerse.
- **En una prueba**, la función sigue cuando ya se atendió todo lo que provocó.

Está en [`machine/windows.rs`](../../clrs-vm/src/machine/windows.rs).

## Cómo se dibuja

[egui](https://github.com/emilk/egui) dibuja, pero no reparte el espacio ni decide el aspecto:

| Archivo de `windowing/src` | Qué hace |
| --- | --- |
| `layout.rs` | El lugar de cada componente, según cuatro medidas: mínimo, natural, expandir y alinear |
| `theme.rs`, `icons.rs` | Los colores, las medidas, la letra y los iconos |
| `app_icon.rs` | La imagen que un programa usa como icono |
| `view.rs` y su carpeta | El dibujo y el uso de cada componente. Da una lista de cosas que hacer, y no cambia nada |
| `pane.rs` | Lo que hay dentro de una ventana: dibuja, hace lo que pidió la persona y despierta al programa |
| `keys.rs` | Los nombres de las teclas, y quién se entera de cada una |
| `system.rs` y su carpeta | Las ventanas del sistema, el teclado, el tema y los diálogos de archivos |
| `offscreen.rs` y su carpeta | Las ventanas sin pantalla |

- **Una tecla puede esperar.** Si el programa atiende `tecla_presionada`, la ventana guarda esa tecla y las que lleguen
  después hasta saber si se opone. En un campo de una línea, las teclas con las que se escribe son sólo del campo.
- **OpenGL o wgpu.** Se prueba primero OpenGL, que ocupa menos memoria. `CLRS_NO_OPENGL=1` obliga a usar wgpu.
- **La barra de título** la dibuja el sistema, menos en GNOME con Wayland, donde la dibuja CLRS. `CLRS_OWN_TITLE_BAR=1`
  obliga a dibujarla en cualquier sistema.
- **El icono** es el que elige el programa: [`app_icon.rs`](../../windowing/src/app_icon.rs) abre la imagen y la ajusta a cada tamaño. Si no
  elige ninguno, es el hexágono de los programas hechos con CLRS, el mismo que llevan al exportarlos, que está en `icon/`. En Wayland no se
  ve: ahí sale del programa instalado, y no hay ninguno.
- **La letra** es Inter, que va dentro del programa. Los caracteres que no tiene, como los japoneses, los árabes o los emojis,
  se toman del sistema la primera vez que hacen falta.
- **Los archivos** se eligen con el diálogo del sistema: el de Windows o el del escritorio de Linux, por su portal.
- **El tema** sale del sistema. En Linux se pide al portal; si no contesta, es el oscuro.
- **Un programa sin ventanas no las paga.** Windows carga las bibliotecas gráficas sólo al abrir la primera ventana. Lo
  prepara [`linking.rs`](../../windowing/linking.rs), que usa el `build.rs` de cada programa.

## Por qué egui

Se eligió con un ensayo aparte, que tenía lo más difícil de la biblioteca: un árbol, una tabla, menús, el calendario, una segunda ventana y
un lector de pantalla. En el mismo equipo:

| | Con OpenGL | Con wgpu |
| --- | ---: | ---: |
| Hasta ver la ventana | 240 a 360 ms | 430 a 580 ms |
| Memoria | 49 MB | 305 MB |
| Lo que añade al programa | 7.8 MB | 13.5 MB |

- **Una tabla de 100,000 filas** tarda lo mismo en dibujarse que una de cuatro: 0.17 ms.
- **No se instala nada.** En Linux el programa sólo enlaza con la biblioteca de C, y todas las licencias son permisivas.
- **Las ventanas las maneja CLRS**, y no eframe, la parte de egui que las abre: ésa supone una principal y otras que dependen de ella, y a
  esas otras no llega el lector de pantalla.

Lo que egui no da y pone el SDK: el reparto del espacio, el estado que se anuncia de cada fila, devolver el foco al cerrar un menú, las
flechas dentro del calendario y los nombres de las teclas y de los iconos.

## Probarlas

```powershell
cargo run --package clrs -- programa.clrs
```

```powershell
cargo run --package testkit -- play programa.clrs guion.txt carpeta
```

La primera orden abre el programa con sus ventanas. La segunda las usa siguiendo un guion, sin abrirlas, y deja las imágenes en una
carpeta:

```text
clic Button Guardar
escribir "Ana Núñez"
tecla Enter
imagen después
ver
```

`ver` escribe lo que recibiría un lector de pantalla. Las órdenes están en
[`windows.rs`](../../testkit/src/windows.rs).

| Prueba de `testkit/tests` | Qué comprueba |
| --- | --- |
| `components.rs` | 24,000 operaciones y 158 programas dan los resultados [guardados](../development/reference-programs.md) |
| `additions.rs` | `SelectorColor`, `BotonMenu`, `BarraEstado` y `Medidor` hacen lo que dice la [referencia](../libraries/gui-reference.md) |
| `windows.rs` | Una persona usa cada componente con el ratón y el teclado, y programas completos, como un formulario o un curso con pestañas. El inventario tiene los 48 |
| `gui_manual.rs` | La [referencia](../libraries/gui-reference.md) tiene cada componente, con sus propiedades, sus eventos y su valor inicial |
| `pictures.rs` | Los componentes se ven como en sus imágenes de referencia, en claro y en oscuro |
| `system.rs` | Las ventanas se abren de verdad. Sólo se ejecuta en GitHub, o al pedirlo con `--ignored` |

Si un cambio de aspecto es a propósito, las imágenes se rehacen con la variable `UPDATE_PICTURES=1`, y se miran antes de
guardarlas.
