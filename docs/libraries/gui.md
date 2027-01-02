# La biblioteca de ventanas `clrs.lib.gui`

Ventanas con botones, campos, tablas y lo demás, en Windows y en Linux. Lo que admite cada uno de sus 48 componentes está en su
[referencia](gui-reference.md); cómo se ven, en la [apariencia](gui-appearance.md) y en su [maqueta](../maquetas/apariencia-gui.html), y cómo
las abre y las dibuja el SDK, en [las ventanas](../internals/windowing.md).

```clrs
incluir "clrs.lib.gui"

Saludar(id)
    Establecer("saludo", "texto", "Hola, " + Obtener("nombre", "texto"))

Principal()
    VentanaAplicacion("ventana", "Ejemplo")
    Caja("contenido", "vertical", 10)
    CampoEntrada("nombre")
    Establecer("nombre", "marcador", "Escribe tu nombre")
    Boton("aceptar", "Aceptar")
    Etiqueta("saludo", "")

    Anexar("contenido", "nombre")
    Anexar("contenido", "aceptar")
    Anexar("contenido", "saludo")
    Contener("ventana", "contenido")

    Conectar("aceptar", "clic", Saludar)
    Mostrar("ventana")
```

Los demás ejemplos omiten la primera línea.

## 1. Cómo se usa

Cada componente se crea con la función que lleva su nombre, que no devuelve nada. Su primer dato es un **identificador**, y con él se le
nombra después. Lo elige el programa: es una cadena no vacía que no usa otro componente, como `"aceptar"` o `"botón principal"`.

| Para | Función |
| --- | --- |
| Cambiar una propiedad | `Establecer(componente, propiedad, dato)` |
| Consultarla | `Obtener(componente, propiedad)` |
| Atender un evento | `Conectar(componente, evento, funcion)` |
| Enseñarlo, esconderlo o darle el teclado | `Mostrar(componente)`, `Ocultar(componente)`, `Enfocar(componente)` |
| Meter algo en un contenedor de un solo hueco | `Contener(contenedor, componente)` |
| Meter algo en uno de varios, al final o al principio | `Anexar(contenedor, componente)`, `Preponer(contenedor, componente)` |
| Sacarlo | `Quitar(contenedor, componente)` |
| Manejar una ventana | `Cerrar(ventana)`, `Maximizar(ventana)`, `Minimizar(ventana)`, `PantallaCompleta(ventana)`, `Restaurar(ventana)` |

Las demás acciones son de un componente concreto y están [con él](gui-reference.md).

- **Un estado es una propiedad**, un aviso es un evento y una orden puntual es una acción.
- **Lo que no se puede hacer es un error y no cambia nada.** Un número fuera de su intervalo se rechaza: no se recorta sin avisar.
- **El programa sigue mientras quede una ventana**, aunque esté oculta o no se haya mostrado nunca, y termina al cerrarse la última. Un
  `Dialogo` oculto no cuenta.

## 2. Eventos

`Conectar` recibe el nombre de una función del programa, sin comillas. Esa función recibe primero el identificador del componente y
después lo que dé el evento:

```clrs
Cambio(id, texto)
    escribir id, texto

CampoEntrada("nombre")
Conectar("nombre", "cambio", Cambio)
```

- **Puede declarar menos parámetros** si no le interesan todos, pero no más. Si se conectan varias funciones al mismo evento, se llama a
  todas, en orden.
- **Un evento que avisa de un estado**, como `cambio` o `seleccion_cambiada`, ocurre cuando cambia, lo cambie la persona o el programa. Da
  el valor con el que queda, una vez por operación, y no avisa si queda igual.
- **Las respuestas van de una en una**, en el orden en que ocurrieron los eventos. La siguiente empieza cuando termina la anterior, o
  mientras esa espera a una persona con un diálogo o con `leer`.
- **`cerrar`, `activar_enlace` y `tecla_presionada` se deciden en el momento**: si la función devuelve `VERDAD`, el programa se encarga y
  no ocurre lo de siempre. Por eso no puede esperar: un diálogo o un `leer` en ella es un error.

## 3. Qué va dentro de qué

| Contenedor | Qué admite | Cómo se mete |
| --- | --- | --- |
| `Ventana`, `VentanaAplicacion`, `Dialogo`, `ContenedorDesplazable`, `Grupo`, `Expandible`, `Insignia` | Un componente | `Contener` |
| `Caja`, `CuadroLista` | Varios | `Anexar`, `Preponer` |
| `Cuadricula` | Varios, cada uno en su celda | `Colocar` |
| `Pestanas`, `Acordeon` | Varios, cada uno con su título | `AgregarSeccion` |
| `BarraMenu` | Varios `Menu` | `Anexar`, `Preponer` |
| `BarraHerramientas` | Botones, enlaces y separadores | `Anexar`, `Preponer` |
| `BarraEstado` | Lo que sólo informa | `Anexar`, `Preponer` |

