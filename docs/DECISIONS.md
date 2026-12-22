# Decisions

Why tofi-rs is the way it is. One entry per decision: dependencies above all
(ARCHITECTURE.md §10.2), but also layouts, formats and trade-offs a newcomer would
question. Newest last. When a decision is reversed, add a new entry and point the old one
to it; don't delete history.

Format:

```markdown
## <YYYY-MM-DD> <short title>

**Decision**: <what>. **Why**: <the reason, the constraint>. **Alternatives**: <what else
was considered, and why not>. **Cost**: <weight, binary size, lock-in>, if any.
```

---

## 2026-12-05 The target architecture, from the rust template

### Layers and crate rules

**Decision** (the user, through the QA selector): tofi-rs follows the rust template's
layers (ARCHITECTURE.md §1.1): `libtofi-rs` holds the domain and the use cases together
(one frontend shares them, so a separate use-case crate would add nothing yet); the look
is the design system `tofi-rs-gui-ui`; the Wayland connection is the platform crate
`tofi-rs-wayland`. The crate rules are [CRATES.md](../crates/README.md), checked by the template's
`scripts/check_crates.py`; the crates stay at the repository root and keep their names.
**Why**: the frontends only read input and draw, so behaviour is the same everywhere and
tested without a UI; the compiler enforces the boundaries. **Alternatives**: moving every
crate into `crates/` (path churn for CI and packaging), a use-case crate in every
repository (busywork for one frontend). **Cost**: the refactor in ARCHITECTURE.md §0.

### UI: design system, screens as state + view model + view

**Decision** (the user): the UI's look lives in its own design system crate (tokens, atoms,
molecules; plain values, no domain), and each screen is state, a pure view model and a pure
view; widgets are props and render (ARCHITECTURE.md §4.1). **Why**: what a screen says is
tested without a terminal, its layout from a view model built by hand; the look is set in
one place. **Alternatives**: a design-system module inside the frontend (nothing stops
domain types leaking in), draw functions reading state directly (every test through the
screen).

### The Wayland connection in a platform crate

**Decision** (the user): the Wayland connection, surfaces, buffers, outputs and input are
`tofi-rs-wayland`, a library of their own: neither in the headless `libtofi-rs` nor in the binary
(ARCHITECTURE.md §4.1). **Why**: the domain stays testable without a compositor, and the
protocol plumbing, the look and the screens change and are tested apart. **Alternatives**:
Wayland in the library (not headless), or in the binary (protocol, look and screens mixed).

### Fakes at ports, no mock library

**Decision**: what tests can't use for real (time, input, a terminal, a service) sits behind
a port with a hand-written fake (ARCHITECTURE.md §7.7). **Why**: mocks pin how code works
inside and break on every refactor; fakes are asserted on results.

### Questions through the QA selector, up front

**Decision** (the user): agents ask every open question before a job, in the question
selector, each option with its pros and cons, the recommended one first (AGENTS.md rule
9); a point enters the docs only once agreed there (rule 12). **Why**: the user decides
what matters once, with the trade-offs in view, instead of finding a guess in the code.

### Dependabot: one grouped pull request

**Decision** (the user): dependabot groups every Cargo update, majors included, into one
weekly pull request, and every GitHub Actions update into another. **Why**: one pull
request a week to review, and the lockfile moves as a whole. **Alternatives**: majors in
pull requests of their own (more pull requests). **Cost**: a major that breaks the build
holds the whole group until it's fixed in that pull request.

### Workspace lints; `unsafe` denied, not forbidden

