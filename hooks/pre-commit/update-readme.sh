#!/usr/bin/env bash
set -euo pipefail

cd "$(git rev-parse --show-toplevel)"

# Nothing to do unless README.md has staged changes.
git diff --cached --quiet -- README.md && exit 0

# Refuse partially staged README: re-adding would stage unrelated hunks.
if ! git diff --quiet -- README.md; then
    echo "update-readme: README.md has unstaged changes, stage or stash them first" >&2
    exit 1
fi

python3 hooks/update_readme_results.py
git add -- README.md
