<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/wordmark-dark.png">
  <img src="docs/images/wordmark-light.png" alt="CLRS" width="400">
</picture>

# CLRS SDK

El compilador y la máquina virtual de **CLRS**, un lenguaje para aprender algoritmos inspirado en el pseudocódigo de *Introducción a los
algoritmos*, de Cormen, Leiserson, Rivest y Stein. Lee, ejecuta, prueba, depura y exporta programas, en Windows y en Linux, sin instalar
nada más.

```clrs
incluir "clrs.lib.std"

Principal()
    datos = [5, 2, 9]
    Ordenar(datos)
    escribir datos
```

## Instalarlo

Es para Windows 10 u 11 y para Linux con glibc 2.35 o posterior, como Ubuntu 22.04 o Debian 12, de 64 bits. Se instala sólo para tu
usuario, sin permisos de administrador, y se puede quitar entero: [cómo](docs/distribution.md).

La primera versión, 4.0.0-beta.1, todavía no está publicada. Estará en las
[publicaciones](https://github.com/j-hernandez-dev/clrs-sdk/releases). Mientras tanto se puede
[compilar](docs/development.md#compilar-y-probar).

## Usarlo

En la terminal:

| Orden | Qué hace |
| --- | --- |
| `clrs programa.clrs` | Ejecuta un programa |
| `clrs probar programa.prueba.clrs` | Ejecuta las pruebas de un archivo |
| `clrs exportar programa.clrs` | Crea un ejecutable que funciona en un equipo sin nada instalado |
| `clrs --ayuda` | Explica todas las órdenes |

En un editor:

- **Visual Studio Code**, con la extensión [CLRS Kit Español](https://github.com/j-hernandez-dev/clrs-kit-esp), que añade diagramas de
  flujo, análisis de complejidad y requisitos.
- **Cualquier otro** que hable [LSP](docs/editors.md) o [DAP](docs/debugger.md): los errores, las sugerencias, la navegación y el
  depurador los da el propio `clrs`.

## Las bibliotecas

| Biblioteca | Para qué |
| --- | --- |
| `clrs.lib.std` | Matemáticas, cadenas, arreglos y archivos |
| `clrs.lib.gui` | Ventanas, con 48 componentes |
| `clrs.lib.tst` | Escribir pruebas |
| `clrs.lib.mem` | Punteros, estructuras y memoria |

El lenguaje y sus bibliotecas se explican en el
[README de la extensión](https://github.com/j-hernandez-dev/clrs-kit-esp#readme).

## Desarrollarlo

Está hecho en Rust. [Desarrollo del SDK](docs/development.md) explica sus piezas, cómo se compila y cómo se prueba, y
[la documentación](docs/README.md) reúne lo demás. Los cambios de cada versión están en el [historial](CHANGELOG.md).

## Licencia

[MIT](LICENSE). Los programas que exportes son tuyos. Lo que el SDK lleva de otros autores está en [NOTICES.md](NOTICES.md).
