#!/bin/sh
# Instala CLRS SDK en un Linux recién instalado, lo usa y lo quita. Se ejecuta dentro de un contenedor, como una persona sin permisos:
#   clean-system.sh <carpeta con el paquete ya extraído>
set -eu

package=$1
HOME=$(mktemp -d)
export HOME
cd "$HOME"

check() {
    description=$1
    shift
    "$@" || {
        echo "Falla: $description" >&2
        exit 1
    }
    echo "✓ $description"
}

sh "$package/instalar.sh"
PATH="$HOME/.local/bin:$PATH"
check "la terminal encuentra clrs" clrs --version
printf 'x = 0\nleer x\nescribir "Doble:", x * 2\n' > doble.clrs
check "ejecuta un programa" sh -c 'echo 21 | clrs doble.clrs | grep -q "Doble: 42"'
clrs exportar doble.clrs > /dev/null
check "exporta un ejecutable, que funciona" test "$(echo 21 | ./doble)" = "> Doble: 42"
sh "$package/instalar.sh" > /dev/null
check "se vuelve a instalar" clrs --version
sh "$HOME/.local/share/clrs-sdk/desinstalar.sh"
check "no queda su carpeta" test ! -e "$HOME/.local/share/clrs-sdk"
check "no queda la orden" test ! -L "$HOME/.local/bin/clrs"
check "lo exportado sigue funcionando sin él" test "$(echo 21 | ./doble)" = "> Doble: 42"