**Decision** (2026-12-06): the workspace warns on `missing_docs` and denies `unsafe_code`,
replacing the `#![deny(unsafe_code)]` each module repeated. Unsafe code is allowed, with
its reason, where it has no safe form: mapping the shared-memory pool (`shm`), Cairo
drawing into that memory through a raw pointer (`renderer`, `entry` and entry's tests),
and the drun tests that set environment variables. **Why**: one place for the lints every
crate follows; `forbid` cannot be lifted where the platform needs it. **Alternatives**: no
workspace lint for unsafe code (nothing stops it spreading).

### The design system takes the drawing; libtofi-rs keeps the state

**Decision** (2026-12-06): `tofi-rs-gui-ui` owns everything drawn: colours and the look
(`tokens`), the double-buffered canvas over the shared-memory buffer, the frame and its
clip (`atoms`), and the launcher drawn from a `Frame` of plain values (`molecules`), which
returns how many results fit, for paging. libtofi-rs's `Entry` keeps the state (input,
cursor, results, selection, paging) until the launcher screen takes it (step 1.5). The
crate's `renderer` feature gates Cairo and Pango, so the tokens, which the config and theme
need, build without them. The caller passes the logical size, so the design system needs
no scale arithmetic of the platform's. libtofi-rs's unused `renderer` module is removed
rather than moved: the canvas replaces it. `tofi-rs-gui-ui` is not published, like the
binary that uses it; libtofi-rs's published API loses its drawing (CHANGELOG). **Why**: the
design system may depend on no workspace crate (CRATES.md), and the screen, not the
design system, owns state. **Alternatives**: moving `Entry` whole (state and drawing in
the design system, against its rules); a gui-ui with no feature (the minimal build would
link Cairo). *(Superseded on 2026-12-08 below: rendering moved into `tofi-rs-gui-cairo`
and `tofi-rs-gui-vello`, leaving `tofi-rs-gui-ui` with tokens and the shared layout
contract only.)*

### The platform reports keys; the frontend decides what they do

**Decision** (2026-12-06): `tofi-rs-wayland` keeps the connection's state only (globals,
outputs, the surface and its buffers, keyboard and repeat, clipboard, the compositor's
close). A key press is queued as `Event::Key` (modifiers, evdev code, character), pasted
text as `Event::Paste` and `Event::PasteEnd`; tofi takes them after each dispatch, read of
the clipboard and repeat tick, in that order, and applies them to its launcher state
(`app/launch`, the screen in step 1.5), which asks the platform to start a paste when
Ctrl+V is pressed. The entry, the drun entries and the redraw, submit and close flags left
`WaylandState`. The evdev codes the keysym mapping returns are listed again in
`tofi_rs_wayland::evdev`: they are the kernel's fixed numbers, and neither crate may depend
on the other. libtofi-rs's `wayland`, `renderer` and `clipboard` features went with the
code they gated. **Why**: the platform knows no entries (CRATES.md), and the state belongs
to the screen. **Alternatives**: the platform calling back into the frontend for each key
(a dependency the wrong way, or a trait object in the dispatch); a shared crate for the
key codes (a crate for 27 constants).

### The launcher as a screen over two ports

**Decision** (2026-12-06): tofi's one screen, `screens/launcher`, holds the state (the
entry, every entry and its keywords, the query last filtered for, the drun entries, the
flags) and decides what was chosen (`Choice`: typed text, a result, or an app);
`keys/` applies the platform's events, `view_model/` gives the design system its `Frame`,
and `view/` draws it through a `Painter` port. `ui::run` loops over a `Platform` port
(wait for events, closed, begin a paste, present) until a choice or a cancel; `app` has the
real ports and carries the choice out (print, launch, history). The loop keeps the old
order: events, close, submit, then filter and draw. Start-up failures that panicked are
`RunError`s, printed with exit code 1. The `wayland` feature implies `renderer`, since a
launcher that doesn't draw has nothing to show. The query filter, a matching rule, moved to
`libtofi_rs::matching::filter`. **Why**: the template's GUI architecture (§4.1, §7.8): the
loop and the screen are tested with fakes, without a compositor. **Alternatives**: keeping
`wayland` without `renderer` (every cfg doubled, for a build that shows an empty window);
a panic hook to print the message (it would still exit 101). *(Note: on 2026-12-08 below,
`wayland` was decoupled from `cairo` so `vello`-only builds do not link Cairo.)*

