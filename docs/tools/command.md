# El comando `clrs`

`clrs` une el compilador y la máquina virtual. Es lo que usan la terminal y los editores.

```text
clrs programa.clrs
```

## Órdenes

| Orden | Qué hace |
| --- | --- |
| `ejecutar` | Ejecuta un programa o, si es un archivo `.prueba.clrs`, sus pruebas. Es lo que se hace si no se indica ninguna |
| `probar` | Ejecuta las pruebas de un archivo `.prueba.clrs` |
| `compilar` | Crea un archivo `.clrsb`: se ejecuta igual y no necesita el código |
| `exportar` | Crea un ejecutable, que funciona en un equipo sin CLRS SDK |
| `bytecode` | Muestra las [instrucciones](../internals/bytecode.md) en las que se compila un programa |
| `lsp` | Atiende a un [editor](editors.md). La ejecuta él |
| `dap` | [Depura](debugger.md) los programas que pide un editor. También la ejecuta él |

- Todas reciben un archivo, menos `lsp` y `dap`. `compilar` y `exportar` lo dejan junto al programa, o donde diga `--salida`.
- Un `.clrsb` se puede ejecutar, exportar y mostrar como texto.
- `--ayuda` explica las órdenes, `--version` dice la versión y `--licencias` muestra las de todo lo que lleva dentro.
- `compilar` y `exportar` no admiten un archivo de pruebas, ni sustituyen un `.clrs`: un descuido con el nombre no se lleva
  un programa.

| Código de salida | Cuándo |
| ---: | --- |
| 0 | Todo fue bien |
| 1 | El programa tiene errores, se detuvo por uno, se interrumpió o alguna prueba no pasó |
| 2 | La orden no se entiende |
| De 0 a 255 | El programa llamó a [`TerminarPrograma`](../libraries/standard.md#terminarprograma) con ese código |

## Lo que se ve al ejecutar

Un encabezado, lo que escribe el programa, sus errores o el resumen de sus pruebas, y el estado al final.
[`terminal.txt`](../../clrs/tests/terminal.txt) tiene 22 casos con todo lo que debe verse, letra por letra.

- Los errores, y lo que escribe `EscribirError`, van a la salida de errores; lo demás, a la normal.
- Hay colores si es una terminal. La variable `NO_COLOR` los quita.
- Lo que escribe un programa se ve enseguida, aunque después calcule durante un rato.
- `Ctrl` + `C` lo detiene y se ve «Cancelado». En unas pruebas, se ve además el resumen de las que terminaron.
- Las pruebas de un programa con ventanas no las muestran: así no aparecen y desaparecen. Un diálogo que espera a una persona
  agota su tiempo.

## Exportar un ejecutable

```text
clrs exportar programa.clrs
```

El ejecutable es una copia de CLRS VM con el bytecode del programa detrás. No lleva el código, ni dice en qué carpeta estaba.
Hay dos bases, que van junto a `clrs`:

| Base | Para | Ocupa |
| --- | --- | ---: |
| `clrs-console` | Programas sin ventanas | 1.8 MB |
| `clrs-gui` | Los que usan `clrs.lib.gui` | 17 MB |

- **Funciona sin instalar nada.** En Windows sólo usa bibliotecas del propio Windows; las de C van dentro. En Linux, sólo la de
  C, desde la versión 2.35.
- **Es para el sistema donde se exporta.** El de Windows se crea en Windows, y el de Linux, en Linux.
- **Sólo escribe lo que escribe el programa**, sin encabezado ni estado. Termina con los mismos códigos que
  `clrs`: 1 si se detiene por un error, o el de `TerminarPrograma`.
- **En Windows, uno con ventanas no abre una consola**, salvo que use `leer`. Lo que muestra con `escribir` se ve si se inicia
  desde una terminal. Si falla sin tener una, el error sale en una ventana.
- **Los archivos que use el programa**, como las imágenes, hay que entregarlos con él. Sus rutas parten de la carpeta desde la
  que se abre.
- **Su icono** es el que elige el programa o, si no elige ninguno, el hexágono de CLRS: [ver abajo](#el-icono).
- **No lleva firma.** Windows puede avisar la primera vez de que no conoce a quien lo hizo.

### El icono

Un programa con ventanas elige el suyo con [`EstablecerLogo("logo.png")`](../libraries/gui.md#5-el-logo-del-programa). Al exportarlo,
la imagen va dentro del ejecutable, así que no hay que entregarla con él. En Windows es además el icono del archivo, con todos los tamaños
que usa el sistema.

`exportar` no ejecuta el programa: busca la ruta escrita en esa llamada, un texto o una variable a la que sólo se le da uno. Si hay
varias, el archivo lleva la primera que sirve. Dice cuál es o, si no puede usarla, por qué lleva el icono de CLRS.

### Licencias

CLRS VM y lo que usa son de licencias libres que piden acompañar el programa con sus avisos. Van dentro del ejecutable, así que
no hay que añadir nada: se ven con `programa --licencias`. El programa es de quien lo escribió, que puede distribuirlo como
quiera.

## Por dentro

| Archivo de `clrs/src` | Qué hace |
| --- | --- |
| `arguments.rs`, `help.rs` | La orden que se pide, y la ayuda |
| `orders/` | Cada orden |
| `files.rs`, `disk.rs` | El programa que se pide, y los archivos del disco con su nombre de verdad |
| `style.rs`, `faults.rs`, `results.rs` | Los símbolos y colores, los errores y los resultados de las pruebas |
| `stage.rs` | Ejecutar un programa en la terminal, con su encabezado y cómo terminó. Lo comparten `ejecutar` y `dap` |
| `terminal.rs` | La consola de un programa. La comparten `clrs` y los ejecutables |
| `editor/`, `debugger/` | Los servidores para editores: [`lsp`](editors.md#cómo-está-hecho) y [`dap`](debugger.md#cómo-está-hecho) |
| `package.rs`, `exported.rs` | Poner un programa dentro de un ejecutable, y lo que hace éste al abrirlo |
| `portable.rs` | Lo que Windows mira de un ejecutable: si abre una consola y qué icono tiene |
| `system.rs` | Lo que se pide a cada sistema: los colores, la interrupción y la consola |
| `bin/` | Las dos bases |

- **El programa va al final del ejecutable**, detrás de las imágenes de sus iconos y con sus longitudes y una marca. El sistema no lo
  mira, y al abrirlo es lo primero que se busca.
- **Que Windows abra o no una consola** es un número de su cabecera. `clrs-gui` no la abre, y `exportar` lo cambia si el
  programa lee datos.
- **Los iconos** están en [`icon/`](../../clrs/icon/). `clrs.ico`, con el logotipo de CLRS, es el de `clrs` y el del instalador.
  `program.ico`, sólo con su hexágono, es el de los programas exportados: son de quien los escribió, y no se confunden con el SDK.
  [`build.rs`](../../clrs/build.rs) los pone en los ejecutables de Windows sin necesitar el compilador de recursos de Microsoft.
- **El icono propio de un programa** se pone sin pedírselo a Windows: sus recursos pasan a una sección nueva, al final del ejecutable. Va
  también el manifiesto, porque Windows no abre un programa si no está con los demás.

### Los avisos

Están en [`notices/`](../../clrs/notices/): los de cualquier ejecutable y los que añaden las ventanas. Los reúne un guion,
que recorre lo que se enlaza en los dos sistemas:

```powershell
node scripts/update-notices.mjs
```

Hay que repetirlo al cambiar una dependencia o la versión de Rust. Si se olvida, GitHub avisa.
