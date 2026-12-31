#!/bin/sh
# Quita CLRS SDK: sus programas y la orden clrs. Los programas que hayas escrito o exportado no se tocan.
set -eu

# Lo que se instaló. Lo que haya puesto la persona en su carpeta se queda.
files="bin/clrs-console bin/clrs-gui bin/clrs LICENCIAS.txt LEEME.txt desinstalar.sh"

# Todo va en una función: así ya se leyó entero cuando se borra.
main() {
    folder=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
    link=${HOME%/}/.local/bin/clrs

    if [ ! -x "$folder/bin/clrs" ] || [ -e "$folder/instalar.sh" ]; then
        printf '%s\n' "En $folder no hay ninguna instalación de CLRS SDK." >&2
        exit 1
    fi
    # Se mira a qué archivo lleva, y no cómo está escrito: puede llegar por otro camino.
    if [ -L "$link" ] && [ "$link" -ef "$folder/bin/clrs" ]; then
        rm -f -- "$link"
    fi
    cd /
    for file in $files; do
        rm -f -- "$folder/$file"
    done
    rmdir -- "$folder/bin" "$folder" 2>/dev/null || true

    if [ -e "$folder" ]; then
        printf '%s\n' "CLRS SDK ya no está instalado. En $folder quedan archivos que no eran suyos."
    else
        printf '%s\n' "CLRS SDK ya no está instalado."
    fi
}

main
exit