Since 1.4, events the compositor sends while the window is set up (before the first
frame) are queued and applied once the loop starts, instead of being dropped; keyboard
focus normally arrives after that frame, so nothing changes in practice. Enter and a key in
the same batch still choose from the list as last drawn, as before.

## 2026-12-07 Enter chooses from the list its batch typed

**Decision**: the loop takes the choice as soon as an event in a batch submits, after
refiltering for the input typed so far; events after it in the batch are not applied.
**Why**: Enter and the keys before it in one batch (fast typing, a slow draw) chose from
the list as last drawn, so "gi⏎" in one batch launched the first entry instead of gimp.
C tofi filters in its key handler, so Enter there always chose from what was typed. This
replaces the 1.4 note above that kept the old behavior.

## 2026-12-08 Separate renderer crates (`tofi-rs-gui-ui` + `tofi-rs-gui-cairo` + `tofi-rs-gui-vello`) and runtime selection

**Decision** (the user, through the QA selector): split rendering out of `tofi-rs-gui-ui`
into one crate per rendering toolkit (`tofi-rs-gui-cairo` for Cairo + Pango,
`tofi-rs-gui-vello` for `vello_cpu` + `parley`), keeping `tofi-rs-gui-ui` as the
zero-rendering-dependency tokens and contract crate (`Color`, `Look`, resolved themes,
`Frame`, `Clip`, `clip_geometry`, `find_match_position`, `Error::Render`). In `tofi-rs`,
decouple `wayland` from `cairo`, make `cairo` the default renderer with `renderer` as a
backwards-compatibility alias, make `vello` an opt-in feature, and select between compiled
backends at runtime with `--renderer <cairo|vello>` / `[base].renderer` (defaulting to
`cairo` when both are compiled, or the sole compiled backend otherwise; requesting an
uncompiled backend or building `wayland` with no renderer fails cleanly at start-up naming
the missing Cargo feature). **Why**: the compiler and `scripts/check_crates.py` enforce
strict toolkit isolation even under `--all-features`; `tofi-rs-gui-ui` needs no feature
flags or `unsafe`; users can build a Cairo-free binary with
`--no-default-features --features wayland,vello,history,logging` or compare both renderers
side by side in one binary. **Alternatives**: both backends inside `tofi-rs-gui-ui` behind
Cargo features (no crate-level isolation under `--all-features`, feature-gating clutter);
compile-time priority with no `--renderer` flag (enabling `--features vello` would either
silently change default behaviour or be unreachable in `--all-features`). **Cost**: two
extra workspace crates (manifests, READMEs, CI coverage entries) and making shared layout
helpers `pub` on the unpublished `tofi-rs-gui-ui` crate.

## 2026-12-08 `vello_cpu` 0.5 and `parley` 0.14 dependencies (`tofi-rs-gui-vello`)

**Decision**: `tofi-rs-gui-vello` depends on `vello_cpu = "0.5"` (`default-features = false`,
features `["std", "text", "u8_pipeline"]`) and `parley = "0.14"` (`default-features = false`,
features `["system"]`), and `deny.toml` allows the permissive `ISC` license (used by
`libloading`, pulled in by `fontique` / `yeslogic-fontconfig-sys`, which links
`libfontconfig`). **Why**: provides a pure-Rust CPU 2D vector and text rendering stack
(Linebender ecosystem) with zero Cairo, Pango, HarfBuzz, GLib, or X11 dependencies, SIMD
acceleration (`u8_pipeline`), OpenType shaping (`harfrust`), variable fonts, font features,
and glyph hinting (`glifo`/`skrifa`). `png` and `multithreading` are omitted from
`vello_cpu` (no PNG glyph decoding needed; avoids Rayon thread-pool startup cost on a
short-lived launcher); `complex-scripts` is omitted from `parley` (entries are single-line
labels, so multi-megabyte line-break dictionaries add nothing). **Alternatives**:
`tiny-skia` + `cosmic-text` (the user specifically requested `vello_cpu` + `parley`);
enabling `vello_cpu/multithreading` (higher startup overhead for a single-window launcher).
**Cost**: adds ~75 crates to `Cargo.lock`; stripped release binary grows from 3.0 MiB
(Cairo-only, 41 shared libs) to 6.4 MiB (Vello-only, 13 shared libs; or dual-backend);
cold init + 600×400 render in release mode (`scripts/measure.py -n 30`) is 56.52 ms median
(14.3 MB peak RSS) vs 45.95 ms (21.9 MB peak RSS) for Cairo; `parley 0.14` requires
Rust 1.96+.

