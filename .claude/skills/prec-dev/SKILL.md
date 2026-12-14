---
name: prec-dev
description: "Develop prec itself, the deterministic terminal recorder and renderer in this repository: its Rust source, tests, bin/ scripts, docs and the skill it ships. Triggers: prec repo, bin/gate, bin/smoke, bin/install, the local install, bin/docs-bundle, the quick check, testroid check, .config/tests.toml, src/replay.rs, record.rs, render.rs, encode.rs, paths.rs, tests/, skills/prec, Cargo.toml, CHANGELOG, a piece or branch for prec, a prec release. Excludes using prec to record, render or screenshot an app, or writing a render/terminal.toml or a .tape (that is prec's own user skill, skills/prec here, installed with `prec skill install`)."
---

# prec-dev

## Checks: light while working, everything at release

This supersedes every other line in this skill about tests, gates or goldens.

- Write in big chunks: a whole module or a whole shader at a time. Between chunks, only format and check that it compiles; never run tests or renders after each edit or tool call: Rust builds are slow and a test per step wastes them.
- At the end, run the tests of what changed and the tests that prove each ask was delivered, fix what failed in one batch, and run `testroid check quick` once before merging.
- The full suite (`testroid check full`), goldens and media re-renders run once, in the release steps, never while working or at merge. After a failure, `testroid check failed` reruns only what failed.
- Stills, clips and looks render from an optimized build, never a debug one.
- **Tests once, rerun only what failed:** a merge or a release runs the full suite once. Fix what fails, rerun only the failed tests (plus the tests of the files the fix touched) until they pass, then ship. Never run the whole suite again for the same merge or release. A failure that is only in the tests (it passes alone, a flaky timing check, a busy machine) never holds a build, merge, release or deploy: ship, and fix the test right after. Only a real product break (it does not build, a test fails alone too) holds a release, and then only the failed step reruns.

prec records an app's TUI or CLI in a pty to an asciicast `.cast`, replays it frame by frame through xterm.js in headless Chromium, and writes exact H.264 and PNG masters with a JSON manifest. One Rust binary, public, MIT, Linux is the target and macOS is built only. The same cast, flags and prec version give the same bytes: that is the product, so changes that move bytes are deliberate and logged. `AGENTS.md` (always loaded in the main checkout) holds the rules and its Speed section wins over any brief; this skill adds the how-to. Using prec to render an app is the `prec` skill (`skills/prec`), not this one.

## Layout

| Path | Holds |
| --- | --- |
| `src/main.rs`, `src/app.rs`, `src/tape.rs` | the clap command line and bare-`prec` summary; the `render/terminal.toml` recipe; the tape parser |
| `src/record.rs`, `src/replay.rs`, `src/cdp.rs` | pty recording and the cast; xterm.js replay in headless Chromium over its DevTools protocol |
| `src/compose.rs`, `src/picture.rs`, `src/font.rs`, `src/theme.rs` | window, ground, inset, closure and poster; PNG and colour; fonts; themes |
| `src/encode.rs`, `src/fps.rs`, `src/sound.rs`, `src/audio.rs` | H.264 master through pito-codecs; frame rates; AAC mux; the private PipeWire (Linux) |
| `src/render.rs`, `src/private.rs`, `src/mask.rs`, `src/home.rs` | the render pipeline and manifest; the private-data scan; masks; the neutral home namespace |
| `src/paths.rs`, `src/cache.rs`, `src/config.rs`, `src/doctor.rs` | confinement and cancel (`paths::confined`); the machine cache; config; `prec doctor` |
| `src/agent_skill.rs`, `src/skill.rs` | embeds and installs `skills/prec`; test-only checks of that skill against the command line |
| `tests/` | integration tests, one area per file, all built as one test binary: `tests/main.rs` holds one `mod` per file (`autotests = false` in `Cargo.toml`, so a new file needs its `mod` line there); helpers in `tests/common/` |
| `bin/` | `gate`, `smoke`, `install`, `docs-bundle`, `marks` |
| `skills/prec/` | the user skill that ships inside prec (six files, embedded with `include_str!`) |
| `docs/` | `docs/site/` (guides bundled for the docs site), `docs/formats.md` (manifest, cast, cache reports), `docs/bench/`, `docs/coverage.md`, `docs/images/` |
| `examples/demo/` | the sample app every example and test uses; `render/terminal.toml` is prec's own recipe |
| `assets/`, `NOTICE` | vendored xterm.js and VHS themes with their licences; credits (every doc image must be named there) |

