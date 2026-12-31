# Descargar, instalar y publicar CLRS SDK

El SDK se descarga aparte de la extensión. Hay un paquete para cada sistema:

| Sistema | Archivo | Qué es |
| --- | --- | --- |
| Windows 10 u 11, de 64 bits | `clrs-sdk-<versión>-windows-x64.exe` | Un instalador, con todo dentro. 8 MB |
| Linux de 64 bits, con glibc 2.35 o posterior | `clrs-sdk-<versión>-linux-x64.tar.gz` | Los programas, `instalar.sh` y `desinstalar.sh` |

Los dos instalan sólo para quien los ejecuta y no piden permisos de administrador. Dejan `clrs`, `clrs-console` y `clrs-gui`,
las licencias de todo lo que incluyen y con qué quitarlo.

## Dónde queda

| | Windows | Linux |
| --- | --- | --- |
| La carpeta | `%LOCALAPPDATA%\Programs\CLRS SDK` | `~/.local/share/clrs-sdk` |
| La orden | `bin\clrs.exe`, y `bin` se añade al `PATH` de la persona | `bin/clrs`, con un enlace en `~/.local/bin` |
| Cómo se quita | Aplicaciones instaladas, o `desinstalar.exe` | `sh ~/.local/share/clrs-sdk/desinstalar.sh` |
| En otra carpeta | `--carpeta <ruta>` | La variable `CLRS_SDK` |

En Windows, dónde está y qué versión es se pueden leer en
`HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\CLRS SDK`: `InstallLocation` y `DisplayVersion`.

- **Antes de cambiar algo, lo dice.** El instalador de Windows enseña la carpeta, el `PATH` y la lista de aplicaciones, y el `PATH`
  se puede desmarcar. El de Linux no toca ningún archivo de configuración: si `~/.local/bin` no está en el `PATH`, explica qué
  línea añadir.
- **Actualizar es instalar encima**, aunque un editor esté usando `clrs`. Si algo falla antes de terminar de copiar, la versión
  anterior sigue como estaba.
- **Sólo se toca lo que se instaló.** Lo que alguien haya puesto en la carpeta se queda, y no se instala en una que tenga otras cosas.
  Al quitarlo, el `PATH` queda como estaba.
- **Sin preguntar.** En Windows, `--silencioso` sirve para instalar en muchos equipos, y `--sin-path` no cambia el `PATH`. El código
  de salida es 0 si todo fue bien, 1 si falló, 2 si no se entiende la orden y 3 si la persona lo cancela.

Todavía no lleva firma digital, así que Windows puede avisar al abrirlo. La página de descarga explica cómo comprobar antes su
suma SHA-256.

## Cómo está hecho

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

## Crearlo

```powershell
node scripts/package-sdk.mjs
```

Deja en `dist` el paquete del sistema en el que se ejecuta y su suma. Sirve para probarlo. Los que se publican los crea GitHub.

## Comprobarlo

En cada cambio del SDK, [`sdk.yml`](../.github/workflows/sdk.yml) crea los dos paquetes, los instala, usa `clrs`, vuelve a instalar
con `clrs` abierto y lo quita. En Linux lo hace en Ubuntu 22.04, Debian 12 y Fedora recién instalados, y comprueba que en Ubuntu 20.04,
que es anterior, se explique por qué no funciona. Los paquetes quedan guardados en esa ejecución.

## Los números de versión

El primero es el del lenguaje, y lo comparten el SDK y la extensión. Lo demás avanza por separado: la extensión 4.3.1 puede funcionar con
el SDK 4.1.0. La extensión acepta cualquier 4.x desde un
[mínimo](https://github.com/j-hernandez-dev/clrs-kit-esp/blob/main/docs/extension/sdk.md#qué-versiones-sirven), así que un cambio que rompa lo que ella
usa sólo puede ir en la 5.0.0.

## Publicar una versión

1. Pon la versión en [`Cargo.toml`](../Cargo.toml) y haz el commit.
2. Crea y sube la etiqueta `v<versión>`, como `v4.0.0-beta.1`.
3. GitHub crea los paquetes, los prueba en los dos sistemas y prepara un **borrador** de la publicación con los
   paquetes, `SHA256SUMS` y el texto de [`notes.md`](../release/notes.md).
   Si la versión lleva guion, como las beta, la marca como previa.
4. Revisa el borrador y publícalo.
5. Actualiza la página de descarga con los datos de esa versión.

La página no está en el repositorio. A partir de su plantilla y de los dos paquetes con sus `.sha256`, este guion la rellena con la versión,
los tamaños y las sumas:

```powershell
node scripts/prepare-release.mjs <carpeta con los paquetes> --page <plantilla.html>
```