## 2026-12-21 Quick gate per commit, all gates before a push

**Decision**: every commit passes `scripts/gates.sh quick` (formatting, clippy and tests at
the default level); the full `scripts/gates.sh` runs once, before a push and before an
agent reports a job done (AGENTS.md rule 1, ARCHITECTURE.md §11). **Why**: the full run
builds clippy and the tests three times, too slow for small commits; the quick gate still
keeps each commit building and passing its tests, so commits can be cherry-picked and
bisected. **Alternatives**: the full gates on every commit (slow, and it pushes towards
bigger commits); only `cargo check` and fmt per commit (a commit with a failing test can
land). **Cost**: a failure at another feature level, in the docs or in `cargo deny` shows
up at the end of a job instead of at the commit that caused it.

## 2026-12-21 `cargo update` at the start of every job

**Decision**: every job starts with `cargo update`; a changed `Cargo.lock` passes the quick
gate and is committed on its own, `chore: bump deps`, before any other change (AGENTS.md
rule 7, WORKFLOW.md phase 0). **Why**: the work is built and tested against current
dependencies, and the bump can be cherry-picked or reverted apart from the work.
**Alternatives**: updating once before a push (the work was tested against stale
dependencies; a break shows up late); folding the lock into the first change (unrelated
churn in that commit). **Cost**: one more commit in most jobs.

## 2026-12-21 Manual upgrades weighed, never silent

**Decision**: after `cargo update`, agents check what it could not apply (new majors) and
new APIs of updated crates; each that would improve the project goes to the user in the QA
selector with its pros, cons and price, and is done only if picked (AGENTS.md rule 7,
WORKFLOW.md phase 0). **Why**: a major upgrade can remove code or speed things up, but it
can also break an interface or raise the MSRV; the user decides with the trade-off in
front of them. **Alternatives**: waiting for dependabot's weekly pull request (no
assessment of what the upgrade buys); upgrading majors without asking (surprise breakage).
**Cost**: one more question in jobs where an upgrade is worth it.

## 2026-12-21 Smallest commits, one changelog commit per job

**Decision**: each commit is the smallest change that stands on its own (builds, passes the
quick gate, carries its tests and the docs it makes true); CHANGELOG lines are written
together in one `docs: update changelog` commit before a push (AGENTS.md rule 2,
WORKFLOW.md § Commits). **Why**: small commits can be cherry-picked onto other branches and
reverted alone; a CHANGELOG line in each commit makes nearly every cherry-pick conflict on
`CHANGELOG.md`. **Alternatives**: the changelog line in each commit (complete commits, but
conflicting cherry-picks); tests, code and docs in separate commits (a fix could be picked
without its regression test, and a test-only commit fails on its own). **Cost**: a
cherry-picked change needs its changelog line picked or written by hand.

## 2026-12-21 The user picks the branch

**Decision**: agents always ask, in the QA selector, which branch a change goes into (a new
branch, the current one, or another), even when nothing else is open (AGENTS.md rule 9).
**Why**: where a change lands (a pull request, a release branch, straight onto the default
branch) is the user's decision, and a wrong guess means moving commits around.
**Alternatives**: always a new `feat/`/`fix/` branch (wrong when the user works on one
branch, or wants the change on an existing one). **Cost**: one question in every job.

## 2026-12-21 Skills in `.agents/skills`, linked for Claude Code