## How work goes

- A piece runs in its own git worktree on `dispatch/<id>-<slug>`, branched from `main`. Commit there: signed (`commit.gpgsign` is set), staged by name (never `git add -A`), message ending with the `Co-Authored-By:` trailer for the agent and model.
- Merge into `main` locally from the main checkout, which is the first line of `git worktree list`: `git merge --no-ff dispatch/<id>-<slug>` there. Every merge bumps the patch version in that merge (`Cargo.toml`, `Cargo.lock` through `cargo build`, and the `## vX.Y.Z — YYYY-MM-DD` heading of `CHANGELOG.md`), committed signed and staged by name, and makes the signed tag `git tag -s vX.Y.Z -m "prec X.Y.Z"` on it. A push is `git push origin main` from there. History is never rewritten.
- A worktree has only tracked files. `AGENTS.md`, `CLAUDE.md`, `HANDOVER.md`, `prompts/` and `dev/` are gitignored and exist only in the main checkout, so read `AGENTS.md` there. Run `testroid check quick` in your own worktree, on your commit; a piece's checks never build in the main checkout (a release does, see Release). Where `AGENTS.md` names `dev/gate.sh --fast` or `bin/gate --fast`, run `testroid check quick` instead.
- Open work lives on the shared Open Source board (space pito, project "Open Source"), where prec's cards are titled `[prec] what it is`, no labels: read with `p99 cards --space pito --project "Open Source" --json` and keep only titles starting `[prec]`; file with `p99 card new --space pito --project "Open Source" --title "[prec] …" --agent`. A `[prec]` card missing its prefix or on the wrong board is fixed in place with `p99 edit`, never refiled.
- Work another repository needs is not done here: report it back for that repository's own session.
- A user-visible change adds a line to `CHANGELOG.md` under the next version's `## vX.Y.Z — unreleased` heading (add the heading when the top one is dated).

## Critical rules

- **Quick check while working; the full suite at a release or on request.** Run `testroid check quick` in your worktree; nothing merges without it passing. No integration tests, goldens or media unless the plan asks or it is a release (Release steps); name the files you did not run in your report.
- **prec writes only** under the caller's `--out` (default `tmp/renders`), `tmp/`, and the cache (`${XDG_CACHE_HOME:-~/.cache}/prec/`), never in an app's repo, and renders only the repository it runs in (`tests/source.rs` holds the refusal).
- **Chromium is headless only and starts through `paths::confined`.** prec opens no window and no compositor, and its sound never reaches the session's PipeWire.
- **Determinism is the contract.** Encoder threads stay fixed at 16, CPU-only, fps are exact rationals, and a manifest field is never renamed or repurposed (`docs/formats.md`). Anything that moves master bytes gets a CHANGELOG line.
- **Code, tests and assets name no other product:** use alpha, beta, site, demo. This repo is public, so no private paths, hosts, names or keys reach any tracked file.
- **Tests are deterministic and fast:** no sleeps, fixed seeds, each test owns its scratch folder (`common::scratch(group, name)`). A test that runs prec or Chromium goes in `tests/`, everything else in the module's `#[cfg(test)]` mod.
- **Tests run through `testroid check`**, which reads `.config/tests.toml` (the quiet paths, and the integration binary as the render suite that `full` runs last) and writes the `default-filter` line of `.config/nextest.toml`. `bin/gate` stays the public check anyone can run with plain nextest; sessions here use `testroid check`.
- **Cargo runs with `CARGO_NET_GIT_FETCH_WITH_CLI=true`** (pito-codecs is a git dependency pinned by tag) and `--locked`.
- **Check memory before heavy runs** (`free -m`), run anything that can crash under `prlimit --core=1:1 -- timeout <secs>`, and close any headless Chromium a check leaves (`pgrep -a chromium`).

## Command discovery

