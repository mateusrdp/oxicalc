#!/usr/bin/env bash
# Print the notices of every crate linked into the program, which their licences
# require to be passed on. Identical texts are printed once.
#   packaging/licenses.sh [<package> <target>]
set -euo pipefail

sources=${CARGO_HOME:-$HOME/.cargo}/registry/src
declare -A printed

while read -r name version license; do
    [[ $name == oxicalc-* ]] && continue
    crate=$(compgen -G "$sources/*/$name-${version#v}")
    printf '%s %s (%s)\n' "$name" "$version" "$license"
    while read -r -d '' file; do
        hash=$(sha256sum < "$file")
        [[ -v printed[$hash] ]] && continue
        printed[$hash]=1
        printf '\n---- %s\n\n' "$name ${file##*/}"
        cat "$file"
        printf '\n----\n\n'
    done < <(find "$crate" -type f \
        \( -iname 'license*' -o -iname 'licence*' -o -iname 'copying*' -o -iname 'notice*' \
           -o -path '*/LICENSES/*' \) \
        -print0 | sort -z)
done < <(cargo tree --locked -p "${1:-oxicalc-app}" ${2:+--target "$2"} -e normal --prefix none -f '{p} {l}' |
    sed -E 's/ \((proc-macro|\*)\)//g' | sort -u)