**Decision**: the skills live in `.agents/skills/`, which Codex and Antigravity read; the
symbolic link `.claude/skills` points there for Claude Code, which reads only
`.claude/skills/`. **Why**: one copy of each skill for every agent; the vendor-neutral path
is read by two of the three without help. **Alternatives**: a copy per agent (they drift
apart); `.claude/skills` as the real directory and `.agents/skills` as the link (the same,
with the link on the side of the agents that read the shared path). **Cost**: a Windows
clone without symbolic links enabled (`core.symlinks`) gets a text file instead of the
link, and Claude Code finds no skills there.

## 2026-12-21 One `AGENTS.md` for every coding agent

**Decision**: `AGENTS.md` holds the instructions for every agent, with a table of what
each one reads, where its skills are and which tool is its QA selector (Claude Code
`AskUserQuestion`, Codex `request_user_input`, Antigravity `ask_question`), and how to
ask without one. `CLAUDE.md` only imports it (`@AGENTS.md`), because Claude Code reads
`AGENTS.md` itself only when there is no `CLAUDE.md`. **Why**: Codex, Antigravity and most
other agents read `AGENTS.md`; one file means no two agents follow different rules
(AGENTS.md rule 12). Procedures stay in `docs/agents/` and the skills, so `AGENTS.md`
stays short, well under Codex's 32 KiB and Antigravity's 24 KB per-file limits.
**Alternatives**: a file per agent (`CLAUDE.md`, `GEMINI.md`, ...) with copied rules
(they drift apart); a symbolic link `CLAUDE.md` → `AGENTS.md` (no place for lines only
Claude Code needs, and Claude Code's editing tools refuse to write through it).

## 2026-12-21 Crates in `crates/`

**Decision**: the crates sit in `crates/`, each in the folder of its name, as in the
template; they were at the repository root. **Why**: the user asked for it: the root keeps
the workspace, docs and scripts apart from the crates, and the layout matches the
template's other projects. `libtofi/` and `tofi/` became `crates/libtofi-rs/` and
`crates/tofi-rs/`, the names of their packages. **Alternatives**: the crates at the root
(the old layout).

## 2026-12-21 `libtofi-rs` is `tofi-rs-core`

**Decision**: the domain crate is `tofi-rs-core` (folder `crates/tofi-rs-core`, Rust path
`tofi_rs_core`), the template's name for it, instead of `libtofi-rs`. **Why**: the user
chose the template's names for this project. crates.io keeps `libtofi-rs` at its last
version; `tofi-rs-core` is a new name there. **Alternatives**: keep `libtofi-rs` (no
rename for dependents, but unlike the template).

## 2026-12-21 crates.io publishing off for now

**Decision**: `deploy.yml`'s crates.io job is commented out; a tag makes the GitHub
release only. **Why**: the user stopped crates.io publishing until they decide what
happens there to the renamed crates. **Alternatives**: keep publishing (it would publish
the new names before that decision).

## 2026-12-21 The crate rules in `crates/README.md`

**Decision**: the crate rules (the graph, what each crate may depend on, who owns what)
moved from `docs/CRATES.md` to `crates/README.md`, where the template keeps them.
**Why**: the user asked for a README at the `crates/` level, as in the way* projects; the
rules are what that README says, so one file holds them. **Alternatives**: keep
`docs/CRATES.md` and add a short `crates/README.md` pointing to it (two files to keep in
step).

## 2026-12-22 The Wayland connection on smithay-client-toolkit

**Decision** (the user, through the QA selector): `tofi-rs-wayland` is built on
`smithay-client-toolkit` 0.21 (default features off: no calloop, no xkbcommon) where it
has a module (registry, compositor, outputs with `zxdg_output_v1`, seat and pointer,
layer shell, shared memory, cursor shape, data device), and dispatches the rest raw:
`wp_fractional_scale_v1` and `wp_viewporter` (sctk has neither) and `wl_keyboard` (sctk's
needs its xkbcommon feature and repeats keys only through calloop; tofi-rs keeps its own
keymap, repeat timer and physical keybindings). Globals are bound at sctk's highest
versions: `wl_compositor` 6 (was 4), `wl_seat` 10 (was 7), `zwlr_layer_shell_v1` 4 (was
3); `wl_output` 4, `zxdg_output_manager_v1` 3 and `wl_data_device_manager` 3 as before;
`wp_cursor_shape_manager_v1` is new.

What changes with it:
- **Integer scale**: without a fractional scale, the buffer follows the scale the
  compositor prefers for the surface (`wl_surface.preferred_buffer_scale`, or the outputs
  it is on, as sctk tracks it) before the target output's `wl_output.scale`.
- **Cursor**: on enter, the pointer is set to the default arrow through
  `wp_cursor_shape_v1` when the compositor has it and `hide_cursor` is off; before, it kept
  whatever cursor it came with.
- **Clipboard**: the selection offer is sctk's: a replaced offer is destroyed, and a
  drag-and-drop offer no longer replaces the clipboard's (both noted in AUDIT.md).
- **Buffers**: the pool is sctk's `RawPool`; the pool and both buffers are destroyed with
  it. The two buffers still alternate without waiting for `wl_buffer.release`.
- **API** (breaking for code using `tofi-rs-wayland` directly): `Anchor` is sctk's
  (`Anchor::TOP`…), `WaylandState`'s compositor, shm and layer shell are sctk's states
  instead of options, `ShmPool` has no type parameter, `SurfaceState::layer_surface` is a
  sctk `LayerSurface`.

**Why**: the user's choice: less protocol code to keep (sctk does the binding, the
outputs, the configure acks, the offers and the pointer frames), at sctk's protocol
versions. **Alternatives**: keeping the raw `wayland-client` code. **Cost**: a dependency
with its own release pace; `tofi-rs-wayland` no longer depends on `wayland-protocols-wlr`
or rustix's `mm`.

