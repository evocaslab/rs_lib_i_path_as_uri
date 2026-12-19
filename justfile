# path_as_uri recipes. Run `just` for the list. Prefixes: q- quality, dev- setup, rel- release.

set shell := ["bash", "-euo", "pipefail", "-c"]

[private]
default:
    @just --list

# Full gate: prek hooks (format, lint, tests, docs), then the supply-chain check and the package check.
[group('quality')]
q-check:
    SKIP=pre-commit-update prek run --all-files
    scripts/quality/cargo.sh deny check
    scripts/quality/cargo.sh package --locked --allow-dirty

# Fast loop: prek hooks only (no network).
[group('quality')]
q-fast:
    SKIP=pre-commit-update prek run --all-files

# Run the unit tests and doc tests.
[group('quality')]
q-test *args:
    scripts/quality/cargo.sh test --locked {{ args }}

# Supply chain: RustSec advisories, licenses, bans, sources (fetches the advisory database).
[group('quality')]
q-deny:
    scripts/quality/cargo.sh deny check

# Scan the whole git history for leaked secrets (gitleaks; monthly and when adopting).
[group('quality')]
q-secrets:
    prek run gitleaks-history --hook-stage manual --all-files

# Install the git hook (once per clone).
[group('dev')]
dev-hooks:
    prek install

# Upgrade dependencies in Cargo.lock (read the diff; run q-check after).
[group('dev')]
dev-update:
    scripts/quality/cargo.sh update

# Fail unless the tag (default: HEAD's tag) equals the Cargo.toml version and the changelog has that section.
[group('release')]
rel-check tag="":
    #!/usr/bin/env bash
    set -euo pipefail
    tag="{{ tag }}"
    [[ -n "$tag" ]] || tag="$(git describe --exact-match --tags HEAD)"
    version="$(scripts/quality/cargo.sh metadata --no-deps --format-version 1 | jq -r '.packages[0].version')"
    if [[ "$tag" != "v$version" ]]; then
        echo "tag $tag differs from Cargo.toml version $version" >&2
        exit 1
    fi
    grep -q "^## \[$version\]" CHANGELOG.md || { echo "CHANGELOG.md has no section for $version" >&2; exit 1; }
    echo "ok: $tag"

# Before a release, on the release branch: the gate, version and changelog, a publish dry run, a free tag.
# Publishes nothing: landing the version on main does (release.yml).
[group('release')]
release version: q-check (rel-check ("v" + version)) rel-dry-run
    #!/usr/bin/env bash
    set -euo pipefail
    tags="$(git ls-remote --tags origin "refs/tags/v{{ version }}")"
    if [[ -n "$tags" ]]; then
        echo "v{{ version }} is already tagged: bump the version" >&2
        exit 1
    fi
    echo "ok: v{{ version }} is ready; landing it on main publishes it (release.yml)"

# Dry-run of the publish (no upload).
[group('release')]
rel-dry-run:
    scripts/quality/cargo.sh publish --dry-run --locked
