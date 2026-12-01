#!/usr/bin/env bash
set -euo pipefail

mapfile -d '' files < <(git diff --cached --name-only --diff-filter=ACMR -z -- '*.rs')
[ "${#files[@]}" -eq 0 ] && exit 0

# Refuse to run on partially staged files: re-adding would stage unrelated hunks.
mapfile -d '' partial < <(git diff --name-only -z -- "${files[@]}")
if [ "${#partial[@]}" -gt 0 ]; then
    echo "rustfmt: files with unstaged changes, stage or stash them first:" >&2
    printf '  %s\n' "${partial[@]}" >&2
    exit 1
fi

rustfmt --edition 2024 -- "${files[@]}"
git add -- "${files[@]}"
