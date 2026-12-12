#!/usr/bin/env bash
# Garde-fou du site : Cloudflare Pages refuse tout fichier de plus de 25 MiB. Échoue, avant le
# déploiement, si un fichier du dossier dépasse la limite choisie (24 MiB par défaut, une marge
# sous la limite de Cloudflare). Usage : check_site_size.sh [dossier] [limite en octets]
set -euo pipefail

dir="${1:-target/site}"
limit="${2:-$((24 * 1024 * 1024))}"

[ -d "$dir" ] || { echo "check_site_size: dossier introuvable : $dir" >&2; exit 2; }

status=0
largest=0
while IFS= read -r -d '' file; do
    size=$(wc -c <"$file")
    size=$((size))
    ((size > largest)) && largest=$size
    if ((size > limit)); then
        printf '::error file=%s::%s pèse %d.%d MiB, au-dessus de la limite de %d MiB (Cloudflare Pages refuse un fichier de plus de 25 MiB)\n' \
            "$file" "$file" $((size / 1048576)) $((size % 1048576 * 10 / 1048576)) $((limit / 1048576)) >&2
        status=1
    fi
done < <(find "$dir" -type f -print0)

if ((status != 0)); then
    echo "check_site_size: fichier(s) trop gros : réduire le wasm du studio (voir harmonium_studio/README.md, « Taille du wasm »)." >&2
    exit 1
fi
printf 'check_site_size: plus gros fichier de %s : %d.%02d MiB (limite %d MiB)\n' \
    "$dir" $((largest / 1048576)) $((largest % 1048576 * 100 / 1048576)) $((limit / 1048576))
