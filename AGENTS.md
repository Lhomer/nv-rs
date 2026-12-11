# nv-rs: session instructions

Goal: Fallout: New Vegas running 1:1 in Rust from the user's own game installation:
FalloutNV.exe 1.4.0.525 translated function by function (the engine port), with a stable,
efficient runtime, mod support and an architecture that supports VR.

Read `docs/MILESTONES.md` first. Read only relevant source and reference
sections. For research work, `docs/METHODOLOGY.md` describes the method and
`research/*/README.md` the tools. `README.md` is the short front page (one line per system), `docs/STATUS.md` the detail behind each line, `docs/README.md` indexes the docs.
The earlier instructions (`docs/ENGINE_REFERENCE.md`) were removed with the hand-written
layer on 2026-11-03 (ADR-0011; `docs/history/README.md`).

## Working rules

- Every system from the start (maintainer, 2026-11-17): no new code is written for one
  operating system only. A pull request works on Windows, Linux and macOS when it lands:
  - no new use of a Windows-only facility (GDI text, the registry, drive letters, 8.3 short
    names, Win32 windows and dialogs, a Windows-only crate) without the Linux and macOS path
    in the same pull request, and no new feature behind `cfg(windows)` alone;
  - where the game itself asks a Windows-only question, the port answers off Windows as a
    plain Windows machine would (the captured machine's answer, or "that feature is off"),
    says the real value in the log, and never stops the game over it;
  - new crates and new code compile for all three before the push
    (`cargo check --target aarch64-apple-darwin --tests -p <crate>` locally); GitHub's Linux
    job runs on every pull request and is read before the merge; a pull request touching
    what differs by system (files, windows, input, sound, drawing, the launcher, packaging)
    carries the `other-systems` label so the macOS job runs too;
  - tests of system-specific code have a part that runs on every system where that is
    possible, not only behind a `cfg`.
  Every stop on Linux until this rule (short names twice, a drive-letter rule, the shader
  level read from the graphics driver's Windows file name) was a Windows-only assumption found
  one volunteer report at a time.
- Derive behavior and values from game files, compiled shaders, Ghidra or
  recordings. No stand-ins or invented behavior; leave unsupported features
  out. Label unresolved guesses in code and topic findings.
- README's JIP counts (commands built, game patches built), the matching lines in
  `docs/STATUS.md` and the count lines in `docs/FIXES.md` are brought up to date by the lead once per batch of merges (maintainer,
  2026-11-16). A pull request that adds JIP commands or patches leaves those numbers as main
  has them: every pull request editing the one line made each merge a conflict for the next.
  The count test covers the README's command count only: it refuses a README that says more
  than is built or is more than 60 commands behind (the lead brings it up to date well before).
- Since 2026-10-05 (decisions in `docs/adr/`): names, types and layouts from
  the Xbox 360 prototype symbols may be used, marked `(Xbox PDB)` (ADR-0002),
  and decompiled logic may be translated into Rust, marked with its address
  (ADR-0003). This replaces the older reference-doc rule "never copy
  decompiled code into the project". Raw decompiler exports, databases and
  executable bytes are still never committed.
- Since 2026-11-02, with its authors' permission: the community's matching
  decompilation `momusdigital/fnv_decomp` may be used for names, types,
  layouts and logic translated into Rust (ADR-0009). Read it alongside FNV's
  Ghidra decompilation, not instead of it: the exe stays the reference.
  Settle every difference in the disassembly; mark what came from it
  (`, read against fnv_decomp` after a translation marker, `(fnv_decomp)` on a
  name or layout's first use in a file); never commit its C++; don't adopt
  its placeholder names (about half its functions still have names made from
  their addresses, in every folder). Its comments were written by machine:
  check them against the exe before using them.
- For behavior investigations, start with FNV's Ghidra decompilation, then
  inspect the associated game data and verify in the original game. The user
  explicitly prefers this order over trial-and-error changes.
- Keep provenance: executable address/build, asset/record or recording,
  branch conditions and a regression test for each behavioral fix.
- The game's code lives in the engine crates (`crates/engine*`, docs/ENGINE_CRATE.md);
  `crates/host` starts it and runs its frames; `viewer/` (`nv-viewer`) is the thin program
  around the host. There is no hand-written game layer any more (ADR-0011).
- Preserve the player/camera, aim/head, action-input and per-view boundaries
  in `docs/VR.md`. VR feature adaptations there are proposals.
- Never redistribute game files or modify the user's installation.
- Focus on the active milestone. Small fixes come first only for milestone
  blockers, crashes/data loss or explicit user requests. Keep other work in
  the deferred list.
- Distinguish implemented, tested and compared against the original game.
  Module existence and coverage counts do not prove playable completeness.
- Update the milestone tracker after each batch with evidence, blockers and
  one next action. Detailed research belongs in topic files, not this file.
- Claude and Codex share this file and the milestone tracker. Record active
  processes, changed files and unfinished checks in the linked topic handoff;
  do not maintain competing backlogs. Use the checked-out branch and GitHub
  milestone issues as the shared queue. Use small, bounded agents only when useful;
  use a cheaper capable model and keep one owner for each edited file.
- Explain outcomes and uncertainties in plain English.

## Machine and checking

Project: current checkout. Windows is the maintainer's tested platform; Linux is played by volunteers, macOS builds the play build and runs part of the crates' tests (nightly and on labelled pull requests; not yet a failing check).
Game Data: the contributor's own installed Data folder; never commit it.
Reference place: Doc Mitchell's house (Save 138). GPU: RTX 5070 Ti Laptop.
Research/tools: `%USERPROFILE%\nv-re`, especially findings and decomp.
Read the archive's Ghidra/recording sections when needed.

Inspect Git status before edits. Use a branch and pull request;
do not claim commits, merges or remote synchronization without verification.

For code batches run appropriate checks, including:

```powershell
cargo test --workspace
cargo clippy --workspace --all-targets
cargo fmt --all -- --check
cargo build --profile play -p nv-viewer
```

Run the play build with `NV_D3D9=real NV_SOUND=out` and the Data path
(docs/PLAYTESTING.md); read its start-up line and the last line when it ends.
Tests build their inputs from scratch.

Play copy: `%USERPROFILE%\OneDrive\Desktop\nv-rs-play`. Reproduce what a player reports
in the original game and compare.
After merged code batches pass checks, the maintainer packages official builds
using `scripts/package-playtest.ps1`; see docs/MAINTAINING.md. A local play
copy may have its own publication helper outside the repository.
Documentation-only work does not require play publication.

---

# Lhomer/nv-rs fork: instructions for Codex and any other agent

This section is the fork's own. It is added below upstream's text in this file (slaterain/nv-rs's
AGENTS.md, which stays as it is: keep it unedited so merges from upstream stay clean). Where the two differ for
work on this fork, this section wins. Upstream's rules on provenance, no new OS-only code, no game
files and plain-English reports all still apply.

## Project overview

nv-rs is a Rust rewrite of Fallout: New Vegas (FalloutNV.exe 1.4.0.525 translated function by
function into Rust, run by `crates/host` and started by `viewer/`, `nv-viewer`). It reads the
player's own game files; the repository holds none and never will.

This is Patrick Grzela's personal fork, `Lhomer/nv-rs` (`origin`). The project's own repository is
`slaterain/nv-rs` (`upstream`). The fork's builds are personal, are not distributed, and are the
only ones Patrick plays; licensing is therefore not a blocker, but keep every source credit
(README's Credits, each crate's NOTICE, `vendor/delirium-physics/CREDITS.md`).

- Working branch: `claude/mouse-look-like-original`. Every push to a `claude/**` branch builds
  and publishes the play package (see "Delivering a build"). Never push anything to another
  `claude/**` branch: `claude/plan-next-typed-family` and `claude/plan-roadmap-big-items` exist and
  must stay as they are.
- Fork `main` is not touched by agents. Do not push, merge into or reset it.
- Codex works on its own branches (`codex/<topic>`) and opens pull requests into
  `claude/mouse-look-like-original` in `Lhomer/nv-rs`. Never open a pull request against
  `slaterain/nv-rs`: the base repository must be the fork.
- Where the work stands: `docs/HANDOFF.md`, section "Resume here" (newest entry first, read only
  the top of it: the file is over 500 KB). `docs/MILESTONES.md`, `docs/README.md` index the rest.

## Patrick's standing rules (follow every one)

1. **New Physics is its own setting.** `bNewPhysics` in `[nv-rs Gunplay]` (Fallout.ini; env
   `NV_GUNPLAY_NEW_PHYSICS`) defaults to 0. With it off the game must behave exactly like vanilla
   Fallout: New Vegas: no code path of New Physics, Delirium or the weighty-combat hooks may change
   what the original does. Any change near these needs a test that shows the off state unchanged.
2. **Delirium stays behind bNewPhysics.** The full Delirium integration (Delirium Physics by PVCPC,
   a GPL-3.0 Rust port of GTA IV's Euphoria, vendored in `vendor/delirium-physics`) runs only with
   `bNewPhysics=1` and `sDeliriumGame` naming the player's own GTA IV (`[nv-rs Gunplay]
   sDeliriumGame`, env `NV_DELIRIUM_GAME`, default `none`). Patrick's GTA IV path, files and any
   number read from them must never go into git, CI, test fixtures, logs pasted into docs, or
   packages. CI has no GTA IV: it runs a stand-in body (`crates/host/src/delirium_stand_in.rs`).
3. **Physics-driven over scripted.** Prefer behaviour that emerges from the physics (joint limits,
   forces, balance, the get-up from the pose) to hard-coded scripted steps or canned poses. A
   scripted special case needs a reason written next to it.
4. **Every build goes out.** After a change is merged into `claude/mouse-look-like-original`:
   the CI runs on that branch are green, the Play package is published, and the release's
   `latest.txt` names the new tip commit. Do not call a task done before you have read all three.
5. **Saves and the main menu.** Patrick's saved games are imported into each build he tests, and the
   game starts straight at the main menu (quick start, `bQuickStart`, on by default). Do not turn
   quick start off, and do not break the launcher's Import saves.
6. **Keep the Stewie Tweaks rows.** The fork's lStewieAl's Tweaks rows in translated bodies
   (marked `S0nnn` and used as `stewie::`, over 1,000 uses; `crates/stewie`) must survive every
   merge. See "Merging upstream" for how.
7. **Merges keep both sides.** Upstream merges are regular merge commits. Never rebase, never
   force-push, never amend or reset a pushed commit, never touch fork main.
8. **Mods.** JIP LN NVSE, MCM and UI Organizer stay ON (`bJIPInstalled`, `bMCM`, `bUIO` = 1 in the
   fixes preset). JohnnyGuitar NVSE stays OFF (`bJGInstalled` = 0 in every preset; a test,
   `jg_installed_is_off_in_every_preset`, holds it) until enough of it is supported for the
   "Long 15 - NCR Expansion" mod. `bJGEditorIDs` is on.
9. **No long automatic test sweeps** unless Patrick asks. Run the checks for what you changed (below),
   not the whole workspace. Patrick records his own clips; bugs from a clip come with pasted log
   lines (the `[np delirium]`, `[np choice]`, `[np pose]`, `[np joints]`, `[np outcome]` lines).
   Work from the pasted lines, not from a path on his PC. If a report arrives without log lines,
   ask for them instead of guessing. Never run the physics self-test or an agent-driven playtest
   of your own invention to "confirm" a fix unless asked.
10. **Explain in plain English** what you did, what you did not do, and what is uncertain.
11. **No secrets, no game data in git.** Never commit `Fallout.ini`, `FalloutPrefs.ini`, saves
    (`.fos`), the game's data files, an exe or dll, GTA IV material, or anything under
    `userdata/`. The repository's hygiene test refuses most of these; `.ini` files it does not,
    so check `git status` before every commit.

## Features of the fork to protect

Each has code, a setting in `crates/host/data/game_ini.tsv` and tests. Do not remove or weaken one
in a merge or a refactor; if upstream changes its surroundings, re-apply and test it.

| Feature | Where |
| --- | --- |
| Mouse look without holding the right button (the original's own: the mouse always looks) | `crates/engine-platform/src/mouse_look.rs`, `d3d9real` window procedure |
| Title-screen mouse fix | the window layer (`d3d9real/win32.rs`); HANDOFF 2026-12-07 merge notes say what it relies on |
| Both FOV sliders: world and first-person arms/weapon (`bFovSlider`, 70 to 120) | `crates/host/src/fov_slider.rs`; hooks `PlayerCharacter` 0095de30 and menu `CreateMenuElements` 007cc6e0 |
| A perk every level (`bPerkEveryLevel`, `sPerksPerLevel`) | `crates/host/src/perk_every_level.rs`, `perks.rs` |
| Quick loot (`bQuickLoot`) | `crates/host/src/quick_loot.rs` |
| Pickpocket chance (`bPickpocketChance`) and the container-hover crash fix, one shared `ContainerMenu::DoIdle` (0075eac0) | `pickpocket_chance::do_idle` joined with `crash_fixes/menus.rs`; installing order must not drop either |
| The re-applied Stewie Tweaks rows | `crates/stewie` and `stewie::` uses in the translated units; tests `crates/engine/tests/stewie_fixes*` and the typed families' Diff tests |
| Launcher, Settings screen, Import saves | `crates/nv-launcher` (Play.exe), `scripts/updater` (Launcher.exe, the updater) |
| Record button and F9 clips | `crates/host/src/room_record.rs` (`bRecordButton`) |
| Quick start straight to the main menu | `crates/host/src/quick_start.rs` (`bQuickStart`, fixes rows 007cf9a0, 00ec16d0) |
| Weighty combat, hit force, snappy movement | `gunplay.rs`, `hit_force.rs`, `movement.rs`, `docs/GUNPLAY.md` |
| New Physics and Delirium behind `bNewPhysics`, with its Havok hand-off | see below |

New Physics and Delirium, where they live:
- `crates/ragdoll-core` (the XPBD body, joint limits, drive, `np*`; also the browser lab in
  `tools/ragdoll-lab`), `crates/host/src/new_physics.rs`, `knockdown.rs`, `active_ragdoll.rs`,
  `balance.rs`, `ballistics.rs`.
- Delirium: `crates/delirium-bridge` (start, GTA IV unlock, clean fallback when off or missing),
  `vendor/delirium-physics` (GPL-3.0, keep as published, credits in CREDITS.md),
  `crates/host/src/delirium_np.rs` (the per-frame put-on, hand-overs and retakes, joint limits, the
  lifted-out lying pose), `delirium_stand_in.rs` (the CI double).
- The Havok hand-off: New Physics' and Delirium's hooks are registered over Havok's addresses, which
  takes those function families off direct calls. Native code upstream adds must still reach them
  by address (`e.call(addr, ..)`, not a direct or `typed_call!`), or the hook is silently skipped.
- Tests and checks: `new_physics_fixture_tests.rs`, `new_physics_replay_tests.rs` (replays of
  Patrick's PC runs in `crates/host/src/replays/`), `new_physics_vats_tests.rs`,
  `physics_checks.rs` (the judged checks), `physics_selftest.rs`, `docs/PHYSICS-SELFTEST.md`,
  `docs/GUNPLAY.md`, `docs/PLANCK_GETUP.md`, `docs/wip/*.patch` (tried and parked ideas).

## Build and test (Linux; same commands work on macOS)

Toolchain: Rust 1.99.1, pinned in `rust-toolchain.toml` with rustfmt and clippy; rustup installs
it on the first cargo call (needs network), so install it in setup. Move the pin only in a pull
request of its own. System packages (Debian/Ubuntu): `pkg-config`, `libasound2-dev` (ALSA, for
the sound crate). Every dependency is on crates.io (no git dependencies); wgpu-hal is vendored
(`vendor/wgpu-hal`, a path patch). Use `--locked`: Cargo.lock must not change.

```sh
cargo fmt --all -- --check
cargo build --locked --profile play -p nv-viewer          # the play build; cold about 20 min, 7 GB at 4 jobs
cargo clippy --locked --keep-going --workspace --all-targets -- -D warnings   # heavy; CI runs it on Windows
```

Checks for the usual change (run the ones that match what you touched):

```sh
cargo test --locked -p nvinspect --test repo_hygiene       # always: what must never be committed, decompiler names, user paths
cargo test --locked -p host --lib                          # the host: fixes presets, New Physics, Delirium stand-in, replays, quick start
cargo test --locked -p host --lib replay_                  # only the New Physics replays
cargo test --locked -p ragdoll-core
cargo test --locked -p delirium-bridge
cargo test --locked -p stewie
cargo test --locked -p nv-launcher
cargo test --locked --manifest-path scripts/updater/Cargo.toml     # Launcher.exe's update logic
cargo test --locked -p engine --lib
cargo test --locked -p engine --test stewie_fixes          # one engine integration suite = one --test <name>
cargo test --locked --release --manifest-path tools/ragdoll-lab/Cargo.toml -p ragdoll-core -p ragdoll-lab
cargo build --release --locked --manifest-path linux/Cargo.toml    # the Linux test room (its own workspace)
```

- The engine's integration suites (`crates/engine/tests`, about 150 test binaries, the typed
  families' Diff tests) take hours in total; CI splits them over parallel jobs
  (`scripts/ci-engine-tests.ps1`). Run only the suites for the files you changed, one at a time.
- The whole workspace: `cargo test --locked --no-fail-fast --workspace --exclude engine` then
  `cargo test --locked --no-fail-fast -p engine --lib`. A test build of the engine crates can
  need about 7.5 GB per compiler: use `CARGO_BUILD_JOBS=2` unless the machine has plenty of memory.
- Known failure in a cloud container (not caused by the fork): `nvse`'s
  `the_results_match_the_real_game_bit_for_bit` is one ulp off in dTan90 and dTanh30 (the
  container's libm), also on upstream alone. Report it, do not "fix" it.
- Windows-only code (`cfg(windows)`, Play.exe's window code, Launcher.exe's Windows paths) cannot
  be built here. Rely on the pull request's Windows CI jobs and say so. For macOS:
  `cargo check --target aarch64-apple-darwin --tests -p <crate>` once the target is added.
- Tests build their inputs from scratch: no game files, no GTA IV. Never point a test at them.
- CI sets `CARGO_INCREMENTAL=0` and `CARGO_PROFILE_DEV_DEBUG=0`; do the same to save disk and time.

## Delivering a build (what "pushed" means here)

Workflows in `.github/workflows`:

| Workflow | Runs on | What it does |
| --- | --- | --- |
| `ci.yml` (CI) | pull requests, and pushes to `main` only | Windows: fmt, tests of every crate, clippy, launcher and updater tests, the engine suites in 4 shards; the job `check` is the summary. About 2 to 3 hours. **Not run by a push to a `claude/**` branch.** |
| `play-package.yml` | push to `main` and `claude/**` | Builds the Windows play package (`scripts/package-playtest.ps1 -TestBuild`, no game data). On `claude/**` the `publish` job makes or updates the rolling prerelease `play-<branch with / as ->`, here `play-claude-mouse-look-like-original`, uploading `nv-rs-play.zip`, its `.sha256`, `BUILD.txt`, and `latest.txt` last. |
| `windows-test.yml` | push to `claude/**` | The Windows physics test room package; release `windows-test`, file `windows-latest.txt`. |
| `linux-test.yml` | push to `claude/**` touching `linux/`, `crates/`, `vendor/` or the toolchain | The Linux room tarball; release `linux-test`, `linux-latest.txt`. |
| `android-test.yml` | push to `claude/**` touching `android/`, `crates/`, `vendor/` | The arm64 APK, signed with a public test key; release `android-test`, `android-latest.txt`. |
| `other-systems.yml` | pull requests (Linux), label `other-systems` (macOS), nightly, `main` | Linux play build and workspace tests; macOS is allowed to fail. |
| `ragdoll-lab-pages.yml` | push touching `tools/ragdoll-lab` or `crates/ragdoll-core` | Lab tests, WebAssembly build, GitHub Pages. |
| `play-sh.yml`, `preview-packages.yml` | unix start script changes; by hand | Not part of Patrick's loop. |

`latest.txt` is what Launcher.exe reads first. It is written by the `play-package.yml` publish job as
`commit=<full sha of the pushed commit>`, `version=ci-<branch>-<short sha>`, `zip=nv-rs-play.zip`,
`bytes=`, `sha256=`. Do not edit releases or write `latest.txt` by hand.

A build is delivered when, for the tip commit of `claude/mouse-look-like-original`: the Play package,
Windows test room and (when its paths changed) Linux room and Android runs are green, and
`[https://github.com/Lhomer/nv-rs/releases/download/play-claude-mouse-look-like-original/latest.txt](https://github.com/Lhomer/nv-rs/releases/download/play-claude-mouse-look-like-original/latest.txt)`
shows `commit=` that tip. Check it before saying so.

Because the publishing workflows trigger only on `claude/**` branches, a Codex branch
(`codex/...`) builds nothing. Codex's pull request runs `ci.yml` and the Linux job of
`other-systems.yml`; after Patrick merges it into `claude/mouse-look-like-original` the merge push
starts the package builds. Tell Patrick when a merged pull request is waiting on that, and read the
runs afterwards. Merge a Codex pull request with a merge commit (no squash, no rebase) unless
Patrick says otherwise.

The packaged Settings (Fallout.ini, FalloutPrefs.ini) and the imported saves are put into the
package Patrick plays by his own tooling outside this repository (his Drive "Builds" folder and the
launcher's Import saves). Codex does not do that part and must not try to get those files.

## Merging upstream (slaterain/nv-rs main)

Patrick's rule: merge new upstream commits into the fork automatically, without asking, unless
there is a clear concern for fork work, New Physics or Delirium, or mod support. Then ask first.
Tell him afterwards what was merged and when it landed.

1. `git fetch origin upstream`; list `git log --oneline origin/claude/mouse-look-like-original..upstream/main`.
   Merge exactly through a named upstream commit, not "whatever main is now".
2. On `codex/merge-upstream-<sha>`, based on the working branch: `git merge --no-ff <sha>` (a regular
   merge). Message: `Merge slaterain/nv-rs main <old>..<new> (<n> commits)`.
3. Resolve conflicts keeping both sides. Repeat offenders: `README.md` (keep the fork's Mods line
   with MCM and Stewie, take upstream's native count), `crates/host/data/game_ini.tsv` and
   `distribution/nv-rs-sections.ini` (both sides' rows), `crates/host/src/fixes.rs` and `lib.rs`
   (both module lists and install steps), `crates/engine-core/data/overridable.tsv` (both sides'
   rows), `tesobjectcell_p2.rs`, `typed_pathing.rs`, `typed_ai_update.rs`, `companionwheelmenu.rs`.
4. Audit what the merge made native. A function upstream turns from a translated body into native
   Rust may have carried a fork Stewie row or hook. For each, re-apply the row in the native body
   and add a test with the row on that fails with the row taken out (native against translation).
   Every `stewie::` use must be accounted for (count before and after; the last merge: 1,053).
5. Fork hooks: native code must call fork-hooked addresses by address, never directly or with
   `typed_call!` (`repo_hygiene` refuses it for overridable addresses; the table's counts in
   `overridable.tsv` must match). Known ones: `MobileObject::Move` 0092f260 (weighty combat),
   FOV 0095de30, quick loot 00573170, `ContainerMenu::DoIdle` 0075eac0, the face-gen lock
   00652140, 00652190 and 00652160 (thread-races row), Havok and New Physics/Delirium hooks.
6. Check that JohnnyGuitar is still off in every preset, and JIP, MCM, UIO and Stewie still on in
   the fixes preset.
7. Run the checks above that match the merge (always `repo_hygiene`, the host lib tests, the Stewie
   suites for the files touched), then open the pull request into the working branch.
8. Add a HANDOFF entry (below) naming the conflicts, the Stewie audit and the next action.

## Docs and the handoff

- `docs/HANDOFF.md`: add a new entry at the top of "Resume here" for each task:
  `### Codex, YYYY-MM-DD (short title)`, then `**Status: ...**`, what changed, what was tested, what
  was not, and `- **Next action:** ...` (who does what). Keep it plain English. The lower sections
  of that file ("Where things stand", "How the translation machinery runs") are old (2026-11-03).
- `docs/GUNPLAY.md` (weighty combat, New Physics decisions), `docs/PHYSICS-SELFTEST.md`,
  `docs/FIXES.md` (every fixes-preset row, README counts), `docs/WINDOWS-ROOM.md`, `docs/LINUX.md`,
  `docs/ANDROID.md`, `docs/PLAYTESTING.md`, `docs/MAINTAINING.md`, `CONTRIBUTING.md`, `HANDOVER.md`
  (upstream's contributor handover), `docs/adr/` (decisions).
- Never put these in the docs or commit messages: a Windows or Linux user-profile path, Ghidra
  auto-names, fenced C code, Patrick's GTA IV location (the hygiene test and his rules).

## Open work (as of 2026-12-10; tip ad0dee837, merged through upstream 0b057a669)

- Patrick's 10:23 clip of 2026-12-06 still has two open items, neither reproduces in the CI replay:
  1. Arms going far past their limits while the body is down on New Physics itself (the clip shows
     about 167 degrees; the replay check "no joint far past its limit down on New Physics" finds no
     frame like it).
  2. The slow let-go after a 9mm hit (4.5 s of staggering after the hit at 17.244 s in the clip; the
     replays let go in 2.0 to 2.5 s).
  Waiting on Patrick's new clip on the current tip with the `[np delirium]`, `[np choice]`,
  `[np pose]`, `[np joints]`, `[np outcome]` lines from 17 s to the end. Do not guess a fix.
- Recent fixes that are in: 84e1317 (the hand force while Delirium has the body down: no 12 kN read
  off a body lying still), 4880f14 (the face-down get-up's thigh fold, Delirium bodies only),
  a63e470 and e48e552 (the face-down rise), then the merges through fe101090 and 0b057a669 (the
  face-gen lock now calls 00652140 and 00652190 by address; S0103 and S0048 re-applied in native
  code; S0131's test fixed).
- Older items HANDOFF lists as not done: steps' foot targets clear of world geometry; the blow-ups
  after "down again"; the failed rises and their 6 s; the hand forces' cap (2026-12-02 entry);
  anything in a "Next action" that names Patrick and is still unanswered.
- On hold by Patrick (do not start): Stopping Power, Bowling Ball and Super Slam under New Physics,
  crippled-leg and fatigue effects on balance, per-NPC mass beyond the neutral default, armor and
  NPC balance fine-tuning, dismemberment and the other "later" features in docs/GUNPLAY.md.
