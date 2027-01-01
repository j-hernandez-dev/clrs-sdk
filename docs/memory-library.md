# La biblioteca de memoria `clrs.lib.mem`

Un programa que incluye esta biblioteca reserva, usa y libera memoria como en C, y puede hacerlo también con las reglas de propiedad y
préstamo de Rust. La meta es que un error de memoria **se entienda**: el programa se detiene, dice qué pasó y en qué líneas se reservó y
se liberó el bloque.

```clrs-es
incluir "clrs.lib.mem"

Nodo
    clave: Entero32
    siguiente: Puntero

Principal()
    x = Reservar(Nodo)
    x.clave = 10
    x.siguiente = NULO
    escribir x.clave
    Liberar(x)
```

Por dentro es un **asignador de memoria dinámica con comprobación en tiempo de ejecución**:
[qué es y cómo funciona](#11-qué-es-y-cómo-funciona).

El simulador de la computadora será otro módulo. Éste sólo deja preparado lo que aquél necesitará
([sección 12](#12-qué-queda-preparado-para-el-visor)).

## 1. Decisiones

| N.º | Decisión |
| ---: | --- |
| 1 | Es un asignador de verdad: reparte direcciones y guarda bytes, y no envuelve los objetos de otro lenguaje. |
| 2 | En esta memoria sólo viven los bloques reservados. Las variables y los arreglos normales no cambian. |
| 3 | `*p` lee y escribe donde apunta `p`. No hay `&`: la dirección la da `Direccion(datos[0])`. |
| 4 | Una estructura se escribe con su nombre y sus campos con tipo, sin palabra reservada. |
| 5 | `*`, las estructuras, el punto y los tipos sólo existen con `incluir "clrs.lib.mem"`. |
| 6 | Un valor que no cabe en su tipo es un error, no se recorta. |
| 7 | La memoria manual y la propiedad conviven en un programa, pero cada bloque es de una sola clase. Uno manual no puede ser dueño de otro: nada asegura cuándo termina. |
| 8 | `b = a` con un bloque con propiedad es un error que pide elegir: transferir, prestar o clonar. |
| 9 | Liberar un nodo libera también los que posee. |
| 10 | El gestor usa siempre el primer hueco donde cabe. |
| 11 | Un campo se puede llamar `y` u `o`, aunque sean palabras del lenguaje. Sólo un campo: con `:` detrás o un punto delante no hay duda. |
| 12 | La memoria empieza en 64 KiB y crece según se necesita, con un límite de protección de 1 GiB ([sección 5](#cuánta-memoria-hay)). Cambiar el límite y cualquier otro ajuste son del simulador. |
| 13 | El registro de cada lectura y escritura es del simulador. |
| 14 | La memoria se comporta igual al ejecutar, al depurar y en un ejecutable, incluido el aviso de fugas. |
| 15 | Un bloque con propiedad no se guarda en un arreglo normal, que no tiene un final definido donde liberarlo. Sí en un campo o una posición de otro bloque con propiedad. |
| 16 | En el diagrama, una estructura es la figura «Tipo de dato»: el símbolo de clase de UML, con su nombre, sus campos y sus métodos, en el flujo global. Se crea con [un botón propio](https://github.com/j-hernandez-dev/clrs-kit-esp/blob/main/docs/visualization/structures.md), que `clrs.lib.mem` habilita. |
| 17 | Una estructura se compone de campos y, si se quiere, de métodos: `Persona.CumplirAnios()`, con `este` dentro, y `p.CumplirAnios()` para llamarlo ([sección 2](#métodos)). |
| 18 | Un campo puede ser de otra estructura, que va dentro de la primera y no es un puntero ([sección 2](#una-estructura-dentro-de-otra)). |

### De dónde sale cada regla

La gestión manual es de C; la propiedad y los préstamos, de Rust; los métodos, de Go. **Cada mecanismo sigue las reglas de su
lenguaje.** Sólo se adapta si CLRS lo obliga o si así se entiende mejor el error, y lo que depende de algo que no hay
aquí, como el recolector de basura de Go, no entra.

| Origen | Qué se adapta | Por qué |
| --- | --- | --- |
| C | Un uso indebido es un error, y no un comportamiento indefinido | Para que se entienda |
| Rust | Las reglas se comprueban al ejecutar | CLRS no declara los tipos de las variables |
| Rust | `Transferir` se escribe; allí, `b = a` ya transfiere | Para que se vea dónde pasa la propiedad |
| Rust | Un préstamo dura lo que su variable, y no hasta su último uso | Es más fácil de seguir |
| Rust | Un préstamo no se guarda en un campo ni en un arreglo | Allí hay que escribir cuánto dura |
| Rust | Un arreglo normal no puede ser dueño | En CLRS, varias variables comparten el mismo arreglo |
| Go | Un método va en el mismo archivo que su estructura; allí, en el mismo paquete | CLRS no tiene paquetes |
| Go | Un método sobre `NULO` es un error | Se explica donde ocurre |

Los equivalentes están en las tablas de los [tipos](#3-tipos) y de las [funciones](#4-funciones). Los de la sintaxis son éstos:

| Aquí | Allí |
| --- | --- |
| `Nodo` y debajo sus campos | En C, `struct Nodo { … };` |
| `x.clave` | En C, `x->clave` |
| `nacimiento: Fecha`, `p.nacimiento.dia` | En C, `struct Fecha nacimiento;` y `p->nacimiento.dia` |
| `*p`, `Direccion(datos[2])` | En C, `*p` y `&datos[2]` |
| `Cuenta.PuedeRetirar(monto)` | En Go, `func (este *Cuenta) PuedeRetirar(monto int32) bool` |

**Esto sólo va en la documentación.** La ayuda del editor, los avisos y los errores
explican qué ocurre en CLRS sin nombrar otros lenguajes, igual que en las demás bibliotecas.

## 2. Qué añade al lenguaje

### `*`

| Escritura | Significado |
| --- | --- |
| `*p`, `*p = 5` | Leer o escribir el elemento al que apunta |
| `*(p + 1)` | El siguiente; igual que `p[1]` |
| `*p + 1` | El valor más uno |
| `*p ^ 2` | El valor al cuadrado: `*` se aplica antes que la potencia |
| `**q` | Puntero a puntero |
| `*p[0]`, `*x.siguiente` | Lo que señala el puntero guardado ahí, como en C |

No hay declaraciones como `Entero32 *p`: `*` sólo sirve para acceder.

### Estructuras

- Un nombre solo en su línea y, debajo con sangría, al menos un campo `nombre: Tipo`.
- Van en el nivel principal del archivo. Como las funciones, se pueden usar antes de su declaración y desde
  los archivos que lo incluyen.
- Nada más puede llamarse igual en los archivos que la ven: ni una función, ni una variable, ni un parámetro.
  `Nodo = Reservar(Nodo)` leería la variable donde se quiso escribir la estructura. Tampoco puede llamarse como
  un tipo o una función de una biblioteca incluida.
- Un campo es de un tipo básico, `Puntero` u [otra estructura](#una-estructura-dentro-de-otra). No puede ser un
  arreglo: para eso está un `Puntero` a un bloque.
- `x.clave` accede a través del puntero, como en el libro, sin distinguir `.` y `->`.
- Una estructura se usa campo a campo. Para copiarla entera está `CopiarMemoria`.

Un campo se lee de cualquier cosa que pueda dar un puntero, y los accesos se encadenan:

| Escritura | Significado |
| --- | --- |
| `x.siguiente.clave` | El campo de aquello a lo que lleva otro campo |
| `nodos[2].clave`, `(nodos + 2).clave` | El campo de un elemento de un bloque de varias |
| `pila.datos[0]` | Una posición del bloque al que apunta un campo |
| `(*p).clave` | El campo de aquello a lo que lleva `*p`. Si `p` ya apunta a una estructura, es `p.clave`. |
| `Buscar(lista, 5).clave` | El campo del nodo que devuelve una función |
| `Direccion(x.clave)` | Un puntero a ese campo, que no llega a los demás |

Antes del punto, `nodos[2]` y `*p` no son un valor, sino un elemento: una estructura entera no cabe en una variable.
Un puntero a una estructura y otro a su primer campo son iguales con `==`, porque señalan el mismo sitio.

#### Una estructura dentro de otra

```clrs-es
Fecha
    dia: Entero8
    mes: Entero8

Fecha.Mostrar()
    escribir este.dia, este.mes

Persona
    edad: Entero32
    nacimiento: Fecha

Principal()
    p = Reservar(Persona)
    p.nacimiento.dia = 5
    p.nacimiento.mes = 12
    p.nacimiento.Mostrar()
    Liberar(p)
```

- **Va dentro, no es un puntero.** Reservar una `Persona` ya reserva su `Fecha`, y al liberarla termina todo. Puede ser de un
  archivo incluido, y llevar a su vez otras.
- **Ocupa su sitio como en C:** empieza en un múltiplo del mayor de sus campos y conserva el hueco del final.
  `Desplazamiento(Persona.nacimiento.mes)` cuenta desde el principio de la `Persona`.
- **`f = p.nacimiento` da un puntero a esa parte de `p`**, no una copia: `f.dia = 6` cambia el de `p`. Llega sólo a ella, y
  caduca cuando se libera `p`. `Direccion(p.nacimiento)` da lo mismo.
- **Se copia con `CopiarMemoria(p.nacimiento, q.nacimiento, 1)`** y se compara con `CompararMemoria`. Con `=` es un error.
- **Una función que necesita un bloque entero**, como `Liberar`, `Redimensionar`, `Prestar` o `Clonar`, no la admite: se usa con
  el bloque que la contiene.
- **Con propiedad**, sus campos y sus métodos se usan igual, y pueden ser dueños de otros bloques. Lo que no se puede es
  guardar un puntero a ella ni pasarla a una función, como tampoco a un elemento: podría usarse después de liberar el bloque.
- **Ninguna puede llevarse dentro a sí misma**, ni a través de otra: no terminaría nunca. Para una lista o un árbol se
  guarda un `Puntero`.

| Escrito | Mensaje |
| --- | --- |
| `siguiente: Nodo`, dentro de `Nodo` | La estructura no puede llevarse dentro a sí misma. Para enlazarla se guarda un puntero: `siguiente: Puntero`. |
| `p.nacimiento = f` | Es una estructura entera. Se usa campo a campo, y se copia con `CopiarMemoria(p.nacimiento, f, 1)`. |
| `f = p.nacimiento`, con propiedad | `p` no da punteros a sus elementos. Se usan sus campos, como `p.nacimiento.dia`. |
| `p.nacimiento.edad` | `Fecha` no tiene el campo `edad`. |
| `Liberar(p.nacimiento)` | Necesita el comienzo del bloque, y recibió un puntero a su campo `nacimiento`. |

#### Lo que falta al escribirla

El mensaje dice qué puede ser:

| Escrito | Mensaje |
| --- | --- |
| `Insertar` y debajo `x = 5` | Si es una función, faltan los paréntesis: `Insertar()`. |
| `Nodo` y debajo `clave` | Falta el tipo del campo, por ejemplo `clave: Entero32`. |
| `Nodo` y nada debajo | Añade sus campos, o los paréntesis si es una función. |
| `Entero32 clave` | El nombre va antes de su tipo: `clave: Entero32`. |
| `clave = Entero32` | Entre el nombre y el tipo va `:`. |
| `nacimiento: Fehca` | `Fehca` no es un tipo, y cuáles hay. Si se parece a uno, o a una estructura, lo propone. |
| `estructura Nodo` y debajo sus campos | Una estructura se declara sólo con su nombre: `Nodo`. |
| `A.longitud` | La longitud se obtiene con una función: `Longitud(A)`. |
| `x->clave` | El campo va después de un punto: `x.clave`. |
| `&datos[1]` | La dirección la da `Direccion(datos[1])`. |
| `Entero32 *p = Reservar(Entero32)` | Una variable se crea sólo con su nombre: `p = …`. |

### Métodos

Una estructura se compone de **campos** y, si se quiere, de **métodos**: funciones que trabajan con una estructura
concreta, como en Go. Se declaran fuera de ella, con su nombre delante:

```clrs-es
Persona
    edad: Entero32
    altura: Real32

Persona.CumplirAnios()
    este.edad = este.edad + 1

Persona.EsMayorDeEdad()
    retornar este.edad >= 18

Principal()
    p = Reservar(Persona)
    p.edad = 17
    p.CumplirAnios()
    escribir p.EsMayorDeEdad()
    Liberar(p)
```

`p.CumplirAnios()` hace lo mismo que `CumplirAnios(p)` con una función normal. Lo que se gana es que dos estructuras
pueden tener un método con el mismo nombre, y que se ve a qué pertenece cada función.

**`este`** es el puntero a la estructura con la que se llamó. No se escribe entre los parámetros. Sólo es especial dentro
de un método, donde no se puede asignar; fuera sigue siendo un nombre cualquiera.

| Escritura | Significado |
| --- | --- |
| `p.F(1)`, `x.siguiente.F()`, `nodos[2].F()` | Llamar a un método de cualquier cosa que lleve a una estructura |
| `este.F()` | Otro método de la misma, también él mismo |
| `Crear().F()`, `p.F().clave`, `p.F().G()` | Encadenar con lo que devuelve otra función |

- **Se elige al ejecutar.** Un puntero sabe a qué estructura apunta, así que `p.Mostrar()` encuentra el suyo aunque otra
  estructura tenga uno igual.
- Va en el nivel principal del **mismo archivo que su estructura**. Se puede usar desde los que lo incluyen.
- No se puede llamar como un campo de su estructura. Sí como una función, propia o de una biblioteca.
- [Sólo se llama](#por-qué-un-método-sólo-se-llama): no se guarda en una variable, no se pasa a otra función y no se escribe
  `Persona.F(p)`.
- No cambia lo que ocupa la estructura.
- Sin `clrs.lib.mem` no hay métodos, como no hay estructuras.

| Error | Qué dice |
| --- | --- |
| `p` vale `NULO` | Que no apunta a ninguna estructura. En Go el método se ejecutaría; aquí se detiene antes. |
| La estructura no tiene ese método | Cuáles tiene. El editor lo marca si no lo tiene ninguna. |
| `Persona.F()` si `Persona` no existe | Que primero hay que declararla. |
| `este` fuera de un método, si no hay ninguna variable así | Que sólo existe dentro de uno. |
| `este = p` | Que `este` no se cambia. |
| `p.Saludar`, sin paréntesis | Que un método sólo se llama. |
| `Persona.F(p)` | Que se llama con un puntero, como `persona.F()`. |
| `p.F()`, si `F` es una función | Que se llama así: `F(p)`. |
| `F(p)`, si `F` es un método | Que se llama con un puntero: `p.F()`. Dentro de otro método, `este.F()`. |
| `q = este`, con propiedad | Que sólo dura lo que el método, y qué usar en su lugar. |
| Liberar el bloque de un método en marcha | En qué línea se llamó a ese método. |

**Con propiedad**, llamar a un método no entrega el bloque: `p.CumplirAnios()` no necesita `Transferir`, y `p` sigue
siendo su dueño. `este` llega al bloque con el mismo permiso que quien llama: todo desde el dueño o desde un préstamo de
escritura, y sólo leer desde uno de lectura. Cuenta como un [préstamo](#7-préstamos) hasta que el método termina, así que
mientras tanto nadie puede liberar, transferir ni cambiar a su dueño. No es exclusivo: mientras un método está en marcha, el
programa puede seguir usando el bloque por otro camino, como en Go. `este` tampoco se guarda en otro sitio, pero se puede
pasar a una función y prestar, y `retornar este` lo presta con el permiso de quien llamó. Con memoria manual es un puntero
como los demás.

#### Por qué un método sólo se llama

`p.Saludar` sin paréntesis no es un valor: no se guarda, no se pasa a otra función ni se conecta a un evento. Go lo permite
porque su recolector de basura mantiene viva a `p`. Aquí no hay recolector, y esa función podría llamarse cuando la
estructura ya no existe. Rust tampoco lo admite.

Lo mismo se hace con una función normal que llama al método. Para un evento, la estructura es de una variable del programa:

```clrs-es
Aumentar(id)
    contador.Aumentar()

Conectar("mas", "clic", Aumentar)
```

### Operaciones con punteros

| Operación | Resultado |
| --- | --- |
| `p + n`, `p - n` | Avanza o retrocede `n` **elementos**, no bytes |
| `p - q` | Elementos entre los dos, si son del mismo bloque |
| `p == q`, `p != q` | Si apuntan a la misma posición del mismo bloque |
| `p < q` y las demás | Orden dentro del mismo bloque |

Un puntero puede quedar justo después del último elemento, como en C, pero no leerse ahí. `escribir p`
muestra su dirección, como `0x1000`. Unido a una cadena con `+`, se une ese texto.

Un `para` puede recorrer un bloque: `para p = datos hasta datos + 4`. Siempre da un paso más allá de su límite, y
ese último puntero puede quedar fuera del bloque, también hacia atrás: sólo es un error si se usa.

## 3. Tipos

| Tipo | Bytes | Admite | C | Rust |
| --- | ---: | --- | --- | --- |
| `Entero8`, `Entero16`, `Entero32` | 1, 2, 4 | Enteros con signo | `int8_t`, `int16_t`, `int32_t` | `i8`, `i16`, `i32` |
| `Natural8`, `Natural16`, `Natural32` | 1, 2, 4 | Enteros desde cero | `uint8_t`, `uint16_t`, `uint32_t` | `u8`, `u16`, `u32` |
| `Real32`, `Real64` | 4, 8 | Números con decimales. `Real32` guarda unas 7 cifras: `0.1` se lee como `0.10000000149011612`. | `float`, `double` | `f32`, `f64` |
| `Logico` | 1 | `VERDAD` o `FALSO` | `bool` | `bool` |
| `Caracter` | 4 | Una letra o un símbolo, también `ñ` o `😀` | `char32_t` | `char` |
| `Puntero` | 8 | Un puntero a cualquier cosa, o `NULO` | `void *` | `*mut` |

Los bytes se guardan en el orden de casi todos los equipos actuales, el menos significativo primero, sin
depender del que ejecuta el programa. No hay enteros de 64 bits: los números de CLRS sólo son exactos
hasta 2⁵³.

Un tipo o una estructura sólo se escribe donde una función pide un tipo o en un campo. No se guarda en
una variable.

## 4. Funciones

### Inspiradas en C (14)

| Función | C | Qué hace |
| --- | --- | --- |
| `Reservar(tipo, cantidad)` | `malloc` | Un bloque sin inicializar, o `NULO` si no hay memoria. Sin `cantidad`, un elemento. |
| `ReservarEnCero(tipo, cantidad)` | `calloc` | Lo mismo, con todo en cero, `FALSO` o `NULO`. |
| `ReservarAlineado(tipo, cantidad, alineacion)` | `aligned_alloc` | Empieza en una dirección múltiplo de `alineacion`, que es una potencia de dos. |
| `Redimensionar(bloque, cantidad)` | `realloc` | Un puntero al bloque con su nuevo tamaño. Los punteros anteriores dejan de valer aunque no se mueva. Si no cabe, da `NULO` y el original sigue igual. |
| `Liberar(bloque)` | `free` | Libera el bloque. Con `NULO` no hace nada. |
| `Direccion(posicion)` | `&` | Un puntero a `datos[i]`, `x.campo` o `*p`. |
| `Tamano(algo)` | `sizeof` | Los bytes de un tipo, una estructura o un bloque. |
| `Alineacion(tipo)` | `alignof` | De qué número debe ser múltiplo su dirección. |
| `Desplazamiento(Nodo.campo)` | `offsetof` | En qué byte empieza el campo. |
| `CopiarMemoria(destino, origen, cantidad)` | `memcpy` | Copia elementos. Si las zonas se pisan, es un error que propone `MoverMemoria`. |
| `MoverMemoria(destino, origen, cantidad)` | `memmove` | Copia aunque se pisen. |
| `RellenarMemoria(destino, valor, cantidad)` | `memset` | Pone el mismo valor en cada elemento. |
| `CompararMemoria(a, b, cantidad)` | `memcmp` | 0 si son iguales; -1 o 1 según cuál es menor en la primera diferencia. |
| `BuscarEnMemoria(origen, valor, cantidad)` | `memchr` | Un puntero al primer elemento igual, o `NULO`. |

Las cinco últimas cuentan **elementos**, no bytes, y las dos zonas deben ser del mismo tipo. Al copiar, un elemento
sin valor sigue sin tenerlo; al comparar o buscar, es un error. Es la única
diferencia con C: allí, rellenar enteros con el byte 1 da 16 843 009 en cada uno.

Las estructuras se copian enteras y se comparan campo a campo, sin mirar los bytes que quedan entre ellos: en C, ésos
hacen que `memcmp` dé distintas dos que son iguales. Rellenar y buscar trabajan con un solo valor, y no las admiten.

### Inspiradas en Rust (11)

| Función | Rust | Qué hace |
| --- | --- | --- |
| `ReservarConPropiedad(tipo, cantidad)` | `Box` | Un bloque con un dueño, que se libera solo. |
| `Transferir(bloque)` | movimiento | Pasa la propiedad. La variable deja de servir; un campo o una posición queda en `NULO`. |
| `Clonar(bloque)` | `clone` | Otro bloque con el mismo contenido, también lo que posee. |
| `Prestar(bloque)` | `&` | Un préstamo de lectura. Puede haber varios. |
| `PrestarMutable(bloque)` | `&mut` | Un préstamo de escritura, que es exclusivo. |
| `FinalizarPrestamo(prestamo)` | fin del préstamo | Lo termina antes que su ámbito. |
| `ReservarCompartido(tipo, cantidad)` | `Rc` | Un bloque con varios dueños. |
| `Compartir(a)` | `Rc::clone` | Añade un dueño. |
| `ContarReferencias(a)` | `strong_count` | Cuántos dueños tiene. |
| `ReferenciaDebil(a)` | `Weak` | Apunta al bloque sin ser dueño. |
| `EstaVigente(p)` | `upgrade` | Si el bloque al que apunta todavía existe. |

### Medición (2)

| Función | Qué hace |
| --- | --- |
| `MemoriaEnUso()` | Los bytes pedidos y sin liberar en ese momento. |
| `PicoMemoria()` | El máximo que se llegó a usar. |

Con ellas se comparan estrategias sin esperar al visor. Al procesar ocho bloques de 1 MiB, guardarlos
todos da un pico de 8 MiB, y liberar cada uno, de 1 MiB. En una prueba, `AfirmarIgual(0, MemoriaEnUso())`
comprueba que no queda nada sin liberar.

## 5. Memoria manual

| Error | Qué dice el programa |
| --- | --- |
| Usar un bloque liberado | «`p` apunta a un bloque que se liberó en la línea 9. Se había reservado en la línea 4.» |
| Lo mismo, si la dirección ya es de otro bloque | Lo mismo. Cada puntero recuerda su reserva, no sólo la dirección. |
| Liberar dos veces | «Este bloque ya se liberó en la línea 9.» |
| Liberar desde el medio | «`Liberar` necesita el comienzo del bloque, y `p` apunta a su elemento 3.» |
| Salirse del bloque | «El índice 10 está fuera del bloque `datos`, que tiene 5 elementos: del 0 al 4.» |
| Leer sin inicializar | «`datos[2]` no tiene ningún valor todavía. `ReservarEnCero` da un bloque lleno de ceros.» |
| Usar `NULO` | «`x` vale `NULO` y no apunta a nada. Antes hay que reservar un bloque, o crear un arreglo con `[]`.» |
| Un campo de `NULO` | «`x.siguiente` vale `NULO`: no apunta a ninguna estructura, y no tiene el campo `clave`.» |
| Un campo que no tiene | «`x` apunta a una estructura `Punto`, que no tiene el campo `clave`. Tiene `x` e `y`.» |
| Un valor que no cabe | «`Entero32` guarda enteros de -2 147 483 648 a 2 147 483 647, y recibió 3.5. Para quitar los decimales usa `Piso`.» |
| `Direccion(x)` de una variable | «`x` es una variable y no está en esta memoria. Reserva un bloque para tener su dirección.» |
| `Reservar(Entero32, 3, 4)` | «Reservar(tipo, cantidad)» recibe 1 o 2 argumentos, y aquí hay 3: [una llamada da los argumentos de la función](language.md#argumentos). Una matriz es un bloque de `filas * columnas`. |
| `Longitud(datos)`, `Ordenar(datos)` | «… recibió un puntero. Un bloque no es un arreglo: se recorre con sus índices, y cuántos elementos tiene se guarda en una variable.» |

En C, casi todos son un comportamiento indefinido: el programa puede parecer que funciona.

Si el programa termina bien, los bloques sin liberar se avisan en cualquier ejecución, por la salida de errores para no mezclarse
con lo que escribe el programa, y sin cambiar el código de salida: cuántos son, cuántos bytes
ocupan y la línea donde se reservó cada uno. Los que se reservan en la misma línea se agrupan. Después de un error no se
dice nada: lo que falte por liberar es consecuencia de él, y distraería.

### Cuánta memoria hay

- Empieza en 64 KiB y se duplica cuando hace falta. Lo liberado se reutiliza.
- **El límite es de 1 GiB**, y no se reserva: un programa que usa 400 bytes ocupa 64 KiB. Es una protección:
  un ciclo que reserva sin fin podría ocupar toda la RAM del equipo.
- Al llegar a él, o si el equipo no puede dar más, `Reservar` da `NULO`, como `malloc`. Las reservas con
  propiedad detienen el programa y lo explican.
- Es igual al ejecutar, al depurar y en un ejecutable.

## 6. Propiedad

- **El dueño es una variable, o un campo o una posición de otro bloque con propiedad.** El bloque se libera al
  terminar el ámbito de su variable: el final del bloque de código, un `retornar` o un error.
- **`Liberar(a)`** lo hace antes.
- **Asignar otro valor** a la variable o al campo libera lo que tenía.
- **`retornar a`** entrega la propiedad a quien llamó, sin escribir `Transferir`: `a` termina ahí. Con una variable de
  fuera de la función o un campo, que no terminan, hay que elegir.
- **Lo que devuelve una función no tiene dueño todavía**: lo será quien lo guarde. Si nadie lo guarda, como en `Crear()`
  o `Crear().clave`, se libera al terminar la instrucción.
- **Al pasar un bloque a una función** hay que elegir, igual que con `b = a`:

  ```clrs-es
  Mostrar(Prestar(a))
  Ordenar(PrestarMutable(a))
  Guardar(Transferir(a))
  ```

- **Un campo puede ser dueño.** Con `x.siguiente = Transferir(y)`, liberar `x` libera toda la lista. No es
  recursivo, así que una lista larga no agota la pila.
- **Un bloque manual no puede ser dueño.** Si el programa olvidara liberarlo, tampoco se liberaría lo que tuviera, y dejaría
  de ser cierto que se libera solo. Al revés sí: un bloque con propiedad puede guardar un puntero manual, y no lo libera.
- **`Direccion` y la aritmética** son de la memoria manual. En un bloque con propiedad proponen usar sus índices.
  Lo mismo un `para` que avanza un puntero y `BuscarEnMemoria`, que lo devuelve. Con un préstamo tampoco se puede: en Rust,
  una referencia no se avanza.

Qué hace cada función con un bloque que tiene dueño:

| Función | Qué hace |
| --- | --- |
| `Transferir(a)` | `a` no se puede usar, ni comparar con `NULO`, hasta que recibe otro valor. Si `a` ya vale `NULO`, da `NULO` y sigue sirviendo. |
| `Clonar(a)` | Copia también lo que posee. De un puntero a la memoria manual copia sólo la dirección. |
| `Redimensionar(a, n)` | Lo que devuelve es el nuevo dueño: `a = Redimensionar(a, n)`. Lo que poseían los elementos que ya no caben se libera. Sin memoria, el programa se detiene. |
| `CopiarMemoria`, `MoverMemoria` | No copian un elemento que es dueño: tendría dos. En el destino, lo que se sobrescribe se libera. |
| `RellenarMemoria` | Libera lo que tenía cada elemento. No acepta un bloque con dueño como valor. |
| `Tamano`, `CompararMemoria`, `escribir` y las comparaciones | Sólo lo miran: no hay que elegir nada. |

| Error | Qué dice el programa |
| --- | --- |
| `b = a`, `F(a)`, `x.siguiente = a` | «`a` tiene la propiedad de su bloque, y un bloque sólo tiene un dueño. `Transferir(a)` pasa la propiedad, `Prestar(a)` deja usarlo y `Clonar(a)` crea otro bloque igual.» |
| Usar `a` después | «`a` ya no tiene su bloque: se transfirió en la línea 7.» |
| Guardarlo en un arreglo | «Un arreglo no puede ser dueño de un bloque, porque no tiene un final donde liberarlo. Guárdalo en una variable, o en un campo o una posición de un bloque con propiedad.» |
| Guardarlo en un bloque manual | «Un bloque de la memoria manual no puede ser dueño de otro, porque sólo termina si el programa lo libera. Guárdalo en una variable, o en un campo o una posición de un bloque con propiedad.» |
| Meter un nodo dentro de sí mismo | «Este bloque quedaría dentro de sí mismo, y nada podría liberarlo.» |
| `Transferir(p)` o `Clonar(p)` de uno manual | Que no tiene dueño, y cómo se copia y se libera. |
| Quedarse sin memoria | Cuánto pidió, cuánto usa ya el programa y cuánto puede usar. |

Un error puede ocurrir a mitad de una instrucción, como en `F(Crear(1), A[i])`. Lo que ya se había creado o prestado no lo guarda
nadie todavía. Normalmente el programa termina ahí. Si lo atrapan `Intentar` o `AfirmarError`, eso se libera y sus préstamos terminan, como
en Rust. Lo que ya tenía quien la llamó se conserva. Un bloque de la memoria manual sigue reservado, como en C.

## 7. Préstamos

| Préstamos activos | `Prestar` | `PrestarMutable` | El dueño lee | El dueño escribe, transfiere o libera |
| --- | --- | --- | --- | --- |
| Ninguno | Sí | Sí | Sí | Sí |
| Uno o más de lectura | Sí | No | Sí | No |
| Uno de escritura | No | No | No | No |

- Un préstamo termina con el ámbito de su variable o con `FinalizarPrestamo`. No termina en su último uso,
  como en Rust: sería más difícil de explicar y de seguir en el depurador.
- **El dueño no puede terminar antes que sus préstamos.** Es un error en ese momento, y no después, al usar el préstamo: al
  acabar su bloque de código, al recibir otro valor, al transferirlo o al liberarlo. También si lo prestado es algo que
  posee, como un nodo de su lista. Así, una función no puede devolver un préstamo de una variable suya. Si el bloque de
  código termina por otro error, se muestra ése.
- **Un préstamo sólo está en una variable o en un parámetro.** No se guarda en un campo, en una posición ni en un arreglo:
  Rust pide escribir cuánto dura, y eso queda [fuera del alcance](#13-fuera-del-alcance).
- En un [método](#métodos), `este` llega al bloque con el permiso de quien llama. Impide que termine o cambie de dueño, pero no
  es exclusivo.
- **Se presta también todo lo que posee el bloque.** Lo que se alcanza con uno de lectura, como `p.siguiente`, tampoco se
  puede cambiar. El bloque que lo contiene sí, salvo para quitarlo de ahí.
- **Al pasarlo a una función** se escribe tal cual, `F(p)`: se presta a su vez, y ese préstamo termina con ella. También en
  una llamada recursiva. Una función puede devolver uno de lo que recibió prestado, como el nodo que encontró.
- **`q = p` crea otro préstamo**, si es de lectura. Uno de escritura no se copia: `PrestarMutable(p)` lo presta a su vez, y
  `p` espera a que termine.
- **`retornar a`** entrega el bloque aunque la función todavía lo tenga prestado: sus préstamos terminan ahí también.
- `Prestar(NULO)` es `NULO`, y así se recorre una lista:

  ```clrs-es
  actual = Prestar(cabeza)
  mientras actual != NULO
      escribir actual.clave
      actual = Prestar(actual.siguiente)
  ```

| Error | Qué dice el programa |
| --- | --- |
| Cambiar lo que se está leyendo | «`a` está prestado para leer desde la línea 8. Mientras dure ese préstamo no se puede cambiar, transferir ni liberar.» |
| Usar lo que se está cambiando | «`a` está prestado para escribir desde la línea 8. Mientras dure ese préstamo no se puede usar de otra forma.» |
| Cambiar con uno de lectura | «`p` es un préstamo de lectura, que no permite cambiar el bloque. Para eso está `PrestarMutable`.» |
| El dueño termina antes | «`a` termina aquí, y su bloque sigue prestado desde la línea 8. Un préstamo no puede durar más que el dueño.» |
| Guardarlo en un campo o un arreglo | «Un préstamo sólo se guarda en una variable: en otro sitio podría durar más que el dueño del bloque.» |
| Usarlo después de terminarlo | «`p` es un préstamo que terminó en la línea 9.» |

## 8. Propiedad compartida

- Cada dueño se crea con `Compartir`. El bloque se libera cuando desaparece el último.
- Todos los dueños pueden leer y escribir, como `Rc` con `RefCell`.
- **Un dueño más se escribe siempre.** `b = a` y `F(a)` siguen siendo un error, que ofrece `Compartir(a)`, `Transferir(a)`
  y `Prestar(a)`. Se guarda donde podría estar un dueño único: una variable, o un campo o una posición de un bloque con
  propiedad.
- **`Liberar(a)` termina ese dueño**, como `drop`, y el bloque sólo si era el último. `a` deja de servir, aunque el bloque
  siga existiendo. `Transferir(a)` pasa ese dueño a otro sitio, y no cambia cuántos hay.
- **Cada bloque compartido lleva sus propios préstamos**, como un `RefCell`. Los del bloque que lo contiene no le afectan,
  porque puede tener otros dueños: con uno de lectura de un nodo se puede cambiar el siguiente, si es compartido. Quitarlo de
  ahí sí cambia el que lo contiene.
- Un dueño puede terminar con el bloque prestado, mientras quede otro. El último, no; tampoco si está dentro de algo que
  se liberaría.
- **Dos bloques que se poseen entre sí nunca se quedan sin dueños.** Guardarlos no es un error, como en Rust. El aviso de lo
  que queda sin liberar los separa y propone `ReferenciaDebil`.
- **Una referencia débil** se usa como un puntero. En Rust hay que pasar antes por `upgrade`; aquí basta con usarla, y si el
  bloque ya no existe es un error. `EstaVigente` lo dice antes, y `Compartir(d)` da otro dueño. No tiene la propiedad: se
  copia con `=` y se guarda en cualquier sitio, también en un arreglo o en un bloque manual.
- `Clonar` hace otro bloque con un solo dueño, y añade uno a los compartidos que contiene. `Redimensionar` no los admite,
  porque los demás dueños se quedarían con el anterior. Con `NULO`, `Compartir` y `ReferenciaDebil` dan `NULO`, y
  `EstaVigente`, `FALSO`.

El ejemplo es un padre y su hijo, que se señalan:

```clrs-es
padre.hijo = Compartir(hijo)
hijo.padre = ReferenciaDebil(padre)
```

| Error | Qué dice el programa |
| --- | --- |
| `b = a` | «`a` es dueño de un bloque compartido, y así no se copia. `Compartir(a)` añade otro dueño, `Prestar(a)` deja usarlo y `Transferir(a)` pasa el suyo.» |
| Usar un dueño que terminó | «`a` dejó de ser dueño de su bloque en la línea 9.» |
| Usar una referencia débil a un bloque que ya no existe | «`d` apunta a un bloque que se liberó en la línea 9. Se había reservado en la línea 4. `EstaVigente` lo dice antes de usar una referencia débil.» |
| `Compartir(a)` de uno con un solo dueño | «`Compartir` necesita un bloque compartido, y éste tiene un solo dueño. Se reserva con `ReservarCompartido`.» |
| Terminar con bloques que se poseen entre sí | «Quedó memoria sin liberar en un ciclo: 2 bloques, 32 bytes», y dónde se reservó cada uno. |

## 9. Qué avisa el editor

La regla es la de los arreglos: el editor marca **lo que siempre fallará** y el programa detecta lo demás.
CLRS no declara los tipos de las variables, así que un verificador completo, como el de Rust, no es posible.

Son **errores**, y el programa no se ejecuta:

- Un campo o un método que no existe en ninguna estructura, o en la que va dentro de otra.
- Una estructura que se lleva dentro a sí misma, y `=` para guardar una entera.
- `*`, una estructura, un método o un tipo sin incluir la biblioteca, con la corrección que la añade.

Son **avisos**, porque dependen de seguir qué tiene cada variable. El programa se puede ejecutar para ver qué pasa, que es
justo lo que se quiere aprender, y lo que después enseñará el simulador:

- Usar `a` después de `Transferir(a)`, de `Liberar(a)` o de `Redimensionar(a, n)`, si todos los caminos llevan ahí. También
  por medio de otra variable que apunta al mismo bloque.
- `b = a` y `F(a)` con un bloque con propiedad. Su corrección ofrece `Transferir`, `Prestar`, `Clonar` o `Compartir`.
- Un campo o un método que no tiene la estructura de esa variable, cuando se sabe cuál es.
- Un índice fijo fuera de un bloque de tamaño fijo, o un valor fijo que no cabe.
- Usar una variable que ahí vale `NULO`, y cambiar algo con un préstamo de lectura.
- Devolver un préstamo de un bloque que termina en esa función.
- Guardar un puntero a la estructura que va dentro de un bloque con dueño, o dársela a una función que necesita un bloque entero.
- Una reserva que no se guarda en ningún sitio, o el resultado de `Redimensionar`.

Un aviso sólo se da si se cumple por todos los caminos. De lo que recibe una función, de lo que hay en un campo y de lo que
cambia otra función no se supone nada; lo que devuelve cada una sí se conoce. Una función que una prueba pasa a `AfirmarError`
no se revisa.

## 10. En el depurador y en las pruebas

Cada puntero se lee en una línea, y lo que ya no sirve explica por qué, con las palabras de los errores:

| Caso | Qué se ve |
| --- | --- |
| Memoria manual | `0x1000 → Entero32[5]`, `0x1008 → Entero32[5], elemento 2`, `0x1020 → campo «clave»`, `0x1004 → Fecha, campo «nacimiento»` |
| Dueño, y dueño de uno compartido | `0x1010 → Nodo (dueño)`, `0x1010 → Nodo (uno de sus 2 dueños)` |
| Préstamo y referencia débil | `0x1010 → Nodo (préstamo, para leer)`, `0x1010 → Nodo (referencia débil)` |
| `este` | `0x1010 → Nodo (en uso por el método, para escribir)` |
| Ya no sirve | `0x1010 (liberado en la línea 7)`, `(transferido en la línea 7)`, `(préstamo terminado)` |
| Después del último elemento | `0x1014 (justo después de Entero32[5])` |

- **Al desplegarlo** se ve lo que se escribiría en el programa: `p[0]`, `p[1]`… desde donde apunta, o sus campos. Una estructura
  que va dentro de otra se despliega también. Lo que no se ha escrito dice «sin valor».
- **El apartado «Memoria»** está en todas las funciones: los bytes en uso, el máximo y los bloques en el orden en que se
  reservaron, con su línea, sus dueños y si están prestados. Al desplegar uno se ve entero.
- **De mucha memoria llega una parte:** 100 elementos de cada bloque, los 100 últimos bloques y unos 2000 valores en total. Una
  parada con 50 000 bloques tarda unos 20 ms.
- **Mirar no cambia nada** ni comprueba los préstamos. Una condición de un punto de interrupción sí sigue las reglas del
  programa: `a.clave` de un bloque transferido da su error.
- **Dos punteros son iguales** en `AfirmarIgual`, `AfirmarDistinto` y `AfirmarContiene` si lo son con `==`. Si no, el mensaje
  dice a qué apunta cada uno y dónde se reservó.
- **Cada caso empieza con la memoria vacía**, porque el programa entero se carga de nuevo.

El contenido de los bloques viaja aparte de las variables, y cada puntero dice cuál es el suyo. Así una lista larga o un
ciclo se despliegan nodo a nodo sin repetirse.

## 11. Qué es y cómo funciona

El nombre técnico es **asignador de memoria dinámica con comprobación en tiempo de ejecución** (*memory allocator*). Es de la
misma clase que `malloc` y `free`: administra un espacio de direcciones, lo reparte en bloques, sabe cuáles están ocupados y
vuelve a usar los que se liberan. Aquí, además, comprueba cada acceso. En esta documentación se le llama «el gestor».

| Parte | Nombre técnico | Dónde |
| --- | --- | --- |
| El espacio donde viven los bloques | *Heap* | `bytes.rs` |
| Cómo se buscan y se recuperan los huecos | Lista de huecos con **primer ajuste** (*first fit*), que se dividen (*splitting*) y se unen (*coalescing*) | `space.rs` |
| Qué se sabe de cada bloque | **Metadatos**, en una tabla aparte y no delante de los datos | `blocks.rs` |
| Revisar cada acceso | **Comprobación de seguridad de memoria** (*memory safety*) | `access.rs` |
| Un solo dueño, que lo libera al terminar | **Propiedad** (*ownership*) | `ownership.rs`, `variables.rs` |
| Varios dueños | **Conteo de referencias** (*reference counting*), con referencias débiles | `blocks.rs` |
| Usarlo sin ser su dueño | **Préstamos** (*borrowing*), comprobados al ejecutar | `loans.rs` |

**Al reservar**, con `Reservar(Nodo, 10)`:

1. Se calcula cuánto ocupa, y se redondea a un múltiplo de 16.
2. Se toma el primer hueco donde cabe. Si sobra algo, sigue siendo un hueco. Si no cabe en ninguno, la memoria crece.
3. Se apunta una ficha con su dirección, su tamaño, su dueño y el número de su reserva, y se devuelve un puntero que la recuerda.

**Al leer o escribir**, como en `x.clave`, se comprueba que el puntero sea de una reserva que sigue viva y que el elemento esté
dentro del bloque; si el bloque tiene dueño, que ningún préstamo lo impida; y al leer, que ya tenga un valor, o al escribir,
que el valor quepa en su tipo. Si algo falla, el programa se detiene y dice por qué.

**Al liberar**:

1. Se comprueba que el puntero sea el del bloque entero, que no se haya liberado antes y que nadie lo tenga prestado.
2. Con propiedad se liberan también los bloques que posee. Uno compartido sólo termina con su último dueño.
3. La ficha recuerda cómo y dónde terminó, para explicar cualquier puntero que quedara.
4. El espacio vuelve a ser un hueco y se une a los de al lado.

**Qué no es:**

- **No es memoria virtual.** Ésa es la del sistema operativo, que con el procesador traduce las direcciones de cada programa a
  páginas de memoria física. Aquí no hay páginas ni permisos.
- **No es un recolector de basura.** Nada busca lo que dejó de usarse: un bloque termina con `Liberar` o con su dueño.

Dónde está cada parte son archivos de [`memory/`](../clrs-vm/src/memory/), en CLRS VM: [cómo está hecha](development.md#la-memoria). Las reglas que siguen:

- **Las direcciones** empiezan en `0x1000`; la 0 es `NULO`. Cada bloque empieza y mide un múltiplo de 16, como en un equipo de 64
  bits. `MemoriaEnUso` cuenta lo pedido, sin ese redondeo.
- **Lo liberado no se borra**, como en C, pero se recuerda qué tiene valor en el bloque actual.
- **Al redimensionar**, un bloque crece o encoge donde está si puede. Si tiene que mudarse, durante la copia existen los dos, y
  `PicoMemoria` lo cuenta.
- **Un tipo** tiene partes: los campos de una estructura, con los de las que lleva dentro, o, si es simple, él mismo. Cada una tiene valor
  o no por separado, y copiar o comparar recorre las partes.
- **`p.nacimiento.dia` se lee de una vez**, como un campo más de `p`: no hace falta un puntero intermedio.
- **Un puntero a un campo** recuerda dónde empieza: se usa como un bloque de un solo elemento, y caduca con el suyo.
- **Cada dueño es un puntero distinto.** Al transferir una variable se crea otro, y el suyo recuerda dónde se transfirió.
- **Un bloque sabe quién lo tiene**: una variable u otro bloque. Así se reconoce al que quedaría dentro de sí mismo.
- **Uno compartido cuenta sus dueños.** No está dentro de ningún otro bloque, y por eso ni los préstamos ni la búsqueda anterior pasan
  de él.
- **Un dueño que está en un campo vale mientras siga ahí.** Si en la misma instrucción sale con `Transferir`, como en
  `x.a.F(Transferir(x.a))`, el sitio queda en `NULO` y recuerda qué bloque salió: así se sabe que no terminó.
- **Un préstamo es un puntero que recuerda de qué préstamo viene.** Cada bloque cuenta cuántos lo leen y quién lo escribe. Al
  cambiarlo se miran también los bloques que lo contienen; al terminar su dueño, lo que posee.
- **Un método en marcha no cuenta como préstamo para nadie más.** Sólo se mira al terminar un dueño. `este` recuerda con qué préstamo
  llegó quien lo llamó, y usa ese permiso.

## 12. Qué queda preparado para el visor

- Toda reserva, lectura, escritura y liberación pasa por un único lugar del gestor.
- Las direcciones, la alineación y el relleno son los de un equipo real de 64 bits, y se repiten en cada
  ejecución.
- La política de asignación es una pieza separada, para poder añadir otras.
- El gestor conoce cuatro medidas: el límite, lo que ha adquirido, lo que está en uso y lo que puede reutilizar.
  Los programas sólo consultan lo que está en uso y su máximo; las demás las mostrará el simulador.

La capacidad, los demás ajustes, el registro de operaciones, la pila, las variables normales y la caché son del
simulador.

## 13. Fuera del alcance

| Mecanismo | Motivo |
| --- | --- |
| Pila, variables normales y caché | Son del visor |
| Elegir la política de asignación o la capacidad, y registrar las operaciones | Son del simulador |
| Estructuras sin gestionar memoria | Es un cambio general del lenguaje, con su propio módulo |
| Enteros de 64 bits, uniones, campos de bits | Poco valor para empezar |
| Hilos | CLRS no tiene concurrencia |
| `Option`, tiempos de vida escritos | Ya existe `NULO`; lo segundo necesita declarar tipos |
