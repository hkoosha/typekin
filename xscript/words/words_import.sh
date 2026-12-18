#!/usr/bin/env bash
# Adds the words of `xscript/words/words.txt` that no IntelliJ dictionary under
# `.idea/` holds yet to the project dictionary,
# `.idea/dictionaries/project.xml`, keeping its words sorted. Close the
# project in IntelliJ first: an open IDE may overwrite the file with the
# dictionary it holds in memory.
set -euo pipefail

source "$(dirname "${BASH_SOURCE[0]}")/words_export.sh"

dict="$root/.idea/dictionaries/project.xml"

missing="$(
    LC_ALL=C comm -23 \
        <(grep -v '^[[:space:]]*$' "$words_file" | LC_ALL=C sort -u) \
        <(idea_words_all)
)"
if [[ -z "$missing" ]]; then
    echo "no missing words in $dict"
    exit 0
fi

project=()
if [[ -f "$dict" ]]; then
    mapfile -t project < <(idea_words "$dict")
fi

mkdir -p "$(dirname "$dict")"
{
    echo '<component name="ProjectDictionaryState">'
    echo '  <dictionary name="project">'
    echo '    <words>'
    { printf '%s\n' "$missing"; printf '%s\n' "${project[@]}"; } \
        | grep -v '^$' \
        | LC_ALL=C sort -u \
        | sed -E 's/&/\&amp;/g; s/</\&lt;/g; s/>/\&gt;/g; s#.*#      <w>&</w>#'
    echo '    </words>'
    echo '  </dictionary>'
    printf '</component>'
} >"$dict"

echo "$(printf '%s\n' "$missing" | wc -l) words added to $dict"
