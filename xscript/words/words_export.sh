#!/usr/bin/env bash
# Collects the custom words added to IntelliJ's spell-checker dictionaries
# (every `<w>word</w>` under `.idea/`, e.g. `.idea/dictionaries/*.xml`) into
# `xscript/words/words.txt`, sorted and without duplicates.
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
    idea_words "${files[@]}"
}

if [[ "${BASH_SOURCE[0]}" == "$0" ]]; then
    idea_words_all >"$words_file"
    echo "$(wc -l <"$words_file") words -> $words_file"
fi
