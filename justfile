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

# Dry-run of the publish (no upload). The real publish runs from main in CI (release.yml).
[group('release')]
rel-dry-run:
    scripts/quality/cargo.sh publish --dry-run --locked

# With a version (X.Y.Z) it also runs rel-check and fails when the tag exists.
# It never tags or publishes: release.yml does that from main.
# Release preflight: the full gate, then a publish dry run (optional X.Y.Z: also version and tag checks).
[group('release')]
release version="": q-check rel-dry-run
    #!/usr/bin/env bash
    set -euo pipefail
    version="{{ version }}"
    if [[ -n "$version" ]]; then
        just rel-check "v$version"
        tags="$(git ls-remote --tags origin "refs/tags/v$version")"
        if [[ -n "$tags" ]]; then
            echo "v$version is already tagged: bump the version" >&2
            exit 1
        fi
    fi
    echo "ready: land the version-bump pull request; release.yml tags and publishes from main"
