<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/wordmark-dark.png">
    <img src="docs/images/wordmark-light.png" alt="CLRS" width="400">
  </picture>
</p>

---

# CLRS SDK

El compilador y la máquina virtual de **CLRS**, un lenguaje en español para aprender algoritmos, inspirado en el pseudocódigo de
*Introducción a los algoritmos*, de Cormen, Leiserson, Rivest y Stein. Ejecuta, prueba, depura y exporta programas, en Windows y en Linux,
sin instalar nada más.

```clrs
incluir "clrs.lib.std"

Principal()
    datos = [5, 2, 9]
    Ordenar(datos)
    escribir datos
```

## Instalarlo

| Sistema | Qué hace falta |
| --- | --- |
| Windows | Windows 10 u 11, de 64 bits |
| Linux | glibc 2.35 o posterior, como Ubuntu 22.04 o Debian 12, de 64 bits |

Se instala sólo para tu usuario, sin permisos de administrador, y se puede quitar entero: [cómo](docs/tools/installation.md).

La primera versión es la 4.0.0-beta.1. Se descarga de [clrs-lang.org](https://clrs-lang.org/descargar/) o de las
[publicaciones](https://github.com/j-hernandez-dev/clrs-sdk/releases) de este repositorio. También se puede
[compilar](docs/development/guide.md#compilar-y-probar).

## Las órdenes

| Orden | Qué hace |
| --- | --- |
| `clrs programa.clrs` | Ejecuta un programa |
| `clrs probar programa.prueba.clrs` | Ejecuta las pruebas de un archivo |
| `clrs compilar programa.clrs` | Crea un archivo `.clrsb`, que se ejecuta igual y no necesita el código |
| `clrs exportar programa.clrs` | Crea un ejecutable, que funciona en un equipo sin nada instalado |
| `clrs bytecode programa.clrs` | Muestra las instrucciones en las que se compila |
| `clrs lsp` | Ayuda a escribir en cualquier editor con [LSP](docs/tools/editors.md): errores, sugerencias y navegación |
| `clrs dap` | Depura desde cualquier editor con [DAP](docs/tools/debugger.md) |
| `clrs --ayuda` | Explica todas las órdenes |

Sus opciones y sus códigos de salida están en [el comando `clrs`](docs/tools/command.md).

## Las bibliotecas

| Biblioteca | Para qué |
| --- | --- |
| [`clrs.lib.std`](docs/libraries/standard.md) | Arreglos, matemáticas, archivos, cadenas, tipos y errores: 106 funciones |
| [`clrs.lib.gui`](docs/libraries/gui.md) | Ventanas, con 48 componentes |
| [`clrs.lib.tst`](docs/libraries/testing.md) | Escribir pruebas |
| [`clrs.lib.mem`](docs/libraries/memory.md) | Punteros, estructuras y memoria |

## La estructura

Está hecho en Rust, en piezas separadas:

| Carpeta | Qué es |
| --- | --- |
| `clrsc` | El compilador: lee un programa, busca sus errores y lo convierte en bytecode |
| `bytecode` | El formato de ese bytecode |
| `clrs-vm` | CLRS VM, la máquina virtual que lo ejecuta |
| `windowing` | Las ventanas de `clrs.lib.gui` |
| `catalog` | Las funciones de las bibliotecas, con su ayuda |
| `language-service` | Las ayudas para los editores |
| `clrs` | La orden `clrs` y los ejecutables que exporta |
| `installer` | Los instaladores |
| `testkit` | Miles de programas que comprueban todo lo anterior |

## Documentación

La [documentación](docs/README.md) tiene las reglas del lenguaje, cada biblioteca, las órdenes, cómo está hecho el SDK y cómo se desarrolla.
Los cambios de cada versión están en el [historial](CHANGELOG.md).

Para trabajar con CLRS en Visual Studio Code está la extensión [CLRS Kit](https://github.com/j-hernandez-dev/clrs-kit-esp), que usa este SDK.

## Licencia

[MIT](LICENSE). Los programas que exportes son tuyos. Lo que el SDK lleva de otros autores está en [NOTICES.md](NOTICES.md).
