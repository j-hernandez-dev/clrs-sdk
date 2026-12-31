# La biblioteca de ventanas `clrs.lib.gui`

La meta es docente: el estudiante elige el componente por su función, consulta o modifica sus propiedades y conecta su comportamiento.

| Documento | Qué dice |
| --- | --- |
| [Funciones y componentes](gui-api.md) | Qué admite cada uno: propiedades, acciones y eventos |
| [Selector de color, botón de menú, barra de estado y medidor](new-components.md) | Lo mismo de estos cuatro, con su diseño |
| [Apariencia](gui-appearance.md) | Temas, medidas y estados |
| [Las ventanas](windowing.md) | Cómo se abren, se dibujan y se prueban |

## 1. Reglas de la API

1. Un estado que se lee o se modifica es una **propiedad** (`Obtener`, `Establecer`).
2. Un aviso es un **evento** (`Conectar`); recibe una función, nunca su nombre como texto.
3. Cambiar la jerarquía, abrir algo que responde o dar una orden puntual es una **acción**.
4. Ningún constructor devuelve un objeto y todos tienen un número fijo de argumentos.

## 2. Componentes

Son 48:

| Para | Componentes |
| --- | --- |
| Ventanas y diálogos | `Ventana`, `VentanaAplicacion`, `Dialogo`, `DialogoAlerta`, `DialogoArchivo` |
| Botones | `Boton`, `Enlace`, `BotonAlternable`, `BotonMenu` |
| Escribir | `CampoEntrada`, `CampoContrasena`, `AreaTexto`, `CampoNumerico` |
| Elegir | `Casilla`, `BotonRadio`, `Interruptor`, `ListaDesplegable`, `CuadroCombinado`, `CuadroLista`, `Deslizador`, `SelectorFecha`, `SelectorHora`, `SelectorColor` |
| Menús y navegación | `Menu`, `BarraMenu`, `MenuContextual`, `Pestanas`, `MigasPan`, `BarraHerramientas`, `BarraDesplazamiento` |
| Organizar | `Caja`, `Cuadricula`, `ContenedorDesplazable`, `Grupo`, `Expandible`, `Acordeon`, `Separador` |
| Mostrar datos | `Tabla`, `ListaJerarquica` |
| Informar | `Etiqueta`, `Encabezado`, `Imagen`, `AyudaEmergente`, `BarraProgreso`, `IndicadorCarga`, `Insignia`, `BarraEstado`, `Medidor` |

## 3. Decisiones

1. Los controles numéricos rechazan un `valor` fuera de su intervalo: no lo recortan sin avisar.
2. `Colocar` rechaza columnas y filas negativas.
3. Un `Dialogo` oculto no mantiene vivo el programa, se cierra con su padre y puede ser padre de alertas y selectores de archivo.
4. `ListaJerarquica` recuerda las ramas internas abiertas al plegar la superior.
5. `MenuContextual` y `AyudaEmergente` duran lo mismo que su destino. No se retiran: sólo se deshabilitan con `habilitado`.

## 4. Relaciones entre componentes

| Relación | Quién la usa | Cambia el padre | Termina |
| --- | --- | --- | --- |
| Contener | contenedores y sus hijos visuales | sí | al quitar el hijo o cerrar el contenedor |
| Asociar | `BarraMenu` y sus `Menu` | sí | al quitar el menú o cerrar la barra |
| Anclar | `MenuContextual` y `AyudaEmergente` con su destino | no | al cerrar el destino |
| Depender | `Dialogo` de su ventana padre | no | al cerrar la ventana padre |
