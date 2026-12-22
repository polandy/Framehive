# 0018 – Hosting on GitHub, CI with GitHub Actions

- Status: accepted
- Implemented: yes
- Date: 2026-10-18

## Context

The repository needs a public home, pull requests and a CI that blocks a merge when
`cargo xtask ci` fails (ADR 0007, ADR 0008). The CI must run on Linux and macOS, the
two primary platforms (ADR 0002). Agents work through the `gh` command line, and the
owner already uses GitHub.

## Decision

1. **The repository is hosted on GitHub** as `polandy/Framehive`, public. The test data
   and review screenshot repositories of ADR 0017 live next to it.
2. **CI is one GitHub Actions workflow**, `.github/workflows/ci.yml`. It runs
   `nix develop --command cargo xtask ci` as its only check, so a local run and a CI run
   are identical. A new check goes into `xtask`, never into the workflow.
3. **It runs on Linux and macOS** (`ubuntu-latest`, `macos-latest`) for every pull
   request and every push to `main`. Both must pass on `main` and on
   release branches. To cut the pull request time, the
   macOS leg runs its steps only on `main` and on `release-please--*` branches; on other
   pull requests it reports success without work, so the required check names stay.
   That skipped leg reports from a Linux runner, because waiting for a hosted macOS
   runner can get the required check cancelled although nothing would have run.
4. **Third-party actions are few and pinned to a commit SHA**, with the version in a
   comment. A tag can be moved by its owner; a commit cannot. Dependabot proposes
   grouped updates for the actions and for Cargo (the workspace and `fuzz/`). A patch or
   minor update merges itself on green CI (`dependabot-auto-merge.yml`); a major update
   stays open and becomes its own task. A new direct dependency stays a reviewed
   decision (ADR 0009). Workflows are linted by `actionlint` and `zizmor` in `xtask ci`.
5. **The workflow has read-only permissions** and does not keep the checkout token.
   The Cargo registry, `target/` and the Nix store are cached, keyed on `flake.lock`,
   `rust-toolchain.toml` and `Cargo.lock` (`flake.nix` for the store). A cache never
   changes a result, only the time. Every run restores, and a run of `ci.yml` saves
   when its key is new, pull requests included: a pull request that changes `Cargo.lock`
   would otherwise rebuild everything on each push. Pull request caches can push older ones
   out of the 10 GB limit; that costs only time, and Actions evicts the least recently used first. The Nix store cache (§6) is still saved only on
   `main`. CI builds without incremental data and with line
   tables only (`CARGO_INCREMENTAL=0`, `CARGO_PROFILE_DEV_DEBUG=line-tables-only`),
   because both made `target/` several times larger and slowed the restore on macOS.
6. **The Nix store is cached with `nix-community/cache-nix-action`**, per OS and
   architecture, with garbage collection down to 4 GB before a save. LibRaw and
   libgphoto2 are overridden in `flake.nix`, so the public cache never has them and
   every run would build them. The shell is built in its own step and kept as a GC
   root, so a restored store holds it. No account or secret is needed.
7. **Security advisories are also checked every night**, by `advisories.yml` running
   `cargo xtask advisories` on `main`. A new RUSTSEC advisory appears without any change
   to the repository; without this run it would turn up as a red check on an unrelated
   pull request. A finding opens an issue with the label `advisory`, or comments on the
   open one, so the workflow alone may write issues.

## Alternatives

- **Codeberg or a self-hosted Forgejo with its own runners:** independent of a large
  vendor, but no hosted macOS runners.
- **A separate workflow step per check:** nicer to read in the web view, but CI and
  `cargo xtask ci` would drift apart.
- **A Nix binary cache service (Cachix, FlakeHub):** faster cold starts, but an extra
  account and secret. The public NixOS cache is enough for now.

## Consequences

- A ruleset protects `main`: changes arrive only through pull requests, both
  `xtask ci` jobs must pass on the latest base, history stays linear (squash or rebase
  merge), and force pushes and deletion are blocked. The owner may bypass it only
  when merging a pull request, so even the owner's token cannot push to `main`
  directly.
- A macOS-only failure is a real bug, like any red CI (ADR 0006).
- A cold run (new `flake.lock`) still builds the shell, which takes a few minutes.
  Later runs restore it from the Actions cache.
