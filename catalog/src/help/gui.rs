//! Las ayudas de `clrs.lib.gui`. Las propiedades y los eventos de cada componente salen de su tabla.

use super::{Entry, entry};
use crate::values::Kind;

const ID: &str = "Identificador único del componente dentro de la ejecución.";

pub(super) const ENTRIES: &[Entry] = &[
    entry("Ventana", "Crea una ventana general.").receiving(&[ID, "Título de la ventana."]),
    entry(
        "VentanaAplicacion",
        "Crea una ventana integrada con la aplicación de la ejecución.",
    )
    .receiving(&[ID, "Título de la ventana."]),
    entry("Etiqueta", "Crea una etiqueta de texto literal.")
        .receiving(&[ID, "Texto literal del componente."]),
    entry("CampoEntrada", "Crea un campo de texto de una línea.").receiving(&[ID]),
    entry(
        "CampoContrasena",
        "Crea un campo especializado para contraseñas.",
    )
    .receiving(&[ID]),
    entry("AreaTexto", "Crea un área de texto de varias líneas.").receiving(&[ID]),
    entry("Boton", "Crea un botón de acción.").receiving(&[ID, "Texto literal del componente."]),
    entry("Casilla", "Crea una casilla de selección.")
        .receiving(&[ID, "Texto literal del componente."]),
    entry(
        "BotonAlternable",
        "Crea un botón con estado activado o desactivado.",
    )
    .receiving(&[ID, "Texto literal del componente."]),
    entry("Enlace", "Crea un enlace que abre una dirección.").receiving(&[
        ID,
        "Dirección del enlace.",
        "Texto literal del componente.",
    ]),
    entry(
        "CampoNumerico",
        "Crea un campo numérico con rango e incremento.",
    )
    .receiving(&[
        ID,
        "Límite inferior.",
        "Límite superior.",
        "Incremento positivo; inicializa la propiedad paso.",
    ]),
    entry(
        "Deslizador",
        "Crea un deslizador numérico con orientación y rango.",
    )
    .receiving(&[
        ID,
        "Orientación del deslizador.",
        "Límite inferior.",
        "Límite superior.",
        "Incremento positivo; inicializa la propiedad paso.",
    ]),
    entry("BarraProgreso", "Crea una barra de progreso.").receiving(&[ID]),
    entry(
        "IndicadorCarga",
        "Crea un indicador de carga inicialmente detenido.",
    )
    .receiving(&[ID]),
    entry("ListaDesplegable", "Crea una lista desplegable de cadenas.")
        .receiving(&[ID, "Opciones de texto."]),
    entry(
        "SelectorFecha",
        "Crea un selector de fecha con valores [año, mes, día].",
    )
    .receiving(&[ID]),
    entry("Imagen", "Crea una imagen desde un archivo.")
        .receiving(&[ID, "Ruta del archivo de imagen."]),
    entry(
        "Caja",
        "Crea un contenedor que organiza sus hijos en una fila o columna.",
    )
    .receiving(&[ID, "Orientación de los hijos.", "Separación entre hijos."]),
    entry("Cuadricula", "Crea un contenedor de filas y columnas.").receiving(&[ID]),
    entry(
        "ContenedorDesplazable",
        "Crea un contenedor desplazable con un solo hijo principal.",
    )
    .receiving(&[ID]),
    entry(
        "CuadroLista",
        "Crea un cuadro de lista con componentes seleccionables.",
    )
    .receiving(&[ID]),
    entry("Tabla", "Crea una tabla de datos con encabezados.")
        .receiving(&[ID, "Títulos de las columnas."]),
    entry(
        "DialogoAlerta",
        "Crea un diálogo de alerta; no es un widget.",
    )
    .receiving(&[ID, "Mensaje principal del diálogo."]),
    entry(
        "DialogoArchivo",
        "Crea un selector de rutas locales; no es un widget.",
    )
    .receiving(&[ID]),
    entry(
        "BotonRadio",
        "Crea una opción de la que sólo puede haber una activa en su grupo.",
    )
    .receiving(&[
        ID,
        "Texto literal del componente.",
        "Nombre que comparten las opciones excluyentes; no es un componente.",
    ]),
    entry(
        "Interruptor",
        "Crea un interruptor para activar o desactivar una opción.",
    )
    .receiving(&[ID]),
    entry(
        "Grupo",
        "Crea un marco con título para reunir controles relacionados.",
    )
    .receiving(&[ID, "Título del componente."]),
    entry(
        "Expandible",
        "Crea una sección con título que se abre y se cierra.",
    )
    .receiving(&[ID, "Título del componente."]),
    entry(
        "Separador",
        "Crea una línea que separa partes de la interfaz.",
    )
    .receiving(&[ID, "Orientación de la línea."]),
    entry("Encabezado", "Crea un título para una parte del contenido.")
        .receiving(&[ID, "Texto literal del componente."]),
    entry(
        "AyudaEmergente",
        "Crea la ayuda que aparece al dejar el puntero sobre un componente.",
    )
    .receiving(&[
        ID,
        "Componente visual o ventana al que acompaña.",
        "Texto literal de la ayuda.",
    ]),
    entry(
        "Insignia",
        "Crea un distintivo corto, solo o en la esquina de un control.",
    )
    .receiving(&[ID, "Texto literal del componente."]),
    entry(
        "SelectorHora",
        "Crea un selector de hora con valores [hora, minuto] o [hora, minuto, \
         segundo].",
    )
    .receiving(&[ID]),
    entry(
        "CuadroCombinado",
        "Crea un campo de texto que además sugiere opciones de una lista.",
    )
    .receiving(&[ID, "Textos que se sugieren."]),
    entry(
        "Pestanas",
        "Crea un contenedor de páginas con pestañas; se ve una página a la vez.",
    )
    .receiving(&[ID]),
    entry(
        "Acordeon",
        "Crea una pila de secciones con título; como máximo hay una abierta.",
    )
    .receiving(&[ID]),
    entry(
        "Dialogo",
        "Crea una ventana de diálogo con contenido propio; no espera una respuesta.",
    )
    .receiving(&[
        ID,
        "Título de la ventana.",
        "Ventana de la que depende o NULO.",
    ]),
    entry(
        "Menu",
        "Crea un menú con una lista de opciones, que se muestra en una barra de menú.",
    )
    .receiving(&[
        ID,
        "Título del componente.",
        "Textos no vacíos de las opciones, en orden.",
    ]),
    entry(
        "BarraMenu",
        "Crea una barra con los títulos de varios menús.",
    )
    .receiving(&[ID]),
    entry(
        "MenuContextual",
        "Crea el menú que se abre con el botón derecho o con el teclado sobre un \
         componente.",
    )
    .receiving(&[
        ID,
        "Componente visual o ventana al que acompaña.",
        "Textos no vacíos de las opciones, en orden.",
    ]),
    entry(
        "MigasPan",
        "Crea una ruta de navegación; se puede volver a cualquier elemento anterior \
         al último.",
    )
    .receiving(&[ID, "Textos no vacíos, desde la raíz hasta el lugar actual."]),
    entry(
        "BarraHerramientas",
        "Crea una barra con botones, enlaces y separadores.",
    )
    .receiving(&[ID]),
    entry(
        "BarraDesplazamiento",
        "Crea una barra de desplazamiento que sólo maneja un número; no desplaza otro \
         componente.",
    )
    .receiving(&[ID, "Orientación de la barra."]),
    entry(
        "ListaJerarquica",
        "Crea una lista de elementos con ramas que se abren y se pliegan.",
    )
    .receiving(&[ID]),
    entry(
        "SelectorColor",
        "Crea un selector de color, con valores como \"#1F6CC9\".",
    )
    .receiving(&[ID]),
    entry("BotonMenu", "Crea un botón que abre una lista de acciones.").receiving(&[
        ID,
        "Texto literal del componente.",
        "Textos no vacíos de las opciones, en orden.",
    ]),
    entry(
        "BarraEstado",
        "Crea una barra para la parte inferior de una ventana, con un mensaje y \
         componentes que sólo informan.",
    )
    .receiving(&[ID]),
    entry(
        "Medidor",
        "Crea un medidor, que muestra una magnitud dentro de un rango.",
    )
    .receiving(&[ID, "Límite inferior.", "Límite superior."]),
    entry(
        "Establecer",
        "Modifica una propiedad pública del componente.",
    )
    .receiving(&[
        "Identificador de un componente de esta ejecución.",
        "Nombre público de una propiedad catalogada.",
        "Valor compatible con la propiedad.",
    ]),
    entry(
        "Obtener",
        "Consulta una propiedad pública; devuelve el tipo declarado por esa \
         propiedad.",
    )
    .receiving(&[
        "Identificador de un componente de esta ejecución.",
        "Nombre público de una propiedad catalogada.",
    ]),
    entry(
        "Conectar",
        "Conecta una función CLRS a un evento. El callback recibe primero el \
         identificador del componente.",
    )
    .receiving(&[
        "Identificador de un componente de esta ejecución.",
        "Nombre público de un evento catalogado.",
        "Identificador de función CLRS resuelto; no una cadena.",
    ]),
    entry(
        "Mostrar",
        "Muestra un widget; presenta las ventanas de nivel superior.",
    )
    .receiving(&["Componente que admite esta acción."]),
    entry("Ocultar", "Oculta un widget.").receiving(&["Componente que admite esta acción."]),
    entry("Enfocar", "Intenta enfocar el widget.")
        .receiving(&["Componente que admite esta acción."]),
    entry(
        "Contener",
        "Establece el único hijo principal de un contenedor vacío.",
    )
    .receiving(&[
        "Componente que admite esta acción.",
        "Hijo widget de la misma sesión.",
    ]),
    entry(
        "Quitar",
        "Retira un hijo que pertenece al contenedor indicado.",
    )
    .receiving(&[
        "Componente que admite esta acción.",
        "Hijo de la misma sesión: un widget, o un menú si el contenedor es una barra \
         de menú. Una barra de herramientas sólo admite botones, enlaces y \
         separadores, y una de estado, componentes que sólo informan.",
    ]),
    entry("Anexar", "Agrega un componente al final del contenedor.").receiving(&[
        "Componente que admite esta acción.",
        "Hijo de la misma sesión: un widget, o un menú si el contenedor es una barra \
         de menú. Una barra de herramientas sólo admite botones, enlaces y \
         separadores, y una de estado, componentes que sólo informan.",
    ]),
    entry(
        "Preponer",
        "Agrega un componente al principio del contenedor.",
    )
    .receiving(&[
        "Componente que admite esta acción.",
        "Hijo de la misma sesión: un widget, o un menú si el contenedor es una barra \
         de menú. Una barra de herramientas sólo admite botones, enlaces y \
         separadores, y una de estado, componentes que sólo informan.",
    ]),
    entry("Colocar", "Coloca un componente en una cuadrícula.").receiving(&[
        "Componente que admite esta acción.",
        "Hijo widget de la misma sesión.",
        "Columna de inicio, desde 0.",
        "Fila de inicio, desde 0.",
        "Cantidad de columnas ocupadas.",
        "Cantidad de filas ocupadas.",
    ]),
    entry(
        "AgregarSeccion",
        "Agrega al final una sección con su título y su contenido.",
    )
    .receiving(&[
        "Componente que admite esta acción.",
        "Título no vacío de la sección.",
        "Componente visual sin padre que se muestra en la sección.",
    ]),
    entry(
        "Cerrar",
        "Solicita el cierre de una ventana respetando su evento cerrar.",
    )
    .receiving(&["Componente que admite esta acción."]),
    entry("Maximizar", "Maximiza una ventana.").receiving(&["Componente que admite esta acción."]),
    entry("Minimizar", "Minimiza una ventana.").receiving(&["Componente que admite esta acción."]),
    entry(
        "PantallaCompleta",
        "Solicita pantalla completa para una ventana.",
    )
    .receiving(&["Componente que admite esta acción."]),
    entry("Restaurar", "Restaura una ventana según su estado actual.")
        .receiving(&["Componente que admite esta acción."]),
    entry(
        "PulsarProgreso",
        "Avanza el pulso de una barra de progreso indeterminada.",
    )
    .receiving(&["Componente que admite esta acción."]),
    entry("Iniciar", "Inicia el indicador de carga.")
        .receiving(&["Componente que admite esta acción."]),
    entry("Parar", "Detiene el indicador de carga.")
        .receiving(&["Componente que admite esta acción."]),
    entry("MarcarDia", "Marca un día del calendario.").receiving(&[
        "Componente que admite esta acción.",
        "Día entre 1 y 31 del mes actual.",
    ]),
    entry("DesmarcarDia", "Retira la marca de un día del calendario.").receiving(&[
        "Componente que admite esta acción.",
        "Día entre 1 y 31 del mes actual.",
    ]),
    entry("LimpiarMarcas", "Retira todas las marcas del calendario.")
        .receiving(&["Componente que admite esta acción."]),
    entry("LimpiarImagen", "Limpia la fuente de una imagen.")
        .receiving(&["Componente que admite esta acción."]),
    entry("AnexarFila", "Agrega una fila a la tabla.").receiving(&[
        "Componente que admite esta acción.",
        "Una celda por columna.",
    ]),
    entry("QuitarFila", "Retira una fila de la tabla.").receiving(&[
        "Componente que admite esta acción.",
        "Índice de una fila existente.",
    ]),
    entry("LimpiarFilas", "Retira todas las filas de la tabla.")
        .receiving(&["Componente que admite esta acción."]),
    entry("MostrarAlerta", "Muestra una alerta sin esperar respuesta.").receiving(&[
        "Componente que admite esta acción.",
        "Ventana padre de la sesión o NULO.",
    ]),
    entry(
        "ElegirAlerta",
        "Espera la elección de un botón de alerta. Devuelve su índice o -1 al \
         cancelar sin botón de cancelación.",
    )
    .receiving(&[
        "Componente que admite esta acción.",
        "Ventana padre de la sesión o NULO.",
    ]),
    entry(
        "ElegirArchivo",
        "Selecciona una ruta local sin leer el archivo. Devuelve Cadena o NULO al \
         cancelar.",
    )
    .receiving(&[
        "Componente que admite esta acción.",
        "Ventana padre de la sesión o NULO.",
    ])
    .returning(&[Kind::Text, Kind::Null]),
    entry(
        "ElegirArchivos",
        "Selecciona rutas locales sin leer archivos. Devuelve un arreglo de cadenas; \
         vacío al cancelar.",
    )
    .receiving(&[
        "Componente que admite esta acción.",
        "Ventana padre de la sesión o NULO.",
    ]),
    entry(
        "GuardarArchivo",
        "Selecciona un destino sin crear ni escribir el archivo. Devuelve Cadena o \
         NULO al cancelar.",
    )
    .receiving(&[
        "Componente que admite esta acción.",
        "Ventana padre de la sesión o NULO.",
    ])
    .returning(&[Kind::Text, Kind::Null]),
    entry(
        "ElegirCarpeta",
        "Selecciona una carpeta local. Devuelve Cadena o NULO al cancelar.",
    )
    .receiving(&[
        "Componente que admite esta acción.",
        "Ventana padre de la sesión o NULO.",
    ])
    .returning(&[Kind::Text, Kind::Null]),
    entry(
        "ElegirCarpetas",
        "Selecciona carpetas locales. Devuelve un arreglo de cadenas; vacío al \
         cancelar.",
    )
    .receiving(&[
        "Componente que admite esta acción.",
        "Ventana padre de la sesión o NULO.",
    ]),
    entry(
        "EstablecerTema",
        "Elige los colores de las ventanas: los del sistema, los claros o los \
         oscuros.",
    )
    .receiving(&["Vale para todas las ventanas del programa."]),
    entry(
        "ObtenerTema",
        "Consulta el tema que se eligió: \"sistema\", \"claro\" u \"oscuro\". Al empezar es \"sistema\".",
    ),
    entry(
        "EstablecerIconoAplicacion",
        "Elige el icono del programa: el de sus ventanas, el de la barra de tareas y el del ejecutable que crea `clrs \
         exportar`. La imagen puede ser PNG, JPEG, GIF, BMP, ICO o SVG, de cualquier tamaño: se ajusta sola. Si no se \
         puede usar, queda el icono de CLRS.\n\nEjemplo: `EstablecerIconoAplicacion(\"logo.png\")`.",
    )
    .receiving(&["Ruta de la imagen, o NULO para volver al icono de CLRS."]),
    entry(
        "ObtenerIconoAplicacion",
        "Consulta la imagen que se eligió como icono. Da `NULO` si el programa tiene el de CLRS, también cuando la \
         imagen no se pudo usar.",
    )
    .returning(&[Kind::Text, Kind::Null]),
];
