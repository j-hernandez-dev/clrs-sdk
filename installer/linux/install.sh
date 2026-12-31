#!/bin/sh
# Instala CLRS SDK sólo para quien lo ejecuta, sin permisos de administrador:
#   - los programas, en ~/.local/share/clrs-sdk;
#   - la orden clrs, como un enlace en ~/.local/bin.
# No cambia ningún archivo de configuración. Para quitarlo: sh ~/.local/share/clrs-sdk/desinstalar.sh
#
# La variable CLRS_SDK indica otra carpeta para los programas.
set -eu

# Lo que se instala. Es la misma lista que en uninstall.sh.
files="bin/clrs-console bin/clrs-gui bin/clrs LICENCIAS.txt LEEME.txt desinstalar.sh"

fail() {
    printf '%s\n' "$1" >&2
    exit 1
}

main() {
    # Puede estar escrita con una barra al final.
    HOME=${HOME%/}
    source=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
    target=${CLRS_SDK:-${XDG_DATA_HOME:-$HOME/.local/share}/clrs-sdk}
    commands=$HOME/.local/bin

    [ "$(uname -s) $(uname -m)" = "Linux x86_64" ] ||
        fail "CLRS SDK es para Linux de 64 bits (x86-64), y este equipo es $(uname -s) $(uname -m)."
    case $target in
        /*) ;;
        *) fail "CLRS_SDK tiene que ser una ruta completa." ;;
    esac
    version=$("$source/bin/clrs" --version 2>/dev/null) ||
        fail "CLRS SDK no se puede abrir en este sistema. Necesita Ubuntu 22.04, Debian 12, Fedora 36 o uno posterior."

    # Sólo se instala sobre una versión anterior: lo demás no es suyo.
    if [ -e "$target" ] && [ ! -f "$target/desinstalar.sh" ] && [ -n "$(ls -A -- "$target")" ]; then
        fail "La carpeta $target ya tiene otras cosas. Indica otra con la variable CLRS_SDK."
    fi

    # Se copia todo con otro nombre y se cambia al final: si no cabe, la versión anterior sigue como estaba.
    mkdir -p -- "$target/bin" || fail "No se pudo crear la carpeta $target."
    for file in $files; do
        cp -- "$source/$file" "$target/$file.new" || {
            for copied in $files; do rm -f -- "$target/$copied.new"; done
            rmdir -- "$target/bin" "$target" 2>/dev/null || true
            fail "No se pudo escribir en $target."
        }
    done
    for file in $files; do
        mv -f -- "$target/$file.new" "$target/$file"
    done

    mkdir -p -- "$commands"
    if [ -e "$commands/clrs" ] && [ ! -L "$commands/clrs" ]; then
        printf '%s\n' "Ya hay otro programa en $commands/clrs, y no se ha tocado." "El de CLRS SDK es $target/bin/clrs."
        exit 0
    fi
    ln -sfn -- "$target/bin/clrs" "$commands/clrs"

    printf '%s\n' "Se instaló $version en $target." ""
    explain_terminal
    printf '%s\n' "" "Para quitarlo:" "  sh \"$target/desinstalar.sh\""
}

# Dice cómo usar la orden desde una terminal.
explain_terminal() {
    case ":$PATH:" in
        *":$commands:"*)
            printf '%s\n' "Ya se puede usar:" "  clrs --version"
            return
            ;;
    esac
    # Muchos sistemas añaden esa carpeta al entrar, si ya existe.
    if grep -qs '\.local/bin' "$HOME/.profile" "$HOME/.bash_profile" "$HOME/.zprofile" /etc/profile; then
        printf '%s\n' "Cierra la sesión y vuelve a entrar para usar la orden clrs."
    else
        # shellcheck disable=SC2016 # La persona copia la línea tal cual.
        printf '%s\n' "Tu terminal no busca programas en ~/.local/bin. Añade esta línea al final de ~/.profile y vuelve a entrar:" \
            '  export PATH="$HOME/.local/bin:$PATH"'
    fi
    # shellcheck disable=SC2016
    printf '%s\n' "" "Para usarla ya, sólo en esta terminal:" '  export PATH="$HOME/.local/bin:$PATH"'
}

main
