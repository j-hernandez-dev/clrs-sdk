# Change Log

All notable changes to CLRS SDK will be documented in this file. The changes of the VS Code extension are in
[its own repository](https://github.com/j-hernandez-dev/clrs-kit-esp/blob/main/CHANGELOG.md).

## [Unreleased]

First version, 4.0.0-beta.1.

- Added thousands of reference programs with their exact results. The SDK is tested against them.
- The SDK reads CLRS programs: tokens, indentation, grammar and syntax tree. Its error messages, in Spanish, say what was expected and recognize the most common mistakes.
- The SDK links the files of a program and finds its errors before running it: names, scopes, calls, arrays, pointers, structures, methods and the rules of every library. It analyzes 1,000 lines in about 3.5 ms.
- The SDK compiles programs to CLRS bytecode and runs them on its own virtual machine, CLRS VM. It starts in about 12 ms. The bytecode is described in `docs/bytecode.md`.
- The SDK runs the 59 functions of `clrs.lib.std`. Mathematical functions give the same last digit on every computer, and `Ordenar` always uses Spanish alphabetical order.
- The SDK runs `clrs.lib.mem`: manual memory, structures and methods, ownership, loans and shared blocks. Every misuse is an error that says what happened and on which lines, and a program that ends without releasing its memory gets a notice.
- **A field can be another structure**, also one of an included file: `nacimiento: Fecha`. It goes inside, so `Reservar(Persona)` already reserves its `Fecha`, and `p.nacimiento.dia = 5` and `p.nacimiento.Mostrar()` use it. `f = p.nacimiento` gives a pointer to that part, and `CopiarMemoria` copies it whole. No structure can contain itself; lists and trees still use `Puntero`. Completion, explanations, renaming, memory warnings and the debugger follow what goes inside. Reaching such a field costs the same as reaching any other.
- The SDK runs `clrs.lib.tst` and measures coverage: every assertion, `AfirmarError`, test cases, time limits and covered points. A file with hundreds of tests runs in one process.
- The SDK follows a program step by step: it records its steps and can stop it at breakpoints, with conditions, hit counts and log messages, or step by step. While stopped, it shows its variables, calls and memory. A program compiled to run normally carries none of this.
- The SDK runs `clrs.lib.gui` with its own windows: 48 components, their events and their dialogs, on Windows and Linux. It draws them with one design in light and dark, reads them to screen readers, and opens in less than half a second. A long calculation does not freeze the window. File dialogs are the ones of the system.
- Among them, `SelectorColor` chooses a color from a panel or by its code. `BotonMenu` opens a list of actions anywhere in a window. `BarraEstado` tells what is happening at the bottom of the window. `Medidor` shows a value within a range and warns, with an icon and a color, when it leaves the good zone. A program that has its own function with one of these names keeps using it.
- The `clrs` command runs, tests, compiles and exports programs from the terminal: `clrs programa.clrs`, `clrs probar`, `clrs compilar`, `clrs exportar` and `clrs bytecode`. A small program starts in about 12 ms.
- `clrs exportar` creates an executable that works on a computer with nothing installed: about 2 MB for a console program and 17 MB for one with windows. It carries the license notices of everything inside it, shown with `--licencias`. On Windows, a program with windows does not open a console.
- `clrs lsp` is a language server: any editor that speaks LSP gets help with CLRS. That covers errors and warnings, completion, explanations, signatures, parameter names, navigation, call hierarchy, renaming, formatting, corrections and colors, also while a program is half written. In a file of 1,000 lines it answers in 3 to 10 ms. It also gives the syntax tree and the errors of a program or of some of its lines, the function of each line, the tests of a file and the catalog of the libraries.
- The help of a function starts with its signature: `Función Longitud(estructura) → Número`, `Procedimiento Mostrar(x)` or `Método Persona.Crecer(n) → Lógico`. For the functions of a program, the SDK works out what each one returns from what it stores and from its calls, also while the program has errors, and says where it is defined.
- `clrs dap` is a debug adapter: any editor that speaks DAP can debug CLRS programs. That covers breakpoints with conditions, hit counts and log messages, stepping, pausing, calls, variables, memory, test files and programs with windows. The program runs in a terminal of the editor or, if it cannot open one, writes and reads in the debug console. It can also report the steps of a program and the result, coverage and steps of each test, and how the program ended.
- The SDK has an installer for Windows and another for Linux. Both install only for the current user, without administrator rights, say what they will change before doing it, can update while an editor is using `clrs`, and remove everything they added. GitHub builds the packages, installs, uses and removes them on both systems, and prepares each release as a draft with its SHA-256 sums. The first version is 4.0.0-beta.1.
- In the SDK, a program with windows can be paused while it waits for a person, and each answer to an event keeps its own calls and variables.
- Memory warnings show where the block was released, moved or lent.
- `EstablecerIconoAplicacion("logo.png")` gives a program its own icon: in its windows, in the taskbar and, on Windows, in the executable that `clrs exportar` creates, which carries the picture inside. It takes PNG, JPEG, GIF, BMP, ICO or SVG of any size and fits it to each place. A file that cannot be used leaves the icon of CLRS. `ObtenerIconoAplicacion` returns the one in use, or `NULO`. `Imagen` also opens ICO files.
- `EstablecerTema` takes `"sistema"` (the default), `"claro"` or `"oscuro"`, and `ObtenerTema` returns one of them.
- `clrs` and the installer carry the logo; the programs that people export, and their windows, carry only its hexagon, so they are not taken for the SDK.
- The rules of the language and of its libraries for windows, tests and memory are documented in `docs/`.