| Command | What it does |
| --- | --- |
| `testroid check quick` | the quick check before a merge, in your worktree |
| `testroid check full` | the release's run, once per release |
| `testroid check failed` | reruns only what failed in the last check, plus the tests of the files changed since |
| `bin/gate --fast` | the public check for anyone without the runner: ShellCheck (if installed), `cargo fmt --check`, clippy with `-D warnings`, then the unit tests with `cargo nextest run --locked -p prec --bins` |
| `bin/gate` | the same steps without the green line |
| `bin/gate --render` | `cargo nextest run --locked -p prec --tests --ignore-default-filter`: the unit tests and every integration test, through Chromium, needs a systemd user session; the full suite |
| `cargo nextest run --locked --test main --ignore-default-filter -E 'test(/^<area>::/)'` | one integration area alone, e.g. `source` (runs prec, no Chromium) or `gate` (no Chromium) |
| `cargo build --release --locked --bin prec` | the binary at `target/release/prec`; `prec` on the PATH is the installed release, not your change |
| `target/release/prec doctor` | checks Chromium, fonts, git, config, cache, encoder |
| `PREC_AUDIO=off target/release/prec clip demo typing --app-dir examples/demo --size 720p --fps 30` | a draft render into `tmp/renders/`: one size, one theme, 30 fps |
| `bin/smoke target/release/prec` | records the demo at 640x360 with that binary; prints `smoke: <master>, <n> frames, <s> s` |
| `bin/docs-bundle [--bin PATH] [--out DIR]` | builds `docs-vX.Y.Z.tar.gz` from `docs/site/`, the binary's `--help`, `docs/formats.md` and the changelog; refuses a binary whose version differs from `Cargo.toml`, a page without frontmatter, an image missing from `docs/images/` or `NOTICE` |
| `bin/install [--uninstall]` | updates the local install of prec from this checkout: see Local install under Release |
| `bin/marks` | refreshes `docs/images/pitomd-wordmark.svg` from the brand checkout named by `PITO_ASSETS` |

Each tool's `--help` is the source of truth (`prec <command> --help`; bare `prec` prints every command). Config, cache and sound switches: `PREC_CONFIG`, `PREC_CACHE`, `PREC_CHROMIUM`, `PREC_DIRECT=1` (unconfined, for tests), `PREC_AUDIO=off`.

## Release

**Local install:** a release step only: `bin/install` from the main checkout at the release tag. It is the repo's own installer; prec has no `update` command. It runs `cargo build --release --locked --bin prec`, installs the binary at `~/.local/opt/prec/prec`, links it at `~/.local/bin/prec`, and runs `prec skill install`, which writes the user skill (`skills/prec`) into `~/.claude/skills/prec` and `~/.agents/skills/prec`, plus `~/.codex/skills/prec` and `~/.pi/agent/skills/prec` when `~/.codex` or `~/.pi` exists. prec has no window app, so that is all of it. `bin/install --help` prints the usage and exits 2 without installing; `bin/install --uninstall` removes it all. Check with `prec --version` and `prec skill status`.

**A release** runs from the main checkout, because `dev/release.sh` and the release kit it uses (`.dev/release-kit/`) are untracked and a worktree has neither. It needs a clean `main`, a Mac reachable over ssh, the Apple signing material and the Discord webhook through pkey, `gh` signed in, git tag signing and `public-check`. `AGENTS.md`'s Releases line holds the machine's wiring. It follows the Release steps below, starting from the signed tag a merge made; it makes no version commit or tag of its own.

`dev/release.sh` with no flag stops after building the assets. `dev/release.sh --prove-mac` only builds, signs and notarizes the macOS binary of `HEAD` into `tmp/prove-mac/`, uploading nothing to GitHub. prec has no deploy step.

## Release steps

Run from the main checkout, on a clean `main`, each step in the foreground until it exits. A long step runs under `setsid --wait` with its output and exit code in the git-ignored `tmp/release/`, for example `setsid --wait testroid check full >tmp/release/check.log 2>&1; echo $? >tmp/release/check.exit`. A step that fails is fixed and rerun within the release: the fix merges into `main` with its own patch bump and tag, and the steps run again from the first on that tag; a test or a golden is never loosened to make it pass.

