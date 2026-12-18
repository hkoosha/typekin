#!/usr/bin/env bash
# Exports project words under `.idea/` and application-wide words from
# RustRover profiles to `xscript/words/words.txt`, sorted without duplicates.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
words_file="$root/xscript/words/words.txt"

idea_words() {
    if (($# == 0)); then
        return 0
    fi
    { grep -ohE '<w>[^<]*</w>' "$@" || true; } \
        | sed -E 's#^<w>(.*)</w>$#\1#; s/&lt;/</g; s/&gt;/>/g; s/&quot;/"/g; s/&apos;/'"'"'/g; s/&amp;/\&/g' \
        | LC_ALL=C sort -u
}

idea_words_all() {
    local files=()
    if [[ -d "$root/.idea" ]]; then
        mapfile -d '' files < <(find "$root/.idea" -type f -name '*.xml' -print0)
    fi
    idea_words "${files[@]}" "$@"
}

if [[ "${BASH_SOURCE[0]}" == "$0" ]]; then
    profiles=("${XDG_CONFIG_HOME:-$HOME/.config}/JetBrains"
              "$HOME/.var/app/com.jetbrains.RustRover/config/JetBrains"
              "$HOME/Library/Application Support/JetBrains")
    if [[ -n ${APPDATA:-} ]]; then
        profiles+=("$APPDATA/JetBrains")
    fi

    dictionaries=()
    for base in "${profiles[@]}"; do
        for options in "$base"/RustRover*/options; do
            if [[ -f "$options/spellchecker-dictionary.xml" ]]; then
                dictionaries+=("$options/spellchecker-dictionary.xml")
            elif [[ -f "$options/cachedDictionary.xml" ]]; then
                dictionaries+=("$options/cachedDictionary.xml")
            fi
        done
    done
    idea_words_all "${dictionaries[@]}" >"$words_file"
    echo "$(wc -l <"$words_file") words -> $words_file"
fi
