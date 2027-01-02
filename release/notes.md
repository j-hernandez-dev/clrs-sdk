**CLRS SDK** es el compilador y la máquina virtual de CLRS: ejecuta, prueba, compila y exporta programas desde la terminal, sin instalar nada más.

Es una versión beta: está completa y probada, y falta usarla más antes de la 4.0.0. En Visual Studio Code la usa [CLRS Kit](https://github.com/j-hernandez-dev/clrs-kit-esp/releases), que añade diagramas de flujo, análisis de complejidad, depurador, pruebas y requisitos.

El lenguaje se explica en [clrs-lang.org](https://clrs-lang.org/aprendizaje/). Si encuentras un error, [cuéntalo aquí](https://github.com/j-hernandez-dev/clrs-sdk/issues).

| Sistema | Archivo | Tamaño |
| --- | --- | ---: |
| Windows 10 u 11, de 64 bits | `{{windows.name}}` | {{windows.size}} |
| Linux de 64 bits, con glibc 2.35 o posterior (Ubuntu 22.04, Debian 12…) | `{{linux.name}}` | {{linux.size}} |

**En Windows**, abre el archivo. El instalador no lleva todavía firma digital: si aparece «Windows protegió su PC», comprueba antes la suma del archivo, y después pulsa **Más información** y **Ejecutar de todas formas**.

**En Linux:**

```sh
tar xf {{linux.name}}
sh {{linux.folder}}/instalar.sh
```

Se instala sólo para tu usuario, sin permisos de administrador. Después, en una terminal nueva, `clrs --ayuda` explica lo que sabe hacer.

**Para quitarlo:** en Windows, desde las aplicaciones instaladas; en Linux, con `sh ~/.local/share/clrs-sdk/desinstalar.sh`.

Sumas SHA-256, que están también en `SHA256SUMS`:

```text
{{windows.sum}}  {{windows.name}}
{{linux.sum}}  {{linux.name}}
```
