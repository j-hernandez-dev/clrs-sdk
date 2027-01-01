# Instalar CLRS SDK

Se descarga de [clrs-lang.org](https://clrs-lang.org/descargar/), o de las
[publicaciones](https://github.com/j-hernandez-dev/clrs-sdk/releases) de este repositorio. Hay un paquete para cada sistema:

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

Todavía no lleva firma digital, así que Windows puede avisar al abrirlo. La [página de descarga](https://clrs-lang.org/descargar/#comprobar)
explica cómo comprobar antes su suma SHA-256.

Cómo están hechos los instaladores está en [publicar el SDK](../development/releases.md).
