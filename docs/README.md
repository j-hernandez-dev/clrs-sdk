# Documentación del CLRS SDK

Lo que hace el SDK, cómo se usa y cómo está hecho. Para empezar a usarlo basta con [instalarlo](tools/installation.md) y leer
[el lenguaje](language.md).

## El lenguaje y sus bibliotecas

| Documento | Qué dice |
| --- | --- |
| [El lenguaje](language.md) | Las reglas de CLRS: instrucciones, valores, variables, funciones, inclusiones y errores |
| [Biblioteca estándar](libraries/standard.md) | `clrs.lib.std`: arreglos, matemáticas, archivos, cadenas, tipos y errores, con el costo de cada función |
| [Biblioteca de ventanas](libraries/gui.md) | `clrs.lib.gui`: cómo se hace un programa con ventanas, temas y errores |
| ↳ [Componentes](libraries/gui-reference.md) | Las propiedades, los eventos y las acciones de los 48 |
| ↳ [Apariencia](libraries/gui-appearance.md) | Temas, medidas, estados e iconos, con una [maqueta](maquetas/apariencia-gui.html) de todos |
| [Biblioteca de pruebas](libraries/testing.md) | `clrs.lib.tst`: afirmaciones, casos y etiquetas |
| [Biblioteca de memoria](libraries/memory.md) | `clrs.lib.mem`: punteros, estructuras, propiedad y préstamos |

## Lo que se usa

| Documento | Qué dice |
| --- | --- |
| [Instalar CLRS SDK](tools/installation.md) | Los paquetes, dónde queda y cómo se quita |
| [El comando `clrs`](tools/command.md) | Ejecutar, probar, compilar y exportar desde la terminal |
| [CLRS en un editor](tools/editors.md) | `clrs lsp`: errores, sugerencias, navegación y cambios de nombre en cualquier editor |
| [Depurar desde un editor](tools/debugger.md) | `clrs dap`: puntos de interrupción, pasos, variables y memoria |

## Por dentro

| Documento | Qué dice |
| --- | --- |
| [Cómo está hecho](internals/architecture.md) | Las piezas, cómo analiza un programa `clrsc` y cómo lo ejecuta CLRS VM |
| [Bytecode y CLRS VM](internals/bytecode.md) | Instrucciones, valores, límites y rapidez |
| [Las ventanas](internals/windowing.md) | Cómo se abren, se dibujan y se prueban |

## Desarrollarlo

| Documento | Qué dice |
| --- | --- |
| [Guía de desarrollo](development/guide.md) | Compilar, probar, dónde va cada cambio y convenciones |
| [Programas de referencia](development/reference-programs.md) | Cómo se comprueba que un cambio no altera lo que hacen los programas |
| [Publicar el SDK](development/releases.md) | Los instaladores, los números de versión y las publicaciones |

Los diagramas de flujo, el análisis de complejidad y los requisitos son de la extensión, [CLRS Kit Español](https://github.com/j-hernandez-dev/clrs-kit-esp/blob/main/docs/README.md).
El [plan de la 4.0.0](https://github.com/j-hernandez-dev/clrs-kit-esp/blob/main/docs/plan-4.0.md), que es de los dos, también está allí.
