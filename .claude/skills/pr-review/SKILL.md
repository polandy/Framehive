---
name: pr-review
description: Risk-tiered review of one Framehive pull request against CLAUDE.md, its specs and the architecture — tests against the diff, CI (fix failures), branch freshness — posted as one PR comment. Use when asked to review a PR by number or branch.
argument-hint: <PR number, branch or "local diff">
context: fork
agent: general-purpose
---

# Pull request review

Review the pull request in `$ARGUMENTS` (a number or a branch; `local diff` means the
uncommitted and unpushed changes of the current checkout; without an argument, the pull
request of the current branch). The procedure around it is `docs/dev/pull-requests.md`.

This skill runs in a forked context: the agent sees `CLAUDE.md` and the arguments, none of
the author's conversation. It judges the pull request as it is, not the intentions of the
session that wrote it, and gets everything else from `gh` and the repository. The caller
receives the verdict back.

## Pick the tier first

Decide from `gh pr diff <PR> --name-only`, and name the tier in the verdict.

- **Light:** only `*.md`, `docs/`, `.claude/`, `.github/` or `assets/`. Check that the text is
  correct, English, consistent with the files it describes, and that no doc contradicts
  another one. Skip the test table.
- **Full:** anything else. Every step below.

## Rules for both tiers

- Read the diff before any file, and open a doc *section* (`grep -n` its heading, then read
  that range), never a whole directory.
- Trust a green CI: it ran `cargo xtask ci` on the head commit. Run it locally only after a
  fix of yours.
- Red CI: `cargo xtask ci-failures <PR>` first. Fall back to `gh run view --log-failed` only
  when that is not enough.
- Fix real defects on the pull request's branch, test first: a missing test, a wrong spec
  marker, a broken rule from `CLAUDE.md`. Report matters of taste, do not change them.
- Work in a checkout of the branch that holds no one else's uncommitted work; otherwise
  use your own worktree (`git worktree add ../framehive-review-<PR> <branch>`).

## 1. Context

- `gh pr view <PR> --json title,body,headRefName,mergeStateStatus,statusCheckRollup`.
- `gh pr diff <PR>`. Review the code against the intent the description states.
- A UI change needs a `## Screenshots` comment with images from `framehive-assets`
  (`docs/dev/pull-requests.md` section 5). Missing screenshots block the review.
- The title must be a Conventional Commit subject, and the description must be pure commit
  body text with the right trailer, because both become the squash commit.

## 2. The standard

Follow `.claude/commands/review.md`, steps 2 and 3. `CLAUDE.md` and the architecture
sections it points to are the standard; a restated list here would go stale.

## 2a. UI design concept (both tiers)

Trigger: the diff touches `**/*.slint`, `crates/ui-kit/`, `modules/*/*-ui/`, `apps/gui/`,
`mockups/`, or on-screen copy, icons, layout or theme values. Otherwise write
`UI: not touched` in the verdict and skip this step.

Binding source: `docs/dev/design-concept.md`. Read its entry (principles, §8 checklist)
and only the sections under `docs/dev/design-concept/` the diff touches (grep the heading,
read that range). Where another source disagrees with it, the concept wins.

Secondary sources, in order: `mockups/project/*.dc.html` (the approved mockups;
`canvas.json` lists them), `crates/ui-kit/ui/ui-kit.slint` (`Theme`, shared components) and
its README, ADR 0055 (GUI with Slint) and ADR 0002. A deviation listed in the concept's §9
(follow-ups) is known: it does not block unless the diff adds to it.

Apply the concept's §8 checklist:

- **Tokens** (§3). Colours, spacing, sizes, radius and type come from `Theme`, not one-off
  literals in a view; a new colour has a dark and a light value.
- **Reuse** (§4). An existing `ui-kit` component is used, not a look-alike.
- **Interaction** (§5). Keyboard reach, visible focus, no hover-only action, pointer
  targets, no layout shift, undo or confirm, feedback for work that takes time.
- **States** (§4.1). Default, hover, focus, active, disabled, and loading, empty and error
  where they apply.
- **Copy** (§6). Sentence case, glossary words (architecture §10), numbers and dates,
  error messages, `@tr`.
- **Accessibility** (§7). Accessible role and name, contrast, no meaning by colour alone,
  reduced motion.
- **Layout** (§2). The wide and the compact width class, judged from the PR's screenshots.

A deviation the concept does not cover blocks "ready". A deliberate new pattern changes
the concept section and its reference (`docs/dev/design-concept/index.html`) in the same
PR. The verdict names the concept sections checked.

## 3. Tests against the diff (Full)

Build a table with one row per changed source file: the test that drives *its changed
lines* (file and test name) and its `/// spec: <ID>.<n>` marker. A row you cannot fill is a
finding, whatever the title says. A pull request often carries a second change, and that one
ships without tests.

Then, for every spec section or criterion the diff adds or changes, add a row that names its
e2e case, or says in one line why unit is the right layer. A flow across client and server,
or a change to files or the system, needs e2e.

- **Level.** A criterion a user can observe through `framehive` (every `CLI-*` criterion, and
  an `IMPORT-*` or `LIBRARY-*` one the pull request makes reachable from the command line)
  needs a test in `apps/cli/tests/` that runs the real binary. A marker only on a unit or
  golden test is a finding, unless the row says why the binary cannot reach it (hardware,
  the user's real Trash). For `CLI-*`, `check-specs` enforces this; a criterion added to
  `- E2e-owed:` is a finding unless the pull request says why.
- **Promise against assertion.** Read the criterion sentence by sentence against the test
  body; every promise is an assertion. A promise no test can assert is reworded in the spec.
- **Both directions.** Grep for tests that still assert changed or removed behaviour and
  update them in the same pull request. A new or changed test in `apps/cli/tests/` without
  `/// spec:` is a finding (ADR 0010 section 2).
- **Faults.** A change to copying, verifying, backups or devices names the requirements
  section 9.2 scenario (T1-T10) it touches and the test that drives it.
- **Prove the headline test.** Revert the fix, watch that test go red, restore.
- **Owed e2e.** A pull request with e2e still owed is not ready. If it is merged anyway,
  list every debt in the verdict as `e2e owed: <criterion>` and add each to `TODO.md`
  (for `CLI-*`, to the spec's `- E2e-owed:` instead).

## 4. CI

`gh pr checks <PR>`: both `xtask ci` jobs green. When red, fix the cause on the branch,
run `cargo xtask ci` locally, commit, push and wait for the new run. Never re-run a red job
unchanged (ADR 0006).

## 5. Freshness

`git fetch origin && git rev-list --count <head>..origin/main`. When behind, merge
`origin/main` into the branch and push; rebase only where it pays (e.g. restoring a
test-first commit order) and push with `--force-with-lease`. A rewrite makes every earlier
review stale: the review must be newer than the new head. Then repeat steps 2 to 4, because
`main` may have brought a spec or a decision the pull request now contradicts.

## 6. Verdict

1. **Summary:** what the pull request does, in one paragraph, and the tier.
2. **Test table** (Full).
3. **Findings:** per check (including `UI:` with the sections checked, or `UI: not touched`) ✅ ok, ⚠️ issue (`file:line`) or 🔧 fixed by me (commit).
4. **Blockers:** what must change before the merge that you could not fix.
5. **Merge readiness:** ready or not ready. Never merge: the owner decides, every time.

Post it in English, after your last push, as
`gh pr comment <PR> --body '## 🤖 PR quality review …'`. Replace an earlier verdict with
`gh pr comment <PR> --edit-last --body …` instead of adding a second one. Then remove your
review worktree, if you made one.