1. **Full test suite and lint:** `testroid check full` under `setsid --wait`: the unit tests, then every integration test in `tests/` through headless Chromium as the render suite (`determinism`, `frames` and `gate` included; it needs a systemd user session); then `bin/gate` for ShellCheck, fmt and clippy (its unit tests take a second).
2. **Start from the tag:** the version commit and the signed tag `vX.Y.Z` already exist from the merge; the clean `main` is at that tag.
3. **Push:** `git push origin main vX.Y.Z`.
4. **Release and upload:** `dev/release.sh --publish` under `setsid --wait`: `public-check`, the Linux tarball and `bin/smoke` here, the signed and notarized macOS tarball and `bin/smoke` on the Mac, `docs-vX.Y.Z.tar.gz`, `SHA256SUMS`, then the GitHub release with the changelog section as its notes, the Discord post and the Linux binary installed.
5. **Push the private tooling:** the release pushes `.dev`'s main to its origin: `git -C .dev push origin main`, then `git -C .dev ls-remote origin main` must print the same commit as `git -C .dev rev-parse main`. Pieces never push it; the release does.
6. **Install here:** `bin/install` from the main checkout at the tag: the release script installs the binary but not the user skill.
7. **Read the live result back:** `gh release view vX.Y.Z --json assets -q '.assets[].name'` lists `prec-vX.Y.Z-linux-x86_64.tar.gz`, `prec-vX.Y.Z-macos-arm64.tar.gz`, `docs-vX.Y.Z.tar.gz` and `SHA256SUMS`; `prec --version` says `prec X.Y.Z`; `prec skill status` reports the skill current.

## Known pitfalls

- `tests/gate.rs` pins `bin/gate`'s exact steps, ShellCheck file list included: change one, change the other, then run `cargo nextest run --locked --test main --ignore-default-filter -E 'test(/^gate::/)'`.
- `skills/prec/*.md` are checked against the real command line by `src/skill.rs` in the unit tests: a new or renamed flag, command, `PREC_` variable, recipe key or tape step needs its skill text, and a new skill file needs an entry in `src/agent_skill.rs`'s file list. The README tables and `docs/site/` need the same edit; bare `prec` and `--help` text feed the docs bundle.
- The encoder version (`pito-codecs`) is in `Cargo.toml`, `README.md`, `docs/site/install.md` and `docs/site/guides/how-it-renders.md`: bump them together.
- `.public-allow` (68 lines) and `.gitleaksignore` (2) hold what the public-file scan (`public-check`, the maintainer's tool, not in this repo) waives, each line with its reason. Only 4 `.public-allow` lines are live (`<path>:<line> <reason>`): `assets/xterm/xterm.js:1` and `assets/xterm/addon-canvas.js:1` for vendored minified code, and a made-up neutral home in `tests/environment.rs` and `tests/paths.rs`. The other 64 are `commit/<sha>:<path>:<line>` entries that waive a line of an old commit (a made-up home path or email in a test, since replaced), so a scan of history stays green: history is waived there, never rewritten. A new fixture that trips the scan gets a live `<path>:<line> <reason>` line, never a disguise; a live entry names a line number, so an edit above it moves the entry with it. `.gitleaksignore` holds only the two xterm files (`<path>:<rule>:<line>`).
- A second recording of the same shot waits for the first (exclusive per tree); replays run at once.
- Integration tests leave their scratch under the tree's `tmp/` (gitignored); keep any new scratch there.

## Decision framework

1. **A flag, command, recipe key or tape step** → code and unit tests in its module, then `skills/prec`, README, `docs/site/`, CHANGELOG; `testroid check quick`.
2. **Anything that moves pixels or bytes** (`compose`, `replay`, `encode`, colour, fonts, themes) → the quick check cannot see it: say in the report that the `determinism` and `frames` integration areas were not run unless the plan asked, and log the change.
3. **A bug in recording, Chromium or sound** → reproduce with the demo draft render above, fix, add a `tests/` file or case when it needs prec or Chromium, else a unit test.
4. **Docs or `docs/site/` only** → edit, then `bin/docs-bundle --bin target/release/prec` to check frontmatter, images and local paths.
5. **A dependency or its pin** → `Cargo.toml` and `Cargo.lock` together, credits in `NOTICE` for any ported code, the pitfall list above for the encoder.
6. **A release or a tag** → the Release steps, from the main checkout. **A local install** → Local install under Release.
