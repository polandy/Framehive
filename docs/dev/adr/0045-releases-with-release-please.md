# 0045 – Releases with release-please

- Status: accepted
- Implemented: yes
- Date: 2026-11-10

## Context

The owner asked for the first release, 0.1.0, and for a release process that needs no
hand-made steps. Every commit on `main` is already a Conventional Commit, because pull
requests are squash-merged with a Conventional Commit title (`docs/dev/pull-requests.md`).
Until now `CHANGELOG.md` was written by hand in the Keep a Changelog format, and ADR 0038
§3 made a changed public API snapshot require a `CHANGELOG.md` change.

The workspace has one version, `workspace.package.version` in `Cargo.toml`; every member
inherits it, so `Cargo.lock` holds the same version for each member.

## Decision

### 1. release-please writes versions, tags and the changelog

The workflow `.github/workflows/release-please.yml` runs
`googleapis/release-please-action` v5, pinned to a commit (ADR 0018), on every push to
`main`. It keeps a release pull request open with the next version and the changelog
entry built from the commits since the last release. Merging that pull request tags
`v<version>` and creates the GitHub release. The token is a GitHub App token
(`RELEASE_APP_ID`, `RELEASE_APP_PRIVATE_KEY`), so CI runs on the release pull request.
Without the secrets the workflow fails instead of falling back to `GITHUB_TOKEN`, whose pull requests start
no CI and leave the required checks pending.

### 2. One version for the workspace

`release-please-config.json` uses the `simple` release type for the repository root,
because the `rust` release type only handles a `[package]` manifest, not a virtual
workspace. TOML extra files carry the version: `$.workspace.package.version` in
`Cargo.toml`, and `$.package[?(!@.source)].version` in `Cargo.lock`, which matches
exactly the workspace members, since only path packages have no `source`. The lock file
stays consistent with `cargo --locked`. `fuzz/Cargo.lock` (ADR 0037 §2) holds the same
path crates and is bumped the same way, except for `metadata-fuzz`, which keeps its own
version. release-please compares a parsed value, so that filter reads `@.name.value`.
`cargo xtask ci` fails on a stale fuzz lock. Before 1.0 a feature bumps the patch version and
a breaking change the minor version.

### 3. The changelog belongs to release-please

From 0.1.0 on, nobody edits `CHANGELOG.md` by hand. A user-visible change is a `feat`
or `fix` commit (or `perf`, `revert`, or breaking with `!`), and its subject becomes the
entry. This replaces ADR 0038 §3: a changed public API snapshot needs such a commit
since the base (the pull request title counts too), not a `CHANGELOG.md` change. CI
enforces it; a local run only warns, because the commit may not be written yet.

### 4. The first release is 0.1.0

`Cargo.toml` already says 0.1.0, and there is no tag. The config pins the release with
`release-as: 0.1.0`. The hand-written notes become the `[0.1.0]` section, and
`skip-changelog: true` keeps release-please from adding a second, generated 0.1.0
section above them. The GitHub release of 0.1.0 lists every `feat` and `fix` commit since
the start; a `bootstrap-sha` would shorten it but leaves no user-facing commit, and
release-please opens no release pull request without one. Both settings were removed
after the 0.1.0 release, so later versions and changelog sections come from the commits.

### 5. Each release is built with Nix, and nothing is uploaded

Owner decision of 2026-11-19 (issue #132): Nix stays the only install channel. The
workflow `.github/workflows/release.yml` runs on every published release, builds the
tag with `nix build` on Linux and macOS, and runs `framehive --help` and
`framehive --version`, which must name the tagged version. It uploads no assets: the
binary links LibRaw and libgphoto2 dynamically, so a file outside the Nix store would
need bundled native libraries and their licences. The documented install is
`nix profile install github:polandy/Framehive/v<version>`. The same build also runs on
a pull request that changes the flake, the Nix patches or the toolchain, so a broken
release build shows before the tag. Like `fuzz.yml`, it is not a required check and
runs `nix build` around the Nix shell, not inside it, so it stays outside
`cargo xtask ci` (ADR 0018 §2). The release profile sets `strip = "symbols"`.

## Alternatives

- *One release-please package per crate with the `cargo-workspace` plugin*: 29 versions
  and tags for one program whose crates are never published. Rejected.
- *Keep the hand-written changelog*: every pull request touches the same section, which
  conflicts between parallel branches, and the release still needs a manual version bump
  and tag. Rejected.
- *Release assets built with Nix* (`nix bundle` for Linux, a relinked macOS tarball,
  `SHA256SUMS`): serves users without Nix, but needs the native library licences shipped
  and a test on a clean machine. Deferred until there is a first outside user.
- *Homebrew tap and AUR package*: maintenance on every release. Rejected for now.
- *Let release-please write 0.1.0 into `CHANGELOG.md` from all commits*: duplicates the
  curated notes with over a hundred raw commit subjects. Rejected.

## Consequences

- The pull request title is the changelog entry, so it must say what changed for the
  user.
- Between this decision and the 0.1.0 release, user-visible changes appear only in the
  release pull request and the GitHub release, not in `CHANGELOG.md`.
- A release is merging the release pull request; `docs/dev/pull-requests.md` §8 describes it.
