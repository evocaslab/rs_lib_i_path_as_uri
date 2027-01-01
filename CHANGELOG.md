# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project follows
[Semantic Versioning](https://semver.org/) (while `0.x`: a breaking change bumps the minor version).

## [Unreleased]

### Changed

- The crate page shows `README.registry.md`, generated from `README.md` with links that point at the release tag.

### Fixed

- README: the example notes that Windows paths need a drive or UNC prefix (a leading `/` alone is not absolute on Windows).
- README and docs: document all cases where `get_path_as_uri_string` panics (and `Url::from_file_path` fails on Windows), remove the inaccurate 260-character and null-byte claim from `PathAsUriError`, clarify the panic message, and list `dossier` in the dev tools and `needs.yaml`.

## [0.2.0] - 2026-12-23

### Changed

- README: a light and dark banner with the crate's mark, built from `brand/`.
- README: a maturity line and a docs map with links to the decision records and the security policy.
- The repository moved from `Alirex` to `evocaslab` (GitHub redirects the old URLs): `repository` in `Cargo.toml`,
  the README badge and the links name the new owner, and the crates.io trusted publisher must name owner `evocaslab`.
- Git history rewritten on 2026-11-28 to replace a personal commit e-mail: every commit SHA changed, and the tags
  `v0.0.1` to `v0.1.1` keep their names but point at the rewritten commits. Published crates on crates.io are
  unchanged; a `git` dependency pinned by `rev` needs the tag instead. A clone from before that date needs
  `git fetch --force --tags` and a reset of `main`.

- **Breaking:** public functions now return `PathAsUriError` (a thiserror enum) instead of
  `anyhow::Error`, so callers can match on the failure without depending on `anyhow`. Its one variant,
  `NotAbsolute`, carries the path (`PathBuf`); the enum is `#[non_exhaustive]`.
- Releases are automatic: a version bump that lands on `main` is checked (tests, `cargo semver-checks`, publish dry
  run), published to crates.io by trusted publishing, tagged, and gets a GitHub release from this changelog. A
  `vX.Y.Z` tag pushed by hand no longer starts a release.

### Added

- Property tests (proptest): every generated absolute path round-trips through the URI string, the URI is a clean
  `file://` URI, the three functions agree, and every relative path is an error naming it. Unit tests for reserved
  characters (`#`, `?`, `%`), non-ASCII names, the root folder, the empty path and, on Windows, UNC and drive-less
  paths. A doc example on `PathAsUriError`.
- CI runs clippy on Linux, macOS and Windows, so platform-only code is linted too.

### Security

- The `url` requirement is now `2.5.9`, the first release without
  [RUSTSEC-2026-0592](https://rustsec.org/advisories/RUSTSEC-2026-0592) (stack overflow in `Url::origin()` on nested
  `blob:` URLs).

### Added

- README states maturity and links the decision records and security policy

## [0.1.1] - 2026-10-25

### Changed

- Crate documentation on docs.rs: an overview, `# Errors` / `# Panics` sections and tested examples on every function.
- The error message prints the path with `Display` (`Path: '/rel/path'`) instead of `Debug` (`Path: '"/rel/path"'`).
- `get_path_as_uri_string` is `#[must_use]`.
- Dependency requirements relaxed to `anyhow = "1.0"` and `url = "2.5"`; `rust-version = "1.85"` (edition 2024) is now
  declared in `Cargo.toml`.
- The package contains only the sources, README, LICENSE and CHANGELOG.

### Fixed

- The README example did not compile (`PathBuf::new` takes no argument).
- The tests passed only on Unix; they now run on Windows too.

## [0.1.0] - 2025-04-20

First release on crates.io. Its source is the commit tagged `v0.0.1` (that tag was made before the version was set to
`0.1.0`); the tag `v0.1.0` points to the same commit.

[Unreleased]: https://github.com/evocaslab/rs_lib_i_path_as_uri/compare/v0.2.0...HEAD
[0.2.0]: https://github.com/evocaslab/rs_lib_i_path_as_uri/compare/v0.1.1...v0.2.0
[0.1.1]: https://github.com/evocaslab/rs_lib_i_path_as_uri/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/evocaslab/rs_lib_i_path_as_uri/releases/tag/v0.1.0