Todos se vacían con `Quitar`. Un componente está en un solo sitio: para cambiarlo hay que sacarlo antes. Una ventana no va dentro de nada, y
tampoco `DialogoAlerta`, `DialogoArchivo`, `AyudaEmergente` ni `MenuContextual`.

Algunos dependen de otro sin estar dentro de él:

| Quién | De quién | Hasta cuándo |
| --- | --- | --- |
| `MenuContextual` y `AyudaEmergente` | De su destino | Hasta que se cierra. No se retiran: se deshabilitan con `habilitado` |
| `Dialogo` | De su ventana padre | Hasta que se cierra el padre |

Lo que hay en un contenedor termina también al cerrarse él.

## 4. Temas

Un tema vale para todas las ventanas del programa. Los componentes no tienen propiedades de color, letra ni borde.

| Función | Qué hace |
| --- | --- |
| `EstablecerTema(nombre)` | Elige `"sistema"`, `"claro"` u `"oscuro"`. Se puede llamar en cualquier momento |
| `ObtenerTema()` | Da el que se eligió. Al empezar, `"sistema"`, que sigue al del equipo |

## 5. El logo del programa

| Función | Qué hace |
| --- | --- |
| `EstablecerLogo(archivo)` | Elige la imagen. Con `NULO` vuelve al logo de CLRS. Se puede llamar en cualquier momento, también con las ventanas abiertas |
| `ObtenerLogo()` | Da el archivo que se eligió, o `NULO` si el programa tiene el logo de CLRS |

La misma imagen es el icono de todo el programa:

- **De sus ventanas:** arriba a la izquierda, en la barra de tareas y al cambiar de una ventana a otra. En Linux con Wayland no se ve: ahí
  el icono es el del programa instalado.
- **Del ejecutable** que crea `clrs exportar`, en Windows. [Cómo sabe cuál es](../tools/command.md#el-icono).

Puede ser PNG, JPEG, GIF, BMP, ICO o SVG, de cualquier tamaño: se ajusta sola a los que pide cada sitio. Si no es cuadrada, se ve entera
en el centro, con lo demás transparente. Lo que mejor queda es un cuadrado de 256 píxeles o más, o un SVG.

Si el archivo no existe o no es una de esas imágenes no es un error: queda el logo de CLRS, `ObtenerLogo` da `NULO` y sale un aviso en la
terminal. La ruta parte de la carpeta del programa, como la de `Imagen`.

## 6. Errores

El editor señala los que se pueden saber antes de ejecutar. Los demás detienen el programa en su línea.

| Código | Qué pasó |
| --- | --- |
| `CLRS_GUI_INVALID_ID` | El identificador está vacío o no es una cadena |
| `CLRS_GUI_DUPLICATE_ID` | Ya hay un componente con ese identificador |
| `CLRS_GUI_COMPONENT_NOT_FOUND` | No hay ninguno con ese identificador, o ya se cerró |
| `CLRS_GUI_WRONG_COMPONENT_TYPE` | Lo hay, pero es de otro tipo |
| `CLRS_GUI_PROPERTY_NOT_FOUND` | No tiene esa propiedad |
| `CLRS_GUI_PROPERTY_READ_ONLY` | Esa propiedad sólo se consulta |
| `CLRS_GUI_PROPERTY_WRITE_ONLY` | Esa propiedad sólo se cambia |
| `CLRS_GUI_INVALID_PROPERTY_VALUE` | La propiedad no admite ese valor |
| `CLRS_GUI_INVALID_ARGUMENT` | La función no admite ese dato |
| `CLRS_GUI_EVENT_NOT_FOUND` | No avisa de eso |
| `CLRS_GUI_INVALID_CALLBACK` | Lo que recibe `Conectar` no es una función del programa |
| `CLRS_GUI_CALLBACK_PARAMETERS` | La función declara más parámetros de los que da el evento |
| `CLRS_GUI_CALLBACK_REQUIRES_SYNC` | La función puede tener que esperar, y el evento necesita la respuesta en el momento |
| `CLRS_GUI_ACTION_NOT_SUPPORTED` | No se le puede pedir eso |
| `CLRS_GUI_PARENT_CONFLICT` | El componente ya está en otro sitio, o el contenedor está lleno |
| `CLRS_GUI_CHILD_NOT_FOUND` | Se quiere sacar algo que no está dentro |
| `CLRS_GUI_TARGET_CONFLICT` | El destino ya tiene una ayuda o un menú contextual |
| `CLRS_GUI_INVALID_THEME` | El tema no es `"sistema"`, `"claro"` ni `"oscuro"` |
| `CLRS_GUI_FILE_NOT_LOCAL` | Lo elegido no está en una carpeta del equipo |
| `CLRS_GUI_NATIVE_OPERATION_FAILED` | El sistema no pudo hacerlo |
| `CLRS_GUI_RUNTIME_NOT_READY` | No hay un escritorio en el que abrir la ventana |
