# Desarrollar el CLRS SDK

El SDK es un proyecto de Rust. Qué piezas tiene y qué hace cada una está en [cómo está hecho](../internals/architecture.md).

## Compilar y probar

Con [Rust](https://www.rust-lang.org/tools/install) instalado, `rustup` toma de `rust-toolchain.toml` la versión exacta. En Windows hacen
falta además las herramientas de C++ de Visual Studio. Los guiones de `scripts` usan Node.js 24; el SDK, no.

```powershell
cargo test --workspace
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
node --test "scripts/tests/*.test.mjs"
cargo run --package clrs -- programa.clrs
```

Para usarlo como se publica, `cargo build --release --package clrs` deja en `target/release` los tres programas que van juntos: `clrs`,
`clrs-console` y `clrs-gui`.

En Windows, las bibliotecas de C van dentro de cada programa. Lo pide [`.cargo/config.toml`](../../.cargo/config.toml): sin eso, en un equipo
recién instalado no se abriría ninguno.

GitHub hace lo mismo en Windows y en Ubuntu 22.04, con [`sdk.yml`](../../.github/workflows/sdk.yml). Además abre ventanas de verdad, crea los
[instaladores](releases.md), los prueba, exporta un programa y lo ejecuta en un Windows y en un Linux recién instalados, que no tienen nada
más. Se usa el Ubuntu más antiguo que ofrece porque un programa compilado en un Linux reciente puede no abrir en uno anterior.

## Qué hay en el repositorio

Además de las [piezas](../internals/architecture.md#piezas), que son carpetas de Rust:

| Carpeta | Qué contiene |
| --- | --- |
| `docs` | La [documentación](../README.md) |
| `scripts` | Guiones de Node.js: crear los paquetes, preparar una publicación y rehacer los avisos de licencia y las tablas de Unicode |
| `release` | El texto que acompaña a una publicación |
| `testkit/cases`, `testkit/gui`, `testkit/editor` | Los [programas de referencia](reference-programs.md), con su resultado |
| `.github` | Lo que se comprueba en cada cambio |

## Dónde va cada cambio

| Cambio | Archivos |
| --- | --- |
| Una función de biblioteca | Su nombre y lo que recibe, en `catalog/src/`; su ayuda, en `catalog/src/help/`; lo que hace, en `clrs-vm/src/library/`; su explicación, en [`docs/libraries`](../libraries/) |
| Un componente, o una propiedad o un evento suyo | `catalog/src/gui/components.rs`, `clrs-vm/src/gui/content/`, su dibujo en `windowing/src/view/` y su explicación en la [referencia](../libraries/gui-reference.md) |
| La sintaxis | `clrsc/src/tokens.rs`, `parser/` y `ast.rs`; `language-service/src/reading` para un texto a medio escribir, y [el lenguaje](../language.md) |
| Un error que se puede saber antes de ejecutar | `clrsc/src/semantics/rules/`, con su código en `clrsc/src/errors.rs` |
| Una instrucción del bytecode | `bytecode/`, `clrsc/src/codegen/`, `clrs-vm/src/machine/` y [el bytecode](../internals/bytecode.md) |
| Una orden de `clrs` | `clrs/src/orders/`, `arguments.rs`, `help.rs` y [el comando](../tools/command.md) |
| Una dependencia | Aprobarla en [`boundaries.rs`](../../clrs/tests/boundaries.rs) y rehacer los avisos con `node scripts/update-notices.mjs` |

Los documentos de las bibliotecas no se pueden quedar atrás: las pruebas comparan la [estándar](../../testkit/tests/standard_manual.rs) y la de
[ventanas](../../testkit/tests/gui_manual.rs) con el catálogo, y ejecutan sus ejemplos.

Un cambio del SDK no debe alterar lo que hacen los programas. Lo comprueban los [programas de referencia](reference-programs.md).

## Un cambio que también necesita la extensión

[CLRS Kit Español](https://github.com/j-hernandez-dev/clrs-kit-esp) prueba con una versión concreta del SDK, que está en su
[`integral-corpus.yml`](https://github.com/j-hernandez-dev/clrs-kit-esp/blob/main/.github/workflows/integral-corpus.yml). Así un cambio
de aquí no la rompe sin avisar:

1. Se hace y se sube aquí, con sus pruebas.
2. En la extensión se cambia esa versión por el commit nuevo, junto con lo que lo use.
3. Si la extensión deja de funcionar con un SDK anterior, sube además la
   [versión mínima](https://github.com/j-hernandez-dev/clrs-kit-esp/blob/main/docs/architecture/sdk.md#qué-versiones-sirven).

Con las dos carpetas una junto a otra, las pruebas de la extensión usan el SDK que haya compilado aquí.

## Convenciones

- **En inglés, lo que es desarrollo:** carpetas, archivos, piezas, funciones, variables, también las de entorno, y las órdenes de las
  herramientas internas, como `testkit measure`.
- **En español, lo que lee o escribe quien usa CLRS:** los mensajes, las órdenes de `clrs`, los archivos que abre al instalarlo, como
  `instalar.sh` o `LEEME.txt`, y los programas CLRS de ejemplo. También los comentarios y los documentos.
- `unsafe` está prohibido. Una pieza que lo necesite lo permite en el lugar exacto y explica por qué es seguro.
- Todo lo público lleva su documentación.
- Un cambio que se nota al usar el SDK se apunta en el [historial](../../CHANGELOG.md).
