# Publicar el CLRS SDK

Cómo están hechos sus instaladores, cómo se crean y se prueban, y cómo se publica una versión. Lo que ve quien lo instala está en
[instalar CLRS SDK](../tools/installation.md).

## Los instaladores

El de Windows es un programa propio, la pieza `installer`. Usa los diálogos del sistema y la compresión que trae Windows: no necesita
ninguna herramienta ni biblioteca de fuera. El de Linux son dos guiones.

| Archivo de `installer` | Qué hace |
| --- | --- |
| `src/installation.rs` | Instalar y quitar, con preguntas o sin ellas |
| `src/folder.rs` | Pone y quita los archivos. `installed.txt` es la lista de los que son suyos |
| `src/search_path.rs`, `src/registry.rs` | El `PATH` y la lista de aplicaciones |
| `src/dialog.rs`, `src/compression.rs`, `src/archive.rs` | Los diálogos, y los archivos que lleva dentro |
| `src/bin/` | `install`, `uninstall`, que se instala como `desinstalar.exe`, y `pack`, que prepara lo que lleva el primero |
| `linux/` | `install.sh` y `uninstall.sh`, que se entregan como `instalar.sh` y `desinstalar.sh` |
| `tests/` | Los ensayos completos, que cambian el equipo: `windows.ps1` y `clean-system.sh` |

Un programa abierto no se puede borrar en Windows, pero sí mover. Por eso se puede actualizar con `clrs` en uso y el desinstalador se
quita a sí mismo: lo que estaba abierto pasa a la carpeta de temporales, que limpia el sistema.

El instalador se abre desde la carpeta de descargas, así que sólo carga bibliotecas de la carpeta de Windows.

## Crearlos

```powershell
node scripts/package-sdk.mjs
```

Deja en `dist` el paquete del sistema en el que se ejecuta y su suma. Sirve para probarlo. Los que se publican los crea GitHub.

## Comprobarlos

En cada cambio del SDK, [`sdk.yml`](../../.github/workflows/sdk.yml) crea los dos paquetes, los instala, usa `clrs`, vuelve a instalar
con `clrs` abierto y lo quita. En Linux lo hace en Ubuntu 22.04, Debian 12 y Fedora recién instalados, y comprueba que en Ubuntu 20.04,
que es anterior, se explique por qué no funciona. Los paquetes quedan guardados en esa ejecución.

## Los números de versión

El primero es el del lenguaje, y lo comparten el SDK y la extensión. Lo demás avanza por separado: la extensión 4.3.1 puede funcionar con
el SDK 4.1.0. La extensión acepta cualquier 4.x desde un
[mínimo](https://github.com/j-hernandez-dev/clrs-kit-esp/blob/main/docs/architecture/sdk.md#qué-versiones-sirven), así que un cambio que rompa lo que ella
usa sólo puede ir en la 5.0.0.

## Publicar una versión

1. Pon la versión en [`Cargo.toml`](../../Cargo.toml) y haz el commit.
2. Crea y sube la etiqueta `v<versión>`, como `v4.0.0-beta.1`.
3. GitHub crea los paquetes, los prueba en los dos sistemas y prepara un **borrador** de la publicación con los
   paquetes, `SHA256SUMS` y el texto de [`notes.md`](../../release/notes.md).
   Si la versión lleva guion, como las beta, la marca como previa.
4. Revisa el borrador y publícalo.
5. En [clrs-website](https://github.com/j-hernandez-dev/clrs-website), pon la versión, la fecha, los tamaños y las sumas en
   `src/data/releases.json`, y sube el sitio. Hasta entonces, la página de descarga dice que no hay ninguna publicada.