## 2026-12-22 Requirements name the major only

**Decision** (the user): dependency requirements in the `Cargo.toml` files name the major
only: `"1.2.3"` and `"1.2"` become `"1"`; before 1.0 the minor (`"0.32"`); `0.0.z`
requirements and those with an operator (`=`, `~`, ranges) are unchanged. **Why**: the
user's choice: an update within a major changes only `Cargo.lock`, which keeps the exact
versions; the manifests change for a new major. **Alternatives**: full `x.y.z`
requirements (every update edits the manifests). **Cost**: the manifests no longer state
the lowest version the code works with; a minimal-versions resolution could pick a release
without an API the code uses.

## 2026-12-22 No `unsafe` for the keymap or the drun tests

**Decision** (the user asked for every `unsafe` block that has a safe form without losing
speed to go): the keymap the compositor sends is read with one positional read (`pread`,
`FileExt::read_exact_at` at offset 0) and compiled with `xkb::Keymap::new_from_string`,
instead of `unsafe` `Keymap::new_from_fd`, which maps it. drun reads its environment
(`LANG`/`LANGUAGE`, `XDG_CURRENT_DESKTOP`) into a private `Session` once per scan or cache
access, and `XDG_DATA_HOME`/`HOME`/`XDG_DATA_DIRS` into `application_dirs_from`; the
public functions read the process environment and hand it on, and the tests pass the
values in instead of calling `std::env::set_var`. **Why**: no `unsafe`. A positional read
neither uses nor moves a file offset the compositor may share between clients (the 0-byte
read the mapping was brought in for), and a file shorter than it announced is an error
instead of a `SIGBUS`. `set_var` while another test thread reads the environment is
undefined behaviour, which the tests' lock covered only among themselves. **Alternatives**:
keeping both. **Cost**: one copy of the keymap (a few dozen kilobytes) per
`wl_keyboard.keymap`, which comes at start and on a layout change; drun reads the
environment once per scan instead of once per desktop file.
Kept `unsafe`: Cairo and vello drawing into the shared-memory pool through a raw pointer
(`Canvas::new`, `Launcher::new`, `ActivePainter::new`). cairo-rs only takes borrowed pixels
through `ImageSurface::create_for_data_unsafe`, and drawing into memory the surface owns
would add a copy of the frame on every paint. vello's canvas shares the painter's
constructor, so making it alone safe would leave that `unsafe` in place.
