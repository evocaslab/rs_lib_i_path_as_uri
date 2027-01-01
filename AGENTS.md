# path_as_uri: instructions for AI agents

`path_as_uri` (crates.io) is a small Rust library: absolute path to a `file://` URI string, via the `url` crate. Public
API: `get_path_as_uri_or_error`, `get_path_as_uri_string_or_error`, `get_path_as_uri_string` (`src/lib.rs`, tests in
`src/tests.rs`). Edition 2024, MSRV in `Cargo.toml`, toolchain pinned in `rust-toolchain.toml`.

- `README.registry.md` (what crates.io shows, and the README doc test) is generated: after editing `README.md` or the
  version run `dossier registry --write`; README links to files of this repo stay relative. The `dossier` hook runs
  `dossier check`.
- The README is the front door: it starts with how to run the repo and is updated in the same commit as any change to a command, recipe, config key, check or layout; run its Quick start once before landing ([HQ docs-match-code](https://github.com/evocaslab/hq/blob/main/practices/docs-match-code.md#the-readme-is-the-front-door)).

## Commands

[just](https://just.systems) is the entry point (`just` lists recipes).

- `just q-check`: the full gate. It must pass before committing: prek hooks (rustfmt, clippy with `-D warnings`, tests and
  doc tests, rustdoc with `-D warnings`, markdownlint, prettier, zizmor, gitleaks, justfile format), then `cargo deny
check` and `cargo package`. `just q-fast`: hooks only, no network. `just q-test`: tests.
- `just dev-hooks` installs the git hook. `just q-secrets`: gitleaks over the whole history.
- Prek fixers rewrite files; run the gate again until it passes. Never commit a bump of the `pre-commit-update` hook unasked.

## Rules

- Lints are `warn` in `Cargo.toml [lints]` (clippy `pedantic`, `nursery` and `cargo` groups plus picked restriction
  lints: no `unwrap`/`expect`/`panic!`/`unreachable!`/`dbg!`/`print!`) and the gate makes them errors. Fix the finding;
  suppress only with `#[expect(lint, reason = "...")]` on the smallest item, never `#[allow]`.
  [rust-service lints](https://github.com/evocaslab/hq/blob/main/practices/rust-service.md#lints),
  [lint-strictness](https://github.com/evocaslab/hq/blob/main/practices/lint-strictness.md)
- Change repo files with the Edit and Write tools, never `cat >`, `sed -i` or a heredoc through Bash: the command guard
  denies them and every denial costs a turn. For a change in many files, Write a script and run it. Reasons:
  [practices/agent-instructions.md](https://github.com/evocaslab/hq/blob/main/practices/agent-instructions.md).
- Conformance: edit-rule-present, dev-flow
- Development flow: this repo follows [HQ dev-flow](https://github.com/evocaslab/hq/blob/main/practices/dev-flow.md)
  (kind: library published to crates.io; no T1; release by `release.yml`, tag `vX.Y.Z`); its path
  is the Atlas model `docs/architecture/dev-flow/`, updated with any change to a hook, workflow or release step.
- T0 commit: the `prek` commit hooks. T1 push: none. T2 landing: a pull request with the required check `gate`. T3 after
  merge: `ci.yml` and `release.yml` on `main` (the latter publishes an untagged version). T4 nightly: `nightly.yml` (hooks, cargo-deny and a history secret scan, daily)
  and `nightly-macos.yml` (macOS tests and clippy, daily and before a release). A red T3 or T4 blocks a deploy and a release tag, never a landing.
- A refusal at commit or landing is fixed at its cause on the branch, then run again. Never `--no-verify` or `SKIP=`,
  never a hand-written push to main; a weakened gate needs a `Gate-change:` line.
- WIP is committed and pushed to the work branch too. An unlanded or WIP branch merges `origin/main` first, then
  continues, and lands only by the dev flow.
- Every public function documents `# Errors` / `# Panics` and has a doc test; the gate builds docs with warnings as errors.
  Tests must pass on Linux, macOS and Windows (CI runs Linux and Windows; macOS runs nightly and before a release).
- Dependencies: caret requirements, `cargo update` in its own commit with the lock diff read; `cargo deny check` is clean.
  Dependabot has a 7-day cooldown. [tooling-and-deps](https://github.com/evocaslab/hq/blob/main/practices/tooling-and-deps.md),
  [supply-chain-security](https://github.com/evocaslab/hq/blob/main/practices/supply-chain-security.md)
- GitHub Actions are pinned to a full commit SHA with a `# vX.Y.Z` comment; workflows start with `permissions: contents: read`.
- `.idea/` is tracked selectively (see `.gitignore`).
  [gitignore-and-ide](https://github.com/evocaslab/hq/blob/main/practices/gitignore-and-ide.md)
- Every user-visible change gets a line under `[Unreleased]` in `CHANGELOG.md`.
  [quality-gate](https://github.com/evocaslab/hq/blob/main/practices/quality-gate.md)

## Release

Version lives only in `Cargo.toml`. SemVer (while `0.x`: breaking or feature = minor, fix = patch). Releases are
automatic: a release is a pull request that moves `[Unreleased]` in `CHANGELOG.md` to `## [X.Y.Z] - date`, bumps
`Cargo.toml` and `Cargo.lock` (then `dossier registry --write`), and lands on `main` with green CI. On every push to `main`, `release.yml` checks whether
`vX.Y.Z` is tagged; if not, it runs `just rel-check`, the tests, `cargo semver-checks` (the bump must match the API
change against the last crates.io release) and a publish dry run, then `cargo publish` by crates.io trusted publishing
(environment `release`), then creates the tag and the GitHub release from the changelog section. Never tag or publish
by hand (`just release`, the gate plus a dry run, only); a version that is already tagged is never released again.
Before the release pull request, run `just release X.Y.Z` on its committed branch: it adds `rel-check` and a free-tag
check to the preflight.
[releases-and-versions](https://github.com/evocaslab/hq/blob/main/practices/releases-and-versions.md)

- `needs.yaml` states what the repo needs per context; add a need in the same commit that introduces it.
  `needs` is an installed app (`evocaslab-needs`, pinned where the hooks call it); `docs/needs.md` is generated by
  `needs render` (between the markers, wrapped in prettier-ignore).
  [HQ needs-by-context](https://github.com/evocaslab/hq/blob/main/practices/needs-by-context.md)

## Reasoning

- To find HQ practices or backlog items, call the `hq` MCP tools first (`practices_for`, `practices_get`,
  `practices_search`, `backlog_list`, `backlog_get`; load them with ToolSearch `hq`); fall back to the HQ checkout's
  files and `just` when the server is not connected.
  [Reasoning](https://github.com/evocaslab/hq/blob/main/practices/agent-instructions.md#use-the-mcp-for-practices-and-tasks).

Shared best practices and the reasons behind these rules: <https://github.com/evocaslab/hq/tree/main/practices>

## Tasks live in HQ

This repo keeps no `docs/backlog/B-*.md` files: its tasks live in HQ's backlog (`backlog_repo.source = hub`,
exported at `92a5c5f9ed358440ec7dc14f5e48dd76ba06e7bf`). Pick, claim, note, file and close them with the `hq` MCP (`backlog_next`,
`backlog_file`, `backlog_done`) or `hq backlog`; the `no-backlog-files` hook refuses an item file. The old
text of an item: `git show 92a5c5f9ed358440ec7dc14f5e48dd76ba06e7bf:docs/backlog/<id>.md`. Practice: `tasks-in-hq` in HQ's
`practices/` (no link: HQ is private and this file may be public).
