# Develop path_as_uri

Tools ([all needs](needs.md)): [just](https://just.systems), [prek](https://github.com/j178/prek), Rust via rustup (the toolchain is pinned in
`rust-toolchain.toml`), [cargo-deny](https://github.com/EmbarkStudios/cargo-deny),
[dossier](https://github.com/evocaslab/dossier) (`uv tool install evocaslab-dossier`).

```shell
just dev-hooks   # install the git hook (once per clone)
just q-check     # the full gate: hooks (fmt, clippy, tests, docs), cargo deny, cargo package
just release X.Y.Z  # before a release: the gate and release checks; publishes nothing
just             # all recipes
```

`README.md` links by relative path; crates.io gets the generated `README.registry.md`, with absolute links of the
version's tag. After a change to the README or the version, run `dossier registry --write` (the `dossier` hook of the
gate fails on a stale copy).

Release: a pull request that moves `[Unreleased]` in [CHANGELOG.md](../CHANGELOG.md) to the new version and bumps
`Cargo.toml` (and with it `Cargo.lock`; the checks run with `--locked`). When it lands on `main`, `.github/workflows/release.yml` sees the untagged version, runs the checks
(including `cargo semver-checks`), publishes to crates.io by trusted publishing, and creates the `vX.Y.Z` tag and the
GitHub release from the changelog. Rules for contributors and agents: [AGENTS.md](../AGENTS.md).

CI (`.github/workflows/ci.yml`) runs on every pull request: the prek gate (format, clippy, tests, rustdoc, zizmor,
markdownlint, gitleaks), a `bash -n` parse of the scripts under bash 3.2, tests and clippy on Linux and Windows, a
check on the MSRV, `cargo deny` and a publish dry run. The tests include property tests (proptest) over generated
paths. macOS tests and clippy run every night and before a release (`.github/workflows/nightly-macos.yml`), not on
pull requests.
