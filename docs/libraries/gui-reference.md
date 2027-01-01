# Componentes de `clrs.lib.gui`

Qué admite cada uno de los 48 componentes: sus propiedades, de qué avisa y qué se le puede pedir. Cómo se usan está en
[la biblioteca de ventanas](gui.md).

Un nombre de propiedad o de evento que no está aquí es un error. La columna «Al crearlo» dice lo que vale antes de que el programa lo
cambie; «su argumento» es el que recibe la función que lo crea.

| Para | Componentes |
| --- | --- |
| [Ventanas y diálogos](#ventanas-y-diálogos) | [`Ventana`](#ventana), [`VentanaAplicacion`](#ventanaaplicacion), [`Dialogo`](#dialogo), [`DialogoAlerta`](#dialogoalerta), [`DialogoArchivo`](#dialogoarchivo) |
| [Botones](#botones) | [`Boton`](#boton), [`BotonAlternable`](#botonalternable), [`BotonMenu`](#botonmenu), [`Enlace`](#enlace) |
| [Escribir](#escribir) | [`CampoEntrada`](#campoentrada), [`CampoContrasena`](#campocontrasena), [`AreaTexto`](#areatexto), [`CampoNumerico`](#camponumerico) |
| [Elegir](#elegir) | [`Casilla`](#casilla), [`BotonRadio`](#botonradio), [`Interruptor`](#interruptor), [`ListaDesplegable`](#listadesplegable), [`CuadroCombinado`](#cuadrocombinado), [`CuadroLista`](#cuadrolista), [`Deslizador`](#deslizador), [`SelectorFecha`](#selectorfecha), [`SelectorHora`](#selectorhora), [`SelectorColor`](#selectorcolor) |
| [Menús y navegación](#menús-y-navegación) | [`BarraMenu`](#barramenu), [`Menu`](#menu), [`MenuContextual`](#menucontextual), [`Pestanas`](#pestanas), [`MigasPan`](#migaspan), [`BarraHerramientas`](#barraherramientas), [`BarraDesplazamiento`](#barradesplazamiento) |
| [Organizar](#organizar) | [`Caja`](#caja), [`Cuadricula`](#cuadricula), [`ContenedorDesplazable`](#contenedordesplazable), [`Grupo`](#grupo), [`Expandible`](#expandible), [`Acordeon`](#acordeon), [`Separador`](#separador) |
| [Mostrar datos](#mostrar-datos) | [`Tabla`](#tabla), [`ListaJerarquica`](#listajerarquica) |
| [Informar](#informar) | [`Etiqueta`](#etiqueta), [`Encabezado`](#encabezado), [`Imagen`](#imagen), [`AyudaEmergente`](#ayudaemergente), [`Insignia`](#insignia), [`BarraProgreso`](#barraprogreso), [`Medidor`](#medidor), [`IndicadorCarga`](#indicadorcarga), [`BarraEstado`](#barraestado) |
| [Todos los que se ven](#lo-que-tienen-todos) | Propiedades, acciones y eventos comunes |

## Lo que tienen todos

Lo tienen los componentes que se ven, también las ventanas. No, los que no ocupan un lugar: `DialogoAlerta`, `DialogoArchivo`,
`AyudaEmergente`, `Menu` y `MenuContextual`.

| Propiedad | Qué es | Valores | Al crearlo |
| --- | --- | --- | --- |
| `visible` | Si se ve | Lógico | `VERDAD`; en una ventana, `FALSO` |
| `habilitado` | Si responde. Afecta también a lo que contiene | Lógico | `VERDAD` |
| `opacidad` | De transparente a opaco | De 0 a 1 | `1` |
| `ancho_minimo` | El ancho del que no baja. Con `-1`, el natural | Entero desde -1 | `-1` |
| `alto_minimo` | El alto del que no baja, igual | Entero desde -1 | `-1` |
| `expandir_horizontal` | Si ocupa el ancho que sobra | Lógico | `FALSO` |
| `expandir_vertical` | Si ocupa el alto que sobra | Lógico | `FALSO` |
| `alineacion_horizontal` | Dónde va si le sobra ancho | `"inicio"`, `"centro"`, `"fin"`, `"rellenar"` | `"rellenar"` |
| `alineacion_vertical` | Dónde va si le sobra alto | `"inicio"`, `"centro"`, `"fin"`, `"rellenar"` | `"rellenar"` |
| `margen_superior` | Espacio libre arriba | Entero de 0 a 32767 | `0` |
| `margen_inferior` | Espacio libre abajo | Entero de 0 a 32767 | `0` |
| `margen_inicio` | Espacio libre a la izquierda | Entero de 0 a 32767 | `0` |
| `margen_fin` | Espacio libre a la derecha | Entero de 0 a 32767 | `0` |
| `enfocable` | Si puede recibir el teclado | Lógico | El de cada uno |
| `cursor` | La forma del puntero encima de él. Con `NULO`, la suya o la de quien lo contiene | `"normal"`, `"puntero"`, `"texto"`, `"espera"`, `"cruz"`, `"mover"`, `"prohibido"` o `NULO` | `NULO` |

Las medidas están en píxeles, que crecen con la escala de la pantalla. Con una alineación distinta de `"rellenar"`, el componente se queda
con su tamaño y se coloca a ese lado.

| Acción | Qué hace |
| --- | --- |
| `Mostrar(componente)` | Lo enseña |
| `Ocultar(componente)` | Lo esconde. Los demás ocupan su lugar |
| `Enfocar(componente)` | Le da el teclado. Da `VERDAD` si puede recibirlo |

| Evento | Recibe la función | Cuándo |
| --- | --- | --- |
| `puntero_entro` | `id, x, y` | El puntero entra en el componente |
| `puntero_salio` | `id` | Sale de él |
| `puntero_movido` | `id, x, y` | Se mueve dentro |
| `presionado` | `id, veces, x, y, boton` | Se aprieta un botón del ratón |
| `liberado` | `id, veces, x, y, boton` | Se suelta |
| `tecla_presionada` | `id, tecla, codigo, modificadores` | Se pulsa una tecla. Si la función devuelve `VERDAD`, la tecla no llega a nadie más |
| `tecla_liberada` | `id, tecla, codigo, modificadores` | Se suelta |

- **`x` y `y`** se miden desde la esquina de arriba a la izquierda del componente, y `veces` cuenta los clics seguidos.
- **`boton`** es `1` el principal, `2` la rueda, `3` el secundario, y `8` y `9` los de los lados.
- **`tecla`** es su nombre: el de una letra o un número es él mismo, y los de las demás son como `"Return"`, `"Escape"`, `"space"`,
  `"Left"`, `"Page_Up"` o `"F5"`. **`codigo`** es el número que le da el sistema, distinto en Windows y en Linux.
- **`modificadores`** es un arreglo con lo que se mantenía pulsado: `"shift"`, `"control"`, `"alt"`, `"super"`, `"lock"` y `"button1"` a
  `"button5"`.

## Ventanas y diálogos

### `Ventana`

`Ventana(id, titulo)` · Una ventana. Empieza oculta: se ve con `Mostrar`, y mostrar una que ya se veía la pone delante de las demás.

| Propiedad | Qué es | Valores | Al crearlo |
| --- | --- | --- | --- |
| `titulo` | Lo que dice su barra | Cadena | Su argumento |
| `ancho` | El ancho que se pide. Con `-1`, el que necesite su contenido | Entero desde -1 | `-1` |
| `alto` | El alto que se pide, igual | Entero desde -1 | `-1` |
| `redimensionable` | Si la persona puede cambiar su tamaño | Lógico | `VERDAD` |
| `modal` | Si bloquea las demás ventanas mientras se ve | Lógico | `FALSO` |
| `decorada` | Si tiene barra de título | Lógico | `VERDAD` |
| `cerrable` | Si la barra tiene el botón de cerrar | Lógico | `VERDAD` |
| `ocultar_al_cerrar` | Si cerrarla sólo la oculta | Lógico | `FALSO` |
| `maximizada` | Si ocupa toda la pantalla menos la barra del sistema | Lógico. Sólo se lee | `FALSO` |
| `pantalla_completa` | Si ocupa toda la pantalla | Lógico. Sólo se lee | `FALSO` |
| `activa` | Si es la que recibe el teclado | Lógico. Sólo se lee | `FALSO` |

| Evento | Recibe la función | Cuándo |
| --- | --- | --- |
| `cerrar` | `id` | Se va a cerrar. Si la función devuelve `VERDAD`, no se cierra |

**Acciones:** `Contener` y `Quitar`, con un solo componente dentro. Además, `Cerrar`, `Maximizar`, `Minimizar`, `PantallaCompleta` y
`Restaurar`.

- `ancho` y `alto` son los que se piden al abrirla: no siguen a la persona cuando cambia su tamaño.
- `Cerrar` hace lo mismo aunque no se haya mostrado: avisa con `cerrar` y, si nadie lo impide, la cierra.

### `VentanaAplicacion`

`VentanaAplicacion(id, titulo)` · La ventana principal de un programa. Admite lo mismo que `Ventana`.

### `Dialogo`

`Dialogo(id, titulo, padre)` · Una ventana que depende de otra. `padre` es una `Ventana`, una `VentanaAplicacion`, otro `Dialogo` o `NULO`,
y no cambia después de crearlo.

| Propiedad | Qué es | Valores | Al crearlo |
| --- | --- | --- | --- |
| `titulo` | Lo que dice su barra | Cadena | Su argumento |
| `ancho` | El ancho que se pide. Con `-1`, el que necesite su contenido | Entero desde -1 | `-1` |
| `alto` | El alto que se pide, igual | Entero desde -1 | `-1` |
| `redimensionable` | Si la persona puede cambiar su tamaño | Lógico | `VERDAD` |
| `modal` | Si bloquea las demás ventanas mientras se ve | Lógico | `VERDAD` |
| `padre` | De quién depende | Identificador o `NULO`. Sólo se lee | Su argumento |

| Evento | Recibe la función | Cuándo |
| --- | --- | --- |
| `cerrar` | `id` | Se va a cerrar. Si la función devuelve `VERDAD`, sigue abierto |

**Acciones:** `Contener` y `Quitar`, con un solo componente dentro, y `Cerrar`.

- Empieza oculto, y `Mostrar` no espera una respuesta.
- `Cerrar`, el botón de la barra y `Escape` avisan con `cerrar` y después lo ocultan: conserva lo que contiene, sus propiedades y sus
  conexiones, y se puede volver a mostrar. `Ocultar` lo oculta sin avisar.
- Termina cuando se cierra su padre, y su identificador deja de existir. Sin padre, dura lo que el programa.

### `DialogoAlerta`

`DialogoAlerta(id, mensaje)` · Un mensaje con botones. No es parte de una ventana: no se muestra con `Mostrar`, sino con sus dos funciones.

| Propiedad | Qué es | Valores | Al crearlo |
| --- | --- | --- | --- |
| `mensaje` | Lo que dice, en grande | Cadena | Su argumento |
| `detalle` | Algo más que decir, debajo | Cadena o `NULO` | `NULO` |
| `botones` | Los textos de sus botones. Sin ninguno, tiene uno para cerrarlo | Arreglo de cadenas | `[]` |
| `boton_cancelar` | El que vale por cerrarlo. `-1` es ninguno | Entero desde -1 | `-1` |
| `boton_predeterminado` | El que se pulsa con `Entrar`. `-1` es ninguno | Entero desde -1 | `-1` |
| `modal` | Si bloquea la ventana mientras se ve | Lógico | `VERDAD` |

| Acción | Qué hace |
| --- | --- |
| `MostrarAlerta(dialogo, ventana)` | Lo enseña y sigue, sin esperar una respuesta |
| `ElegirAlerta(dialogo, ventana)` | Lo enseña, espera y da el número del botón elegido |

- Los botones se cuentan desde 0. Si se cancela y no hay `boton_cancelar`, `ElegirAlerta` da `-1`.
- `ventana` es la ventana sobre la que sale, o `NULO`.

```clrs
DialogoAlerta("borrar", "¿Borrar la lista?")
Establecer("borrar", "botones", ["Cancelar", "Borrar"])
Establecer("borrar", "boton_cancelar", 0)

si ElegirAlerta("borrar", NULO) == 1
    escribir "Borrada"
```

### `DialogoArchivo`

`DialogoArchivo(id)` · El diálogo del sistema para elegir archivos y carpetas. Sólo elige: ninguna de sus funciones lee, crea ni escribe
nada.

| Propiedad | Qué es | Valores | Al crearlo |
| --- | --- | --- | --- |
| `titulo` | Lo que dice su barra | Cadena o `NULO` | `NULO` |
| `etiqueta_aceptar` | El texto del botón que acepta | Cadena o `NULO` | `NULO` |
| `modal` | Si bloquea la ventana mientras se ve | Lógico | `VERDAD` |
| `archivo_inicial` | El archivo que sale elegido | Cadena o `NULO` | `NULO` |
| `carpeta_inicial` | La carpeta donde empieza | Cadena o `NULO` | `NULO` |
| `nombre_inicial` | El nombre que propone al guardar | Cadena o `NULO` | `NULO` |
| `filtros` | Qué archivos enseña: cada filtro es `[nombre, patrones]` | Arreglo de filtros | `[]` |
| `filtro_predeterminado` | El filtro que sale elegido, desde 0. `-1` es ninguno | Entero desde -1 | `-1` |

| Acción | Qué hace |
| --- | --- |
| `ElegirArchivo(dialogo, ventana)` | Da la ruta de un archivo, o `NULO` si se cancela |
| `ElegirArchivos(dialogo, ventana)` | Da un arreglo de rutas, vacío si se cancela |
| `GuardarArchivo(dialogo, ventana)` | Da la ruta de destino, o `NULO` |
| `ElegirCarpeta(dialogo, ventana)` | Da la ruta de una carpeta, o `NULO` |
| `ElegirCarpetas(dialogo, ventana)` | Da un arreglo de rutas, vacío si se cancela |

- El programa espera en la llamada, y sus ventanas siguen respondiendo.
- Los filtros sólo valen para archivos: Windows no los admite al elegir carpetas.
- Un lugar que no es una carpeta del equipo, como una cámara, es el error `CLRS_GUI_FILE_NOT_LOCAL`.

```clrs
DialogoArchivo("selector")
Establecer("selector", "titulo", "Elegir una imagen")
Establecer("selector", "filtros", [["Imágenes", ["*.png", "*.jpg"]], ["Texto", ["*.txt", "*.md"]]])
ruta = ElegirArchivo("selector", NULO)

si ruta != NULO
    escribir ruta
```

## Botones

### `Boton`

`Boton(id, texto)` · Un botón de acción.

| Propiedad | Qué es | Valores | Al crearlo |
| --- | --- | --- | --- |
| `texto` | Lo que dice. Vacío si muestra un icono | Cadena | Su argumento |
| `icono` | Nombre de un [icono](gui-appearance.md#6-iconos), que ocupa el lugar del texto | Cadena o `NULO` | `NULO` |
| `marco` | Si tiene borde | Lógico | `VERDAD` |

| Evento | Recibe la función | Cuándo |
| --- | --- | --- |
| `clic` | `id` | Se pulsa, con el puntero o con el teclado |
| `activar` | `id` | Se pulsa con el teclado, antes de `clic` |

El texto y el icono ocupan el mismo lugar: poner uno quita el otro. Con `icono` en `NULO` se quita el icono; si no había, el texto se
conserva. Lo mismo en los demás botones.

### `BotonAlternable`

`BotonAlternable(id, texto)` · Un botón que se queda pulsado.

| Propiedad | Qué es | Valores | Al crearlo |
| --- | --- | --- | --- |
| `texto` | Lo que dice. Vacío si muestra un icono | Cadena | Su argumento |
| `icono` | Nombre de un [icono](gui-appearance.md#6-iconos), que ocupa el lugar del texto | Cadena o `NULO` | `NULO` |
| `marco` | Si tiene borde | Lógico | `VERDAD` |
| `activo` | Si está pulsado | Lógico | `FALSO` |
| `grupo` | Otro `BotonAlternable`: de los que forman un grupo sólo puede haber uno pulsado | Identificador o `NULO` | `NULO` |

| Evento | Recibe la función | Cuándo |
| --- | --- | --- |
| `clic` | `id` | Se pulsa |
| `alternado` | `id, activo` | Cambia `activo` |

### `BotonMenu`

`BotonMenu(id, texto, opciones)` · Un botón que abre una lista de acciones. Siempre muestra una flecha, para que se vea que abre algo.

| Propiedad | Qué es | Valores | Al crearlo |
| --- | --- | --- | --- |
| `texto` | Lo que dice. Vacío si muestra un icono | Cadena | Su argumento |
| `icono` | Nombre de un [icono](gui-appearance.md#6-iconos), que ocupa el lugar del texto | Cadena o `NULO` | `NULO` |
| `marco` | Si tiene borde | Lógico | `VERDAD` |
| `opciones` | Los textos de las acciones | Arreglo de cadenas no vacías | Su argumento |

| Evento | Recibe la función | Cuándo |
| --- | --- | --- |
| `opcion_activada` | `id, indice, texto` | Se elige una acción. `indice` cuenta desde 0 |

- Se abre con un clic, `Entrar`, `Espacio` o flecha abajo, y se cierra con `Escape`.
- No recuerda la última acción: para elegir un valor está `ListaDesplegable`.
- Sin opciones se ve atenuado y no se abre.

### `Enlace`

`Enlace(id, uri, texto)` · Un texto que abre una dirección de Internet.

| Propiedad | Qué es | Valores | Al crearlo |
| --- | --- | --- | --- |
| `texto` | Lo que dice. Vacío si muestra un icono | Cadena | Su argumento |
| `icono` | Nombre de un [icono](gui-appearance.md#6-iconos), que ocupa el lugar del texto | Cadena o `NULO` | `NULO` |
| `marco` | Si tiene borde | Lógico | `FALSO` |
| `uri` | La dirección | Cadena | Su argumento |
| `visitado` | Si ya se abrió | Lógico | `FALSO` |

| Evento | Recibe la función | Cuándo |
| --- | --- | --- |
| `clic` | `id` | Se pulsa |
| `activar_enlace` | `id, uri` | Se va a abrir. Si la función devuelve `VERDAD`, no se abre: lo atendió el programa |

## Escribir

### `CampoEntrada`

`CampoEntrada(id)` · Un campo de texto de una línea.

| Propiedad | Qué es | Valores | Al crearlo |
| --- | --- | --- | --- |
| `texto` | Lo que tiene escrito | Cadena | `""` |
| `editable` | Si la persona puede cambiarlo | Lógico | `VERDAD` |
| `marcador` | Lo que se ve mientras está vacío | Cadena o `NULO` | `NULO` |
| `longitud_maxima` | Cuántos caracteres admite. Con `0` no hay límite | Entero de 0 a 65535 | `0` |
| `ancho_caracteres` | Cuántos caracteres ocupa como mínimo. Con `-1` decide él | Entero desde -1 | `-1` |
| `alineacion_texto` | Dónde va el texto: `0` es al principio y `1`, al final | De 0 a 1 | `0` |
| `marco` | Si tiene borde | Lógico | `VERDAD` |

| Evento | Recibe la función | Cuándo |
| --- | --- | --- |
| `cambio` | `id, texto` | Cambia el texto |
| `activar` | `id, texto` | Se pulsa `Entrar` |

`longitud_maxima` descarta los caracteres que sobran, al escribir y también al asignar `texto`.

### `CampoContrasena`

`CampoContrasena(id)` · Un campo que no enseña lo que se escribe ni deja copiarlo.

| Propiedad | Qué es | Valores | Al crearlo |
| --- | --- | --- | --- |
| `texto` | Lo que tiene escrito | Cadena | `""` |
| `editable` | Si la persona puede cambiarlo | Lógico | `VERDAD` |
| `marcador` | Lo que se ve mientras está vacío | Cadena o `NULO` | `NULO` |
| `mostrar_revelar` | Si tiene un botón para ver lo escrito | Lógico | `FALSO` |
| `activar_predeterminado` | Se guarda, pero no hace nada: una ventana no tiene botón predeterminado | Lógico | `FALSO` |

| Evento | Recibe la función | Cuándo |
| --- | --- | --- |
| `cambio` | `id, texto` | Cambia el texto |
| `activar` | `id, texto` | Se pulsa `Entrar` |

Una contraseña no aparece en ningún mensaje de error.

### `AreaTexto`

`AreaTexto(id)` · Un campo de texto de varias líneas.

| Propiedad | Qué es | Valores | Al crearlo |
| --- | --- | --- | --- |
| `texto` | Lo que tiene escrito | Cadena | `""` |
| `editable` | Si la persona puede cambiarlo | Lógico | `VERDAD` |
| `modo_ajuste` | Por dónde saltan las líneas que no caben | `"ninguno"`, `"caracter"`, `"palabra"`, `"palabra_caracter"` | `"ninguno"` |
| `monoespaciado` | Si todas sus letras miden lo mismo | Lógico | `FALSO` |
| `acepta_tabulador` | Si el tabulador escribe en ella en vez de pasar al control siguiente | Lógico | `VERDAD` |
| `cursor_visible` | Si se ve dónde se escribe | Lógico | `VERDAD` |
| `sobrescritura` | Si lo que se escribe reemplaza lo que había | Lógico | `FALSO` |

| Evento | Recibe la función | Cuándo |
| --- | --- | --- |
| `cambio` | `id, texto` | Cambia el texto |

### `CampoNumerico`

`CampoNumerico(id, minimo, maximo, incremento)` · Un número con dos flechas. `minimo` no puede ser mayor que `maximo`, e `incremento` tiene
que ser mayor que 0.

| Propiedad | Qué es | Valores | Al crearlo |
| --- | --- | --- | --- |
| `valor` | Su número | Número | `minimo` |
| `minimo` | El menor que admite | Número | Su argumento |
| `maximo` | El mayor | Número | Su argumento |
| `paso` | Cuánto cambia con cada flecha | Número mayor que 0 | El argumento `incremento` |
| `decimales` | Con cuántos se escribe | Entero desde 0 | `0` |
| `solo_numeros` | Si sólo deja escribir números | Lógico | `VERDAD` |
| `ajustar_saltos` | Si el número siempre está a un número entero de pasos del mínimo | Lógico | `FALSO` |
| `ciclico` | Si después del máximo sigue el mínimo | Lógico | `FALSO` |

| Evento | Recibe la función | Cuándo |
| --- | --- | --- |
| `valor_cambiado` | `id, valor` | Cambia el número |
| `activar` | `id, valor` | Se pulsa `Entrar` |

- Un `valor` fuera del intervalo es un error y no cambia nada. Al cambiar un límite, el otro se conserva y el valor pasa al más cercano si
  quedó fuera.
- El argumento se llama `incremento` porque `paso` es una palabra del lenguaje.

## Elegir

### `Casilla`

`Casilla(id, texto)` · Una opción que se marca o no, sin depender de las demás. Para elegir una entre varias está `BotonRadio`.

| Propiedad | Qué es | Valores | Al crearlo |
| --- | --- | --- | --- |
| `texto` | Lo que dice | Cadena | Su argumento |
| `activo` | Si está marcada | Lógico | `FALSO` |
| `indeterminado` | Si no se ve ni marcada ni sin marcar | Lógico | `FALSO` |

| Evento | Recibe la función | Cuándo |
| --- | --- | --- |
| `alternado` | `id, activo` | Cambia `activo` |
| `activar` | `id` | Se pulsa con el teclado |

### `BotonRadio`

`BotonRadio(id, texto, grupo)` · Una opción de la que sólo puede haber una elegida en su grupo. `grupo` es un nombre que comparten las
opciones, no un componente.

| Propiedad | Qué es | Valores | Al crearlo |
| --- | --- | --- | --- |
| `texto` | Lo que dice | Cadena | Su argumento |
| `activo` | Si es la elegida | Lógico | `FALSO` |
| `grupo` | El nombre de su grupo | Cadena no vacía. Sólo se lee | Su argumento |

| Evento | Recibe la función | Cuándo |
| --- | --- | --- |
| `alternado` | `id, activo` | Cambia `activo` |

- Elegir una quita la anterior. Asignar `FALSO` a la elegida deja el grupo sin ninguna; pulsarla otra vez, no.
- Al cambiar se avisa a las dos, primero a la que se quita. Cuando se atiende el primer aviso, el grupo ya está como queda.

### `Interruptor`

`Interruptor(id)` · Algo que se enciende o se apaga.

| Propiedad | Qué es | Valores | Al crearlo |
| --- | --- | --- | --- |
| `activo` | Si está encendido | Lógico | `FALSO` |

| Evento | Recibe la función | Cuándo |
| --- | --- | --- |
| `alternado` | `id, activo` | Cambia `activo` |

Tiene un tamaño fijo. Por eso empieza con `alineacion_horizontal` en `"inicio"` y `alineacion_vertical` en `"centro"`, y no en `"rellenar"`
como los demás.

### `ListaDesplegable`

`ListaDesplegable(id, opciones)` · Una lista de la que se elige una opción.

| Propiedad | Qué es | Valores | Al crearlo |
| --- | --- | --- | --- |
| `opciones` | Los textos de las opciones | Arreglo de cadenas | Su argumento |
| `seleccion` | La elegida, desde 0. `-1` es ninguna | Entero desde -1 | `0` |
| `valor` | El texto de la elegida | Cadena o `NULO`. Sólo se lee | El de la primera |
| `busqueda` | Si deja buscar entre ellas | Lógico | `FALSO` |
| `mostrar_flecha` | Si se ve la flecha | Lógico | `VERDAD` |

| Evento | Recibe la función | Cuándo |
| --- | --- | --- |
| `seleccion_cambiada` | `id, indice, valor` | Cambia la elegida. Sin ninguna, `indice` es `-1` y `valor`, `NULO` |
| `activar` | `id` | Se abre con el teclado |

Sin opciones, `seleccion` es `-1`. Al reemplazarlas se conserva la posición elegida si sigue existiendo; si no, pasa a `-1`.

### `CuadroCombinado`

`CuadroCombinado(id, opciones)` · Un campo en el que se escribe o se elige una opción. Puede no tener opciones, o tenerlas repetidas.

| Propiedad | Qué es | Valores | Al crearlo |
| --- | --- | --- | --- |
| `opciones` | Los textos de las opciones | Arreglo de cadenas | Su argumento |
| `texto` | Lo que tiene escrito | Cadena | `""` |
| `marcador` | Lo que se ve mientras está vacío | Cadena o `NULO` | `NULO` |
| `seleccion` | La opción que coincide con el texto, desde 0. `-1` es ninguna | Entero desde -1 | `-1` |

| Evento | Recibe la función | Cuándo |
| --- | --- | --- |
| `cambio` | `id, texto` | Cambia el texto |
| `seleccion_cambiada` | `id, indice, valor` | Cambia la opción. Sin ninguna, `indice` es `-1` y `valor`, `NULO` |
| `activar` | `id, texto` | Se pulsa `Entrar` o se elige una opción de la lista. Nunca lo causa el programa |

- `texto` y `seleccion` van siempre de acuerdo. Asignar una posición copia su texto; `-1` la quita y conserva el texto. Un texto igual al de
  una opción la elige: la primera, si hay varias.
- Al reemplazar `opciones` se conserva el texto y se vuelve a buscar.
- Al escribir se ven las opciones que contienen el texto, sin distinguir mayúsculas; con el botón o la flecha abajo, todas. Las flechas las
  recorren, `Entrar` acepta la señalada y `Escape` cierra la lista.
- Los tres eventos ocurren en el orden de la tabla.

### `CuadroLista`

`CuadroLista(id)` · Una lista en la que cada fila es un componente.

| Propiedad | Qué es | Valores | Al crearlo |
| --- | --- | --- | --- |
| `modo_seleccion` | Cuántas filas se pueden elegir. `explorar` es como `unica`, pero la persona no puede dejarla vacía | `"ninguno"`, `"unica"`, `"explorar"`, `"multiple"` | `"unica"` |
| `activar_un_clic` | Si basta un clic para activar una fila. Si no, hacen falta dos | Lógico | `VERDAD` |
| `separadores` | Si hay una línea entre las filas | Lógico | `FALSO` |
| `seleccion` | Las filas elegidas, desde 0 | Entero, arreglo o `NULO` | `-1` |

| Evento | Recibe la función | Cuándo |
| --- | --- | --- |
| `fila_activada` | `id, indice` | Se activa una fila |
| `seleccion_cambiada` | `id, seleccion` | Cambian las elegidas |

**Acciones:** `Anexar`, `Preponer` y `Quitar`.

`seleccion` es un entero en los modos `unica` y `explorar`, con `-1` si no hay ninguna; un arreglo de enteros en `multiple`, y `NULO` en
`ninguno`.

### `Deslizador`

`Deslizador(id, orientacion, minimo, maximo, incremento)` · Un número que se elige arrastrando. Sus límites y su `incremento` siguen las
reglas de `CampoNumerico`.

| Propiedad | Qué es | Valores | Al crearlo |
| --- | --- | --- | --- |
| `valor` | Su número | Número | `minimo` |
| `minimo` | El menor que admite | Número | Su argumento |
| `maximo` | El mayor | Número | Su argumento |
| `paso` | Cuánto cambia con cada flecha | Número mayor que 0 | El argumento `incremento` |
| `decimales` | Con cuántos se escribe | Entero desde 0 | `0` |
| `orientacion` | Hacia dónde se extiende | `"horizontal"`, `"vertical"` | Su argumento |
| `mostrar_valor` | Si se ve el número | Lógico | `FALSO` |
| `posicion_valor` | De qué lado se ve | `"izquierda"`, `"derecha"`, `"arriba"`, `"abajo"` | `"arriba"` |
| `mostrar_origen` | Si se resalta desde el principio hasta donde está | Lógico | `VERDAD` |
| `invertido` | Si crece al revés | Lógico | `FALSO` |

| Evento | Recibe la función | Cuándo |
| --- | --- | --- |
| `valor_cambiado` | `id, valor` | Cambia el número |

### `SelectorFecha`

`SelectorFecha(id)` · Un calendario. Una fecha es `[año, mes, día]`, con el mes de 1 a 12: `[2026, 9, 9]`.

| Propiedad | Qué es | Valores | Al crearlo |
| --- | --- | --- | --- |
| `fecha` | La elegida | `[año, mes, día]` | La de hoy |
| `mostrar_dias_semana` | Si se ven los nombres de los días | Lógico | `VERDAD` |
| `mostrar_encabezado` | Si se ven el mes y el año | Lógico | `VERDAD` |
| `mostrar_numeros_semana` | Si se ve el número de cada semana | Lógico | `FALSO` |

| Evento | Recibe la función | Cuándo |
| --- | --- | --- |
| `fecha_cambiada` | `id, fecha` | Cambia la fecha |

| Acción | Qué hace |
| --- | --- |
| `MarcarDia(calendario, dia)` | Señala un día, de 1 a 31, en todos los meses |
| `DesmarcarDia(calendario, dia)` | Le quita la señal |
| `LimpiarMarcas(calendario)` | Las quita todas |

### `SelectorHora`

`SelectorHora(id)` · Una hora, con un campo para cada parte.

| Propiedad | Qué es | Valores | Al crearlo |
| --- | --- | --- | --- |
| `valor` | `[hora, minuto]` o `[hora, minuto, segundo]`, de 0 a 23 y de 0 a 59 | Arreglo de 2 o 3 enteros | `[0, 0]` |

| Evento | Recibe la función | Cuándo |
| --- | --- | --- |
| `valor_cambiado` | `id, valor` | Cambia la hora. Avisa una vez, aunque cambien varias partes |

Los segundos se ven si la hora que se asigna los lleva, y al leerla tiene la misma forma. Una hora que no existe es un error y no cambia
nada.

### `SelectorColor`

`SelectorColor(id)` · Un botón con la muestra y el código de un color. Al pulsarlo abre un panel con la gama, el tono, unas muestras y un
campo para escribir el código.

| Propiedad | Qué es | Valores | Al crearlo |
| --- | --- | --- | --- |
| `color` | El elegido. Admite minúsculas y se lee en mayúsculas | `"#RRGGBB"` | `"#000000"` |

| Evento | Recibe la función | Cuándo |
| --- | --- | --- |
| `color_cambiado` | `id, color` | Cambia el color |

- No hay transparencia. Un texto que no es un color es un error y no cambia nada.
- Se abre con un clic, `Entrar`, `Espacio` o flecha abajo, y se cierra con `Escape`, al pulsar fuera o al pasar a otro control.
- En la gama y en el tono se avanza con las flechas, y diez veces más con `Mayús`. Un código vale en cuanto está completo, con `#` o sin él.

```clrs
CambiarFondo(id, color)
    escribir color

SelectorColor("fondo")
Establecer("fondo", "color", "#1f6cc9")
Conectar("fondo", "color_cambiado", CambiarFondo)
```

## Menús y navegación

### `BarraMenu`

`BarraMenu(id)` · La barra de menús de una ventana. Se añade al principio de su `Caja` principal.

| Propiedad | Qué es | Valores | Al crearlo |
| --- | --- | --- | --- |
| `cantidad` | Cuántos menús tiene | Entero desde 0. Sólo se lee | `0` |

**Acciones:** `Anexar`, `Preponer` y `Quitar`, sólo con `Menu`.

- Un menú que se quita queda libre, con sus propiedades y sus conexiones. Los que siguen en ella se cierran con ella.
- `Enfocar` lleva el teclado al primer título que se puede abrir.

### `Menu`

`Menu(id, titulo, opciones)` · Un menú de una `BarraMenu`. Fuera de ella no se ve: no tiene propiedades comunes ni va en una `Caja`.

| Propiedad | Qué es | Valores | Al crearlo |
| --- | --- | --- | --- |
| `titulo` | Lo que dice en la barra | Cadena | Su argumento |
| `opciones` | Los textos de sus opciones | Arreglo de cadenas no vacías | Su argumento |
| `habilitado` | Si se puede abrir | Lógico | `VERDAD` |

| Evento | Recibe la función | Cuándo |
| --- | --- | --- |
| `opcion_activada` | `id, indice, texto` | Se elige una opción. `indice` distingue dos con el mismo texto |

- Es un menú sencillo: no hay submenús, separadores ni atajos. Sin opciones o sin habilitar, el título se ve atenuado.
- Las opciones se pueden cambiar aunque esté abierto, y no avisa. Cerrarlo sin elegir, tampoco.

### `MenuContextual`

`MenuContextual(id, destino, opciones)` · El menú que sale con el botón derecho sobre `destino`, que es cualquier componente que se ve o una
ventana.

| Propiedad | Qué es | Valores | Al crearlo |
| --- | --- | --- | --- |
| `destino` | Sobre qué sale | Identificador. Sólo se lee | Su argumento |
| `opciones` | Los textos de sus opciones | Arreglo de cadenas no vacías | Su argumento |
| `habilitado` | Si se abre | Lógico | `VERDAD` |

| Evento | Recibe la función | Cuándo |
| --- | --- | --- |
| `opcion_activada` | `id, indice, texto` | Se elige una opción. `id` es el del menú, no el de su destino |

- Cada destino admite uno, y dura lo mismo que él: no se retira, sólo se deshabilita.
- También se abre con la tecla Menú o `Mayús` + `F10` si el teclado está en el destino o en algo que contiene y, en una pantalla táctil, con
  una pulsación larga. Si un componente y quien lo contiene tienen menú, sale el del componente.
- Los campos de texto conservan su menú de edición, y las opciones se agregan al final.
- El destino recibe `presionado`, pero no `liberado`, porque el menú ya está abierto.

### `Pestanas`

`Pestanas(id)` · Varias páginas, de las que se ve una.

| Propiedad | Qué es | Valores | Al crearlo |
| --- | --- | --- | --- |
| `cantidad` | Cuántas páginas tiene | Entero desde 0. Sólo se lee | `0` |
| `seleccion` | La que se ve, desde 0. Sólo es `-1` si no hay ninguna | Entero desde -1 | `-1` |

| Evento | Recibe la función | Cuándo |
| --- | --- | --- |
| `seleccion_cambiada` | `id, indice` | Cambia la página, también si otra ocupa el lugar de la elegida |

| Acción | Qué hace |
| --- | --- |
| `AgregarSeccion(id, titulo, contenido)` | Agrega una página al final, con un título no vacío y un componente. La primera queda elegida |
| `Quitar(id, contenido)` | Retira la página de ese componente. Si era la elegida, pasa a serlo la siguiente o, si era la última, la anterior |

Si los títulos no caben, las pestañas se desplazan.

### `MigasPan`

`MigasPan(id, ruta)` · El camino hasta donde se está, como `Inicio › Cursos › Álgebra`. Son textos: no tienen que ver con carpetas.

| Propiedad | Qué es | Valores | Al crearlo |
| --- | --- | --- | --- |
| `ruta` | De la raíz al lugar actual. Puede estar vacía | Arreglo de cadenas no vacías | Su argumento |
| `actual` | El último, o `NULO` si no hay ninguno | Cadena o `NULO`. Sólo se lee | El último |

| Evento | Recibe la función | Cuándo |
| --- | --- | --- |
| `elemento_activado` | `id, indice, texto` | Se elige cualquiera menos el último, que sólo informa |

No cambia `ruta` por su cuenta: eso lo decide el programa.

### `BarraHerramientas`

`BarraHerramientas(id)` · Una fila de botones.

| Propiedad | Qué es | Valores | Al crearlo |
| --- | --- | --- | --- |
| `orientacion` | Hacia dónde van | `"horizontal"`, `"vertical"` | `"horizontal"` |
| `separacion` | Cuánto hay entre uno y otro | Entero desde 0 | `4` |

**Acciones:** `Anexar`, `Preponer` y `Quitar`, sólo con `Boton`, `BotonAlternable`, `BotonMenu`, `Enlace` y `Separador`.

### `BarraDesplazamiento`

`BarraDesplazamiento(id, orientacion)` · Una barra que maneja un número. Para desplazar un componente está `ContenedorDesplazable`.

| Propiedad | Qué es | Valores | Al crearlo |
| --- | --- | --- | --- |
| `orientacion` | Hacia dónde se extiende | `"horizontal"`, `"vertical"` | Su argumento |
| `minimo` | El menor valor | Número | `0` |
| `maximo` | El mayor, que se puede alcanzar | Número | `100` |
| `valor` | Su número | Número | `0` |
| `paso` | Cuánto cambia con las flechas | Número mayor que 0 | `1` |
| `pagina` | Cuánto cambia con `RePág` y `AvPág`, y lo que mide su tirador | Número mayor que 0 | `10` |

| Evento | Recibe la función | Cuándo |
| --- | --- | --- |
| `valor_cambiado` | `id, valor` | Cambia el número, también al ajustarlo a unos límites nuevos |

Los límites y el `valor` siguen las reglas de `CampoNumerico`. Al arrastrar y con la rueda puede haber decimales.

## Organizar

### `Caja`

`Caja(id, orientacion, separacion)` · Pone lo que contiene en una fila o en una columna.

| Propiedad | Qué es | Valores | Al crearlo |
| --- | --- | --- | --- |
| `orientacion` | Hacia dónde va lo que contiene | `"horizontal"`, `"vertical"` | Su argumento |
| `separacion` | Cuánto hay entre uno y otro | Entero desde 0 | Su argumento |
| `homogeneo` | Si todos ocupan lo mismo | Lógico | `FALSO` |

**Acciones:** `Anexar`, `Preponer` y `Quitar`.

### `Cuadricula`

`Cuadricula(id)` · Pone lo que contiene en filas y columnas.

| Propiedad | Qué es | Valores | Al crearlo |
| --- | --- | --- | --- |
| `separacion_filas` | Cuánto hay entre una fila y otra | Entero de 0 a 32767 | `0` |
| `separacion_columnas` | Cuánto hay entre una columna y otra | Entero de 0 a 32767 | `0` |
| `filas_homogeneas` | Si todas las filas miden lo mismo | Lógico | `FALSO` |
| `columnas_homogeneas` | Si todas las columnas miden lo mismo | Lógico | `FALSO` |

| Acción | Qué hace |
| --- | --- |
| `Colocar(cuadricula, componente, columna, fila, ancho, alto)` | Lo pone en esa celda, contando desde 0, y ocupa ese número de columnas y de filas, que es 1 o más |
| `Quitar(cuadricula, componente)` | Lo saca |

### `ContenedorDesplazable`

`ContenedorDesplazable(id)` · Enseña una parte de algo que no cabe, con barras para moverse.

| Propiedad | Qué es | Valores | Al crearlo |
| --- | --- | --- | --- |
| `politica_horizontal` | Cuándo se ve la barra horizontal | `"automatico"`, `"siempre"`, `"nunca"` | `"automatico"` |
| `politica_vertical` | Cuándo se ve la vertical | `"automatico"`, `"siempre"`, `"nunca"` | `"automatico"` |
| `desplazamiento_cinetico` | Si sigue moviéndose al soltarlo | Lógico | `VERDAD` |
| `desplazamiento_superpuesto` | Si las barras van encima de lo que contiene | Lógico | `VERDAD` |
| `marco` | Si tiene borde | Lógico | `FALSO` |
| `ancho_contenido_minimo` | El ancho que debe verse como mínimo. Con `-1` decide él | Entero desde -1 | `-1` |
| `alto_contenido_minimo` | El alto, igual | Entero desde -1 | `-1` |
| `ancho_contenido_maximo` | El ancho que puede ocupar. Con `-1`, el que haga falta | Entero desde -1 | `-1` |
| `alto_contenido_maximo` | El alto, igual | Entero desde -1 | `-1` |

| Evento | Recibe la función | Cuándo |
| --- | --- | --- |
| `borde_alcanzado` | `id, borde` | Llega a un borde: `"izquierda"`, `"derecha"`, `"arriba"` o `"abajo"` |
| `borde_excedido` | `id, borde` | Intenta seguir después del borde |

**Acciones:** `Contener` y `Quitar`, con un solo componente dentro.

### `Grupo`

`Grupo(id, titulo)` · Un marco con un título alrededor de algo. No hace que sus opciones se excluyan: eso lo decide el `grupo` de
`BotonRadio`.

| Propiedad | Qué es | Valores | Al crearlo |
| --- | --- | --- | --- |
| `titulo` | Lo que dice. Vacío, sólo queda el marco | Cadena | Su argumento |

**Acciones:** `Contener` y `Quitar`, con un solo componente dentro.

### `Expandible`

`Expandible(id, titulo)` · Una sección que se abre y se cierra.

| Propiedad | Qué es | Valores | Al crearlo |
| --- | --- | --- | --- |
| `titulo` | Lo que dice | Cadena | Su argumento |
| `expandido` | Si está abierta | Lógico | `FALSO` |

| Evento | Recibe la función | Cuándo |
| --- | --- | --- |
| `alternado` | `id, expandido` | Se abre o se cierra |

**Acciones:** `Contener` y `Quitar`, con un solo componente dentro, esté abierta o cerrada.

Cerrarla conserva lo que contiene. Mientras está cerrada, `Enfocar` algo de dentro da `FALSO`.

### `Acordeon`

`Acordeon(id)` · Varias secciones, de las que como mucho hay una abierta.

| Propiedad | Qué es | Valores | Al crearlo |
| --- | --- | --- | --- |
| `cantidad` | Cuántas secciones tiene | Entero desde 0. Sólo se lee | `0` |
| `seleccion` | La abierta, desde 0. `-1` es ninguna | Entero desde -1 | `-1` |

| Evento | Recibe la función | Cuándo |
| --- | --- | --- |
| `seleccion_cambiada` | `id, indice` | Cambia la abierta. Pasar de una a otra es un solo aviso, y cerrarla da `-1` |

| Acción | Qué hace |
| --- | --- |
| `AgregarSeccion(id, titulo, contenido)` | Agrega una sección cerrada al final, con un título no vacío y un componente |
| `Quitar(id, contenido)` | Retira la sección de ese componente. Si era la abierta, no queda ninguna |

### `Separador`

`Separador(id, orientacion)` · Una línea.

| Propiedad | Qué es | Valores | Al crearlo |
| --- | --- | --- | --- |
| `orientacion` | La de la línea: dentro de una `Caja` vertical se usa `"horizontal"` | `"horizontal"`, `"vertical"` | Su argumento |

## Mostrar datos

### `Tabla`

`Tabla(id, columnas)` · Filas y columnas de datos.

| Propiedad | Qué es | Valores | Al crearlo |
| --- | --- | --- | --- |
| `columnas` | Los títulos | Arreglo de cadenas | Su argumento |
| `datos` | Las filas, cada una con tantas celdas como columnas | Arreglo de filas | `[]` |
| `modo_seleccion` | Como en `CuadroLista` | `"ninguno"`, `"unica"`, `"explorar"`, `"multiple"` | `"unica"` |
| `seleccion` | Como en `CuadroLista` | Entero, arreglo o `NULO` | `-1` |
| `reordenable` | Si la persona puede cambiar el orden de las columnas | Lógico | `VERDAD` |
| `separadores_filas` | Si hay una línea entre las filas | Lógico | `FALSO` |
| `separadores_columnas` | Si hay una línea entre las columnas | Lógico | `FALSO` |
| `activar_un_clic` | Si basta un clic para activar una fila | Lógico | `FALSO` |
| `seleccion_arrastre` | Si al arrastrar se eligen varias | Lógico | `FALSO` |

| Evento | Recibe la función | Cuándo |
| --- | --- | --- |
| `fila_activada` | `id, indice, fila` | Se activa una fila. `fila` son sus datos |
| `seleccion_cambiada` | `id, seleccion` | Cambian las elegidas |

| Acción | Qué hace |
| --- | --- |
| `AnexarFila(vista, fila)` | Añade una fila al final |
| `QuitarFila(vista, indice)` | Quita una, contando desde 0 |
| `LimpiarFilas(vista)` | Las quita todas |

Una celda es una cadena, un número, un lógico o `NULO`, y se ve como la muestra `escribir`. No es un componente.

```clrs
Tabla("alumnos", ["Nombre", "Edad", "Activo"])
Establecer("alumnos", "datos", [["Ana", 24, VERDAD], ["Luis", 31, FALSO]])
AnexarFila("alumnos", ["Eva", 19, VERDAD])
```

### `ListaJerarquica`

`ListaJerarquica(id)` · Un árbol: elementos con otros dentro.

| Propiedad | Qué es | Valores | Al crearlo |
| --- | --- | --- | --- |
| `datos` | Los elementos, cada uno `[clave, padre, texto]` | Arreglo de elementos | `[]` |
| `seleccion` | La clave del elegido | Cadena no vacía o `NULO` | `NULO` |
| `expandidos` | Las claves de las ramas abiertas, en el orden de `datos` | Arreglo de cadenas no vacías | `[]` |

| Evento | Recibe la función | Cuándo |
| --- | --- | --- |
| `expansion_cambiada` | `id, expandidos` | Se abre o se cierra una rama |
| `seleccion_cambiada` | `id, clave` | Cambia el elegido. `clave` es `NULO` si no queda ninguno |
| `elemento_activado` | `id, clave, texto` | La persona activa un elemento, con `Entrar` o con dos clics |

- `clave` es una cadena que no se repite; `padre`, `NULO` o la clave de un elemento anterior, y `texto`, lo que se ve. Puede haber varias
  raíces.
- Un valor que no cumple eso se rechaza entero y no cambia nada.
- El elegido nunca queda dentro de una rama cerrada: elegirlo abre las que lo contienen, y cerrar una de ellas la elige a ella.
- Al cambiar `datos` se conservan el elegido y las ramas abiertas cuyas claves siguen existiendo. Una rama recuerda las que tenía abiertas
  dentro.
- Las flechas de arriba y abajo recorren lo que se ve; la derecha abre una rama y la izquierda la cierra. `Ctrl` y un clic sobre el elegido
  lo quita.
- Si cambian las dos cosas, primero avisa `expansion_cambiada`.

```clrs
ListaJerarquica("temario")
Establecer("temario", "datos", [["a", NULO, "Álgebra"], ["a1", "a", "Matrices"], ["g", NULO, "Grafos"]])
Establecer("temario", "expandidos", ["a"])
```

## Informar

### `Etiqueta`

`Etiqueta(id, texto)` · Un texto. Se ve tal como está escrito, como todos los de la biblioteca: no hay marcas de formato.

| Propiedad | Qué es | Valores | Al crearlo |
| --- | --- | --- | --- |
| `texto` | Lo que dice | Cadena | Su argumento |
| `seleccionable` | Si se puede seleccionar para copiarlo | Lógico | `FALSO` |
| `ajuste_linea` | Si salta de línea al no caber | Lógico | `FALSO` |
| `modo_ajuste` | Por dónde salta | `"ninguno"`, `"caracter"`, `"palabra"`, `"palabra_caracter"` | `"ninguno"` |
| `justificacion` | Cómo se alinean sus líneas | `"izquierda"`, `"derecha"`, `"centro"`, `"rellenar"` | `"izquierda"` |
| `elipsis` | Por dónde se recorta si no cabe | `"ninguno"`, `"inicio"`, `"medio"`, `"fin"` | `"ninguno"` |
| `ancho_caracteres` | Cuántos caracteres ocupa como mínimo. Con `-1`, los que tenga | Entero desde -1 | `-1` |

### `Encabezado`

`Encabezado(id, texto)` · Un título. Salta de línea si no cabe, y un lector de pantalla lo anuncia con su nivel.

| Propiedad | Qué es | Valores | Al crearlo |
| --- | --- | --- | --- |
| `texto` | Lo que dice | Cadena | Su argumento |
| `nivel` | De `1`, el más grande, a `3` | Entero de 1 a 3 | `1` |

### `Imagen`

`Imagen(id, archivo)` · Una imagen PNG, JPEG, GIF, BMP, ICO o SVG, o un icono.

| Propiedad | Qué es | Valores | Al crearlo |
| --- | --- | --- | --- |
| `archivo` | La ruta de la imagen | Cadena. Sólo se escribe | Su argumento |
| `icono` | Nombre de un [icono](gui-appearance.md#6-iconos) | Cadena o `NULO` | `NULO` |
| `tamano_pixel` | Cuánto mide. Con `-1`, lo que mida la imagen | Entero desde -1 | `-1` |

| Acción | Qué hace |
| --- | --- |
| `LimpiarImagen(id)` | Quita la imagen o el icono |

- Poner un archivo quita el icono, y al revés. Con `icono` en `NULO` sólo se quita un icono.
- Si el archivo no se puede abrir se ve el icono `image-missing`, y eso da entonces `Obtener`.

### `AyudaEmergente`

`AyudaEmergente(id, destino, texto)` · El texto que sale al dejar el puntero sobre `destino`, que es cualquier componente que se ve o una
ventana.

| Propiedad | Qué es | Valores | Al crearlo |
| --- | --- | --- | --- |
| `destino` | Sobre qué sale | Identificador. Sólo se lee | Su argumento |
| `texto` | Lo que dice. Vacío, no sale | Cadena | Su argumento |
| `habilitado` | Si sale | Lógico | `VERDAD` |

Cada destino admite una, y dura lo mismo que él: no se retira, sólo se deshabilita. Una segunda es el error `CLRS_GUI_TARGET_CONFLICT`.

### `Insignia`

`Insignia(id, texto)` · Un distintivo, solo o en la esquina de un componente.

| Propiedad | Qué es | Valores | Al crearlo |
| --- | --- | --- | --- |
| `texto` | Lo que dice. Vacío, no se ve | Cadena | Su argumento |
| `posicion` | En qué esquina de arriba va | `"inicio"`, `"fin"` | `"fin"` |

**Acciones:** `Contener` y `Quitar`, con un solo componente dentro.

- Sin nada dentro va centrada, como una etiqueta. Con algo dentro reserva un margen para no taparlo, que se conserva cuando el texto queda
  vacío.
- Los clics llegan a lo que contiene: los eventos se conectan ahí. En la ventana se coloca la insignia, no lo que lleva dentro.

### `BarraProgreso`

`BarraProgreso(id)` · Cuánto falta para terminar algo.

| Propiedad | Qué es | Valores | Al crearlo |
| --- | --- | --- | --- |
| `orientacion` | Hacia dónde se extiende | `"horizontal"`, `"vertical"` | `"horizontal"` |
| `progreso` | Cuánto lleva | De 0 a 1 | `0` |
| `texto` | Lo que dice, si no es el porcentaje | Cadena o `NULO` | `NULO` |
| `mostrar_texto` | Si se ve el texto | Lógico | `FALSO` |
| `invertido` | Si crece al revés | Lógico | `FALSO` |
| `paso_pulso` | Cuánto avanza cada pulso | De 0 a 1 | `0.1` |

| Acción | Qué hace |
| --- | --- |
| `PulsarProgreso(id)` | Avanza un pulso, para cuando no se sabe cuánto falta |

### `Medidor`

`Medidor(id, minimo, maximo)` · El nivel de algo dentro de un rango, como la batería o el espacio en disco. Para saber cuánto falta está
`BarraProgreso`.

| Propiedad | Qué es | Valores | Al crearlo |
| --- | --- | --- | --- |
| `valor` | Su número | Número | `minimo` |
| `minimo` | El menor | Número | Su argumento |
| `maximo` | El mayor | Número | Su argumento |
| `bajo` | Hasta dónde llega la zona baja | Número o `NULO` | `NULO` |
| `alto` | Desde dónde empieza la alta | Número o `NULO` | `NULO` |
| `optimo` | Un valor de la zona buena | Número o `NULO` | `NULO` |
| `nivel` | Cómo está el valor | `"normal"`, `"atencion"`, `"critico"`. Sólo se lee | `"normal"` |
| `texto` | Lo que dice, si no es el porcentaje | Cadena o `NULO` | `NULO` |
| `mostrar_texto` | Si se ve el texto | Lógico | `FALSO` |
| `orientacion` | Hacia dónde se extiende. Uno vertical se llena de abajo arriba | `"horizontal"`, `"vertical"` | `"horizontal"` |

- `bajo` y `alto` dividen el rango en tres zonas, y la de `optimo` es la buena; sin `optimo`, la de en medio. En la buena, `nivel` es
  `"normal"`; en la de al lado, `"atencion"`, y en la del otro extremo, `"critico"`. Cada nivel tiene su color y su señal.
- Un valor igual a `bajo` o a `alto` está en la zona de en medio. Sin ninguno de los dos, siempre es `"normal"`; con uno solo, hay dos
  zonas.
- `minimo` es menor que `maximo`, y se cumple `minimo` ≤ `bajo` ≤ `alto` ≤ `maximo`. Si no, es un error y no cambia nada. Un `valor` que
  queda fuera al cambiar el rango pasa al extremo más cercano.

```clrs
Medidor("procesador", 0, 100)
Establecer("procesador", "bajo", 60)
Establecer("procesador", "alto", 85)
Establecer("procesador", "optimo", 0)
Establecer("procesador", "valor", 90)
escribir Obtener("procesador", "nivel")  // critico
```

### `IndicadorCarga`

`IndicadorCarga(id)` · Una rueda que gira mientras se espera. Empieza parada.

| Propiedad | Qué es | Valores | Al crearlo |
| --- | --- | --- | --- |
| `activo` | Si está girando | Lógico. Sólo se lee | `FALSO` |

| Acción | Qué hace |
| --- | --- |
| `Iniciar(id)` | Empieza a girar |
| `Parar(id)` | Se para |

### `BarraEstado`

`BarraEstado(id)` · Lo que pasa en la ventana, en su borde de abajo. Se añade al final de su `Caja` principal.

| Propiedad | Qué es | Valores | Al crearlo |
| --- | --- | --- | --- |
| `texto` | El mensaje, a la izquierda | Cadena | `""` |

**Acciones:** `Anexar`, `Preponer` y `Quitar`, sólo con `Etiqueta`, `BarraProgreso`, `IndicadorCarga`, `Medidor` y `Separador`, que van a la
derecha.

- Queda abajo aunque sobre sitio, sin tener que expandir nada. Si no cabe todo, primero se estrechan las barras y después se recorta el
  texto.
- Un lector de pantalla anuncia cada mensaje sin mover el teclado. Para un error que pide una respuesta está `DialogoAlerta`.
