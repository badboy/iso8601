#!/usr/bin/env bash

set -euo pipefail

release_branch="main"
changelog_start="v0.6.1..HEAD"
current_branch="$(git branch --show-current)"

if [ "${current_branch}" != "${release_branch}" ]; then
    echo "can only bump version on ${release_branch}" >&2
    exit 1
fi

command -v convco >/dev/null
command -v cargo-set-version >/dev/null

next_version="$(convco version --bump HEAD)"

cargo set-version "${next_version}"
git add Cargo.toml
git commit -m "chore: bump version"
git tag "v${next_version}"

convco changelog "${changelog_start}" > CHANGELOG.md
git add CHANGELOG.md
git commit -m "chore: changelog"
