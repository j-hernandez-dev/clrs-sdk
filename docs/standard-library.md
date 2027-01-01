# La biblioteca estándar `clrs.lib.std`

Las funciones que casi todo programa necesita: arreglos, matemáticas, archivos, cadenas, tipos y errores. Son 106.

```clrs-es
incluir "clrs.lib.std"

EsPar(n)
    retornar n % 2 == 0

numeros = [5, 2, 8, 3]
escribir Ordenar(Filtrar(numeros, EsPar))  // [2, 8]
```

## 1. Decisiones

| N.º | Decisión |
| ---: | --- |
| 1 | Una función está aquí si aporta algo que el lenguaje no hace ya. No hay una para sumar textos, porque está `+`, ni para el primer elemento, porque está `A[0]`. |
| 2 | Las que reciben una función la reciben por su nombre, sin paréntesis: `Mapear(A, Doble)`. No hay funciones sin nombre. |
| 3 | Donde una función nueva pide una condición, sólo sirven `VERDAD` y `FALSO`. Con otro valor hay un error, porque casi siempre es que falta un `retornar` ([sección 2](#las-que-reciben-una-función)). |
| 4 | Ninguna función sustituye un archivo sin decirlo en su nombre. `MoverArchivo` y `CopiarArchivo` fallan si el destino ya existe. |
| 5 | Una fecha es un texto como `2026-12-31 14:50:24`: se lee bien y se compara con `<`. |
| 6 | Un error se atrapa con una función, `Intentar`, y no con una instrucción. Así el lenguaje no cambia. |
| 7 | Los errores no tienen clases. Se distinguen por su mensaje. |
| 8 | `TipoDe` da nombres en minúsculas y sin acentos, como las demás palabras que un programa compara: `"horizontal"`, `"oscuro"`. |

## 2. Reglas para todas

- **Argumentos.** Se dan todos. Si el primero no es de la clase que la función necesita, el error dice cuál esperaba y cuál recibió. De
  los demás se comprueban las cantidades, las rutas, las funciones y las condiciones. Las de matemáticas convierten lo que reciben, como
  `ANumero`, y donde se pide un texto para buscar o reemplazar, otro valor cuenta como lo muestra `escribir`.
- **Cantidades y anchos.** Son enteros desde cero. Con otro número hay un error; no se redondea.
- **Posiciones.** Empiezan en cero. Las que buscan dan `-1` si no encuentran nada. En `Eliminar`, `Insertar` y `Subcadena`, una negativa
  cuenta desde el final y una que se pasa se queda en el borde.
- **Posiciones sin valor.** Cuentan como `NULO`.
- **Caracteres.** `Longitud` y las posiciones de una cadena cuentan unidades de UTF-16: una letra es una, también con acento, y un emoji
  suele ser dos.
- **Arreglos.** `Agregar`, `Eliminar`, `Insertar`, `Ordenar`, `Invertir` y `Rellenar` cambian el que reciben y devuelven el mismo.
  `Copiar`, `Mapear` y `Filtrar` dan otro y no tocan el original.
- **Cadenas.** Nunca cambian: la función da otra.
- **Comparar valores.** `IndiceDe`, `UltimoIndiceDe` y `Contiene` comparan como `==`: dos arreglos son iguales si son el
  mismo. Sólo `Contiene` encuentra además `NaN`.
- **Nombres libres.** Un programa puede declarar una función con el nombre de una de éstas y usa la suya ([cómo](language.md#inclusión-de-bibliotecas)).

### Las que reciben una función

`Mapear`, `Filtrar`, `Reducir`, `Alguno`, `Todos`, `IndiceSi` e `Intentar`.

- **Cuál sirve.** Una del programa, de un archivo incluido o de una biblioteca: `Mapear(A, Absoluto)`. Un método no, porque necesita saber de
  qué estructura es.
- **Cuántos argumentos recibe.** Uno, el elemento; en `Reducir`, dos: lo acumulado y el elemento. Si la función tiene otra cantidad de
  parámetros, hay un error antes de llamarla, también con un arreglo vacío. Si se sabe cuál es, ya lo marca el editor. `Intentar` le da los de
  su arreglo.
- **En qué orden.** Del primer elemento al último. `Alguno`, `Todos` e `IndiceSi` se detienen en cuanto saben la respuesta.
- **Si la función cambia el arreglo** mientras se recorre, se siguen visitando las posiciones que había al empezar, con lo que tengan en
  ese momento. Las que ya no existen cuentan como `NULO`.
- **Lo que debe devolver.** En `Filtrar`, `Alguno`, `Todos` e `IndiceSi`, `VERDAD` o `FALSO`. Si no, el error dice qué devolvió y con qué
  elemento: `«EsPar» devolvió NULO con el elemento de la posición 0, y se necesita VERDAD o FALSO.`
- **Si falla,** el error es el suyo y señala su línea. Al depurar se puede entrar en ella. También puede esperar a una persona, como con
  `ElegirArchivo`: el recorrido sigue después donde estaba.
- **Bloques con propiedad.** No se guardan en un arreglo, así que `Mapear` no los admite como resultado, ni `Reducir` como acumulado. El
  error es [el mismo de siempre](memory-library.md#1-decisiones).

### Cómo se lee el costo

Es el trabajo de la función al ejecutarse, y es lo que usa el analizador de complejidad de CLRS Kit. `n` es la longitud del primer argumento, y
`f`, lo que cuesta la función recibida cada vez. «De 1 a n» quiere decir que puede terminar antes.

- **Las de cadenas** cuentan los caracteres que leen y los que escriben.
- **Las de arreglos** cuentan elementos, midan lo que midan: `Unir` cuesta lo mismo con letras que con frases.
- **Cambiar un valor de clase cuenta 1,** como escribirlo o compararlo: `ANumero`, `ACadena`, `escribir`, `==`. También con un arreglo.
- **Ninguna tarda más de lo que dice su costo.** Se comprueba midiendo cada una con un argumento mucho mayor.

## 3. Arreglos

| Función | Qué hace | Costo |
| --- | --- | --- |
| `Longitud(estructura)` | Cuántos elementos tiene un arreglo, o cuántas unidades una cadena | 1 |
| `Agregar(arreglo, valor)` | Lo añade al final | 1 |
| `Insertar(arreglo, indice, valor)` | Lo pone en esa posición y mueve los siguientes | Los que mueve |
| `Eliminar(arreglo, indice)` | Quita el de esa posición y mueve los siguientes. Devuelve el arreglo | Los que mueve |
| `Copiar(arreglo)` | Una copia independiente, también de los arreglos de dentro | Los elementos de todos los niveles |
| `Invertir(arreglo)` | Pone los elementos al revés | n |
| `Ordenar(arreglo)` | De menor a mayor: los números por su valor y lo demás por orden alfabético en español. Las posiciones sin valor, al final | De n a n log n |
| `Unir(arreglo, separador)` | Una cadena con todos los elementos | n |
| `IndiceDe(arreglo, valor)` | Dónde está por primera vez, también un texto dentro de otro | De 1 a n |
| `Contiene(arreglo, valor)` | Si está, también un texto dentro de otro | De 1 a n |
| `UltimoIndiceDe(arreglo, valor)` | Dónde está por última vez. Empieza por el final | De 1 a n |
| `Ultimo(arreglo)` | El último elemento, o `NULO` si está vacío | 1 |
| `ExtraerUltimo(arreglo)` | Quita el último y lo devuelve. Si está vacío, da `NULO` | 1 |
| `Rellenar(arreglo, valor, cantidad)` | Pone el valor en las primeras posiciones | cantidad |
| `BuscarBinario(arreglo, valor)` | Dónde está en un arreglo ordenado | log n |
| `Mapear(arreglo, funcion)` | Un arreglo con lo que devuelve la función para cada elemento | n · f |
| `Filtrar(arreglo, funcion)` | Un arreglo con los elementos para los que da `VERDAD` | n · f |
| `Reducir(arreglo, funcion, inicial)` | Un solo valor, acumulando los elementos | n · f |
| `Alguno(arreglo, funcion)` | Si da `VERDAD` con alguno. Vacío: `FALSO` | De f a n · f |
| `Todos(arreglo, funcion)` | Si da `VERDAD` con todos. Vacío: `VERDAD` | De f a n · f |
| `IndiceSi(arreglo, funcion)` | La posición del primero con el que da `VERDAD` | De f a n · f |

`Longitud`, `Copiar`, `IndiceDe`, `UltimoIndiceDe` y `Contiene` admiten también una cadena.

**`Rellenar`** crea arreglos y también los reinicia. Usa el mismo orden de argumentos que [`RellenarMemoria`](memory-library.md):

```clrs-es
tabla = Rellenar([], 0, n)                  // n ceros
Rellenar(tabla, -1, Longitud(tabla))        // todos a -1
matriz = Rellenar([], Rellenar([], 0, m), n)  // n filas de m ceros
```

- Si el arreglo es más corto, crece. Si es más largo, el resto no cambia.
- Si el valor es un arreglo, **cada posición recibe su propia copia**. Si todas tuvieran el mismo, cambiar una fila de la matriz cambiaría
  todas. Entonces cuesta además lo que copia.

**`BuscarBinario`** supone que el arreglo está como lo deja `Ordenar`, y no lo comprueba, porque eso costaría más que buscar.

- Si el valor se repite, da la posición del primero.
- Un arreglo de números y cadenas mezclados no tiene un orden con el que buscar: al encontrar los dos, hay un error. También si se busca
  un número entre cadenas, o al revés.

**`Reducir`** llama a `funcion(acumulado, elemento)`. Con un arreglo vacío da `inicial`:

```clrs-es
Sumar(a, b)
    retornar a + b

total = Reducir([3, 5, 2], Sumar, 0)  // 10
```

## 4. Matemáticas

Todas cuestan 1. Los ángulos van en radianes. Fuera de su dominio dan `NaN`, y no un error: `RaizCuadrada(-1)`. Dan la misma última cifra en
cualquier equipo.

| Función | Qué hace |
| --- | --- |
| `Absoluto(numero)`, `Minimo(a, b)`, `Maximo(a, b)` | Sin signo, el menor y el mayor |
| `Redondear(numero)` | El entero más cercano. Justo en medio, sube: `2.5` da `3` y `-2.5` da `-2` |
| `Piso(numero)` | El entero de abajo |
| `Techo(numero)` | El entero de arriba: `Techo(2.1)` es `3` y `Techo(-2.1)`, `-2` |
| `Truncar(numero)` | Quita los decimales: `Truncar(-2.7)` es `-2`, y `Piso(-2.7)`, `-3` |
| `RaizCuadrada(numero)`, `RaizCubica(numero)` | Las raíces. Para una potencia está `^` |
| `Exponencial(numero)`, `LogaritmoN(numero)`, `Logaritmo10(numero)`, `Logaritmo2(numero)` | `e` elevado al número y los logaritmos |
| `Seno(radianes)`, `Coseno(radianes)`, `Tangente(radianes)` | Las trigonométricas |
| `Arcoseno(numero)`, `Arcocoseno(numero)` | Sus inversas, de `-1` a `1` |
| `Arcotangente(numero)` | La inversa de la tangente, entre `-PI() / 2` y `PI() / 2` |
| `Arcotangente2(y, x)` | El ángulo del punto `(x, y)`, entre `-PI()` y `PI()`. A diferencia de `Arcotangente(y / x)`, distingue los cuatro cuadrantes y admite `x = 0` |
| `SenoHiperbolico(numero)`, `CosenoHiperbolico(numero)`, `TangenteHiperbolica(numero)` | Las hiperbólicas |
| `ArcosenoHiperbolico(numero)`, `ArcocosenoHiperbolico(numero)`, `ArcotangenteHiperbolica(numero)` | Sus inversas: la segunda, desde `1`; la tercera, entre `-1` y `1`, y en ellos da `-Infinity` e `Infinity` |
| `ARadianes(grados)`, `AGrados(radianes)` | Cambian la unidad de un ángulo |
| `PI()`, `E()` | Las constantes |
| `Aleatorio(minimo, maximo)` | Un número con decimales, desde el mínimo y sin llegar al máximo. Un dado es `Piso(Aleatorio(1, 7))` |

## 5. Archivos

Una función recibe la ruta, y abre y cierra el archivo ella sola. Una ruta relativa parte de la carpeta desde donde se ejecuta el
programa. El texto se guarda en UTF-8.

| Función | Qué hace | Costo |
| --- | --- | --- |
| `LeerArchivo(ruta)` | Todo su texto. Si no existe, `""` | Lo que mida el archivo |
| `AnexarTexto(ruta, contenido)` | Añade al final. Si no existe, lo crea | Longitud del contenido |
| `SobrescribirArchivo(ruta, contenido)` | Sustituye todo lo que tenía. Si no existe, lo crea | Longitud del contenido |
| `CrearArchivo(ruta)` | Lo crea vacío. Si existe, lo vacía | 1 |
| `EliminarArchivo(ruta)` | Lo borra. Si no existe, no hace nada | 1 |
| `ExisteArchivo(ruta)` | Si existe y es un archivo, no una carpeta | 1 |
| `PesoArchivo(ruta)` | Cuántos bytes ocupa. Si no existe, `0` | 1 |
| `UltimaModificacion(ruta)` | Cuándo se cambió, como `"2026-12-31 14:50:24"`. Si no existe, `NULO` | 1 |
| `MoverArchivo(origen, destino)` | Lo cambia de lugar o de nombre | Lo que mida el archivo |
| `CopiarArchivo(origen, destino)` | Crea otro igual | Lo que mida el archivo |
| `LeerBytes(ruta)` | Un arreglo con sus bytes, de `0` a `255`. Si no existe, `[]` | Lo que mida el archivo |
| `EscribirBytes(ruta, bytes)` | Sustituye todo lo que tenía por esos bytes. Si no existe, lo crea | Longitud del arreglo |

- **`contenido`** puede ser cualquier valor: se guarda como lo muestra `escribir`. El salto de línea se pone aparte, con `"\n"`.
- **`MoverArchivo` y `CopiarArchivo`** fallan si el origen no existe, si es una carpeta o si el destino ya existe:
  `Ya existe «copia.txt». Bórralo antes con «EliminarArchivo» o elige otro nombre.` El destino es la ruta del archivo nuevo, no la de una
  carpeta. `MoverArchivo` también sirve para cambiar sólo las mayúsculas de un nombre, y para llevar el archivo a otro disco.
- **La hora de una copia** es la del momento en que se hizo. Un archivo que se mueve conserva la suya. Los dos conservan los permisos.
- **`UltimaModificacion`** usa la hora del equipo. Dos fechas se comparan con `<`, y sus partes se sacan con `Dividir`.
- **`EscribirBytes`** revisa todo el arreglo antes de tocar el archivo. Si algo no es un entero de `0` a `255`, el error dice su posición y el
  archivo queda como estaba.

## 6. Cadenas

| Función | Qué hace | Costo |
| --- | --- | --- |
| `CaracterEn(cadena, posicion)` | El carácter de esa posición, o `""` si no hay | 1 |
| `Subcadena(cadena, inicio, fin)` | Desde `inicio` y sin llegar a `fin`. También da una parte de un arreglo | Lo que devuelve |
| `AMayusculas(cadena)`, `AMinusculas(cadena)` | Cambia las letras | n |
| `Recortar(cadena)` | Sin los espacios ni los saltos de línea de los dos lados | n |
| `RecortarInicio(cadena)`, `RecortarFin(cadena)` | Lo mismo, de un solo lado | n |
| `Reemplazar(cadena, viejo, nuevo)` | Cambia todas las apariciones | n, y lo que escribe |
| `ReemplazarPrimero(cadena, viejo, nuevo)` | Cambia sólo la primera. Si no está, da la misma cadena | n, y lo que escribe |
| `Dividir(cadena, separador)` | Un arreglo con las partes. Con `""`, los caracteres | n |
| `Lineas(cadena)` | Un arreglo con sus líneas | n |
| `EsVacia(cadena)` | Si no tiene nada. También admite un arreglo | 1 |
| `EmpiezaCon(cadena, texto)`, `TerminaCon(cadena, texto)` | Si empieza o termina así | De 1 a la longitud del texto |
| `Comparar(a, b)` | `-1` si `a` va antes, `1` si va después y `0` si van juntas | Longitud de las dos |
| `Repetir(cadena, veces)` | La cadena, varias veces seguidas. Con `0`, `""` | Lo que devuelve |
| `RellenarInicio(cadena, ancho, relleno)`, `RellenarFin(cadena, ancho, relleno)` | Añade el relleno hasta llegar al ancho | Lo que devuelve |
| `Formatear(numero, decimales)` | El número con esa cantidad de decimales | 1 |

**`Comparar`** usa el orden alfabético, el mismo que `Ordenar`. Los operadores `<` y `>` comparan el código de cada letra, así que
`"árbol" < "zorro"` es `FALSO`, y `Comparar("árbol", "zorro")` da `-1`.

- Las letras cuentan más que los acentos, y éstos, más que las mayúsculas: `casa`, `Casa`, `cása`. La `ñ` va entre la `n` y la `o`.
- Sólo admite cadenas. Dos números ya se comparan bien con `<`.

**`Lineas`** separa por `\n` y por `\r\n`, que es como termina cada línea en Windows. `Dividir(texto, "\n")` dejaría ahí un `\r` al final de
cada una. El salto con el que acaba el último renglón no añade otro vacío, y `Lineas("")` es `[]`.

**`RellenarInicio` y `RellenarFin`** alinean columnas:

```clrs-es
escribir RellenarInicio("7", 3, "0")      // 007
escribir RellenarFin("Pan", 8, ".")       // Pan.....
```

- Si la cadena ya mide el ancho o más, no cambia: nunca se corta.
- El relleno puede tener varios caracteres, y se corta para que el resultado mida lo justo. No puede ser `""`.
- Un número se convierte antes, con `ACadena`.

**`Formatear`** redondea como `Redondear` y completa con ceros: `Formatear(2.5, 2)` es `"2.50"`.

- Da una cadena, para mostrarla. `Redondear(x * 100) / 100` da un número, y no conserva los ceros.
- Admite de `0` a `100` decimales, y nunca usa notación científica.
- Cuenta el valor guardado, no el escrito: `1.005` se guarda como un número algo menor, y `Formatear(1.005, 2)` es `"1.00"`.

## 7. Tipos

| Función | Qué hace | Costo |
| --- | --- | --- |
| `TipoDe(valor)` | `"numero"`, `"cadena"`, `"logico"`, `"nulo"`, `"arreglo"`, `"funcion"` o `"puntero"` | 1 |
| `EsNumero(valor)`, `EsCadena(valor)`, `EsLogico(valor)`, `EsArreglo(valor)` | Si es de esa clase | 1 |
| `EsEntero(valor)` | Si es un número sin decimales. `3.0` lo es, y `"3"` no | 1 |
| `EsFinito(valor)` | Si es un número y no es `Infinity`, `-Infinity` ni `NaN` | 1 |
| `EsCadenaNumerica(cadena)` | Si se puede leer como un número | n |
| `ANumero(valor)` | Lo convierte. Si no se puede, `NaN` | 1 |
| `ACadena(valor)` | Como lo muestra `escribir` | 1 |
| `ALogico(valor)` | `FALSO` con `FALSO`, `0`, `""`, `NULO` y `NaN`; con lo demás, `VERDAD` | 1 |
| `CodigoDeCaracter(caracter)` | Su número en Unicode: el de `"A"` es `65` | 1 |
| `CaracterDeCodigo(codigo)` | El carácter con ese número, de `0` a `1114111` | 1 |
| `ACadenaEnBase(numero, base)` | Un entero escrito en esa base, de `2` a `36`: `ACadenaEnBase(5, 2)` es `"101"` | 1 |
| `LeerEnteroEnBase(texto, base)` | El entero escrito en esa base, de `2` a `36` | n |
| `CodificarUTF8(cadena)` | Un arreglo con los bytes que ocupa | n |
| `DecodificarUTF8(bytes)` | La cadena que forman esos bytes | n |

- **`CodigoDeCaracter`** necesita un solo carácter. Con una cadena vacía o con varios hay un error. Un emoji cuenta como uno, aunque
  `Longitud` diga dos.
- **`ACadenaEnBase`** usa mayúsculas y no pone `0x`: `ACadenaEnBase(255, 16)` es `"FF"`. Un número negativo lleva su signo, y uno con
  decimales es un error. Para completar con ceros está `RellenarInicio(ACadenaEnBase(n, 2), 8, "0")`.
- **`LeerEnteroEnBase`** hace lo contrario. Admite mayúsculas y minúsculas, un signo y espacios a los lados, como `ANumero`. Si algo no es una cifra de esa base,
  o no hay ninguna, da `NaN`. `LeerEnteroEnBase("1011", 2)` es `11`.
- **`DecodificarUTF8`** sustituye por `�` lo que no forma un carácter, igual que `LeerArchivo`. Un elemento que no es un entero de `0` a `255` es
  un error.

## 8. Errores

| Función | Qué hace | Costo |
| --- | --- | --- |
| `LanzarError(mensaje)` | Produce un error con ese mensaje | 1 |
| `Asegurar(condicion, mensaje)` | Produce un error si la condición es `FALSO` | 1 |
| `Intentar(funcion, argumentos)` | Llama a la función y da lo que devuelve. Si falla, da `NULO` y el programa sigue | Lo que cueste la función |
| `ObtenerError()` | El mensaje del último `Intentar`, o `NULO` si no falló | 1 |
| `TerminarPrograma(codigo)` | Termina el programa en ese momento | 1 |
| `EscribirError(mensaje)` | Escribe una línea en la salida de errores. No detiene nada | 1 |

```clrs-es
Retirar(saldo, monto)
    Asegurar(monto > 0, "El monto debe ser positivo")
    si monto > saldo
        LanzarError("Saldo insuficiente")
    retornar saldo - monto

nuevo = Intentar(Retirar, [100, 500])
si ObtenerError() != NULO
    escribir "No se pudo: " + ObtenerError()
```

### `Intentar`

- **Qué atrapa.** Cualquier error de la función o de las que ella llama: el de `LanzarError`, el de `Asegurar`, un índice que no es válido o
  una recursión que no termina.
- **Qué no atrapa.** Que se acabe la memoria, `TerminarPrograma`, ni una afirmación de [`clrs.lib.tst`](testing-library.md) que no se cumple.
- **Lo que la función ya cambió se queda así.** Un arreglo a medio ordenar sigue a medio ordenar.
- **La memoria no se pierde.** Un bloque con propiedad que tenía la función se libera, y sus préstamos terminan. Uno manual que no llegó a
  liberar sigue reservado, y al final se avisa.
- **No cuesta más por los bloques que tenga el programa.** Sólo con alguno compartido o prestado en ese momento hay que recorrer los
  bloques y las llamadas en marcha.
- **Los argumentos** van en un arreglo, uno por parámetro, o `[]` si no recibe ninguno. Si no coinciden, el error es de quien llamó a `Intentar`
  y no se atrapa. Es la misma forma de `AfirmarError`.
- **Uno dentro de otro.** El error lo atrapa el más cercano. Para pasarlo al de fuera se lanza otra vez:
  `LanzarError("No se cobró: " + ObtenerError())`.

### `ObtenerError`

- Guarda sólo el último: cada `Intentar` lo cambia al terminar, también si todo salió bien. Por eso se consulta justo después.
- En un programa con ventanas, la respuesta a cada evento tiene el suyo: lo que falla en una no cambia lo que ve el resto del programa.
- Da el mensaje, sin la línea. `NULO` puede ser el resultado normal de una función, así que se pregunta por el error y no por el resultado.

### `Asegurar`

- Sirve para lo que siempre debe cumplirse: lo que una función espera recibir o la invariante de un ciclo.
- También funciona en un programa exportado. `AfirmarVerdadero` es para las pruebas.
- El mensaje se calcula aunque la condición se cumpla.

### `TerminarPrograma`

- El código es un entero de `0` a `255`, y lo recibe quien ejecutó el programa: `0` dice que todo salió bien. Un error sin atrapar termina
  con `1`.
- Termina todo, también desde un archivo incluido o desde la respuesta a un evento. Las ventanas se cierran sin preguntar, y no se avisa de la
  memoria sin liberar.
- La terminal muestra «Correcto» con `0` y, con otro, el código.
- Dentro de una prueba, sólo esa prueba termina, con un error que lo explica.

### `EscribirError`

- Muestra el valor como `escribir`. Sirve para separar los avisos del resultado, por ejemplo al guardar la salida de un programa en un
  archivo.
- En una prueba no forma parte de `ObtenerSalida`, pero se ve en sus resultados.

## 9. Fuera del alcance

- Abrir un archivo y recorrerlo por partes, y trabajar con carpetas.
- Fechas y horas, salvo la de `UltimaModificacion`.
- Buscar con expresiones regulares.
- Clases de error, su causa y una instrucción para atraparlos.
