# Go:Voices: notes for agents

A Mac app that browses, arranges and edits the sounds of a Roland GO:KEYS
(GO-61K) over Bluetooth MIDI. The keyboard is a JUNO-DS inside: the app
reaches its 1,408 sounds, 33 drum kits, layers and effects. Users' docs are
at https://tszarzynski.github.io/go-voices/ (`docs/`, MkDocs).

## Where the knowledge is

| Read | When |
|---|---|
| `docs/notes/status.md` | First, for any "what's next" or open work: the **only** live list of to-dos, checks and parked ideas |
| `docs/notes/decisions.md` | Before proposing features or changing behaviour: what's in scope, what was decided and why, in the user's words. Numbered D-n: cite them in commits |
| `CHANGELOG.md` | What changed for users since the last release (Unreleased); a line per change merged |
| `docs/notes/retros.md` | When the user corrects you: log it there at once. At a retro: the measures |
| `docs/notes/invariants.md` | Before any change: the rules that must always hold, and the test or check that enforces each. Don't break one without the user's word |
| `docs/design-system.md` | Before any UI work: tokens, components and **Rules** |
| `docs/go-keys-midi.md`, `docs/hardware.md` | Before touching MIDI: every address, value and what was checked on the keyboard |
| `docs/p6-midi.md` | The P-6 (Looper) |
| `docs/notes/plans/` | History: one finished plan per feature, with what was heard on the keyboard. Open items there point to `status.md` |
| `docs/notes/visual-review.md`, `docs/notes/looper-backlog.md` | Why the UI looks as it does; the Looper's history |

When something is decided or done, update `status.md` / `decisions.md` in
the same commit. Don't start a new to-do list anywhere else.

## Layout (drawn in `docs/guide/architecture.md`)

- `shared/`: the Crux core. **It makes every decision**, MIDI framing and
  pacing included (`app/outgoing.rs`), and hands the shell a view model.
  Undo is `history.rs` + `app/undo.rs`.
- `catalogue/` (sounds, kits, waves, tags, search) and `looper/` (clips,
  transport): `no_std`.
- `shared_ffi/`: BoltFFI bridge and Swift type generator.
- `apple/`: the SwiftUI Mac shell. It only opens devices, passes MIDI packets
  through, runs timers and draws. iPhone/iPad code is parked, not built.
- MIDI device handling comes from crux-midi (github.com/tszarzynski/crux-midi,
  by tag); it's shared with other projects, so keep changes to it additive.
- Tests: `shared/tests/app/` drives the core through a fake shell
  (`shell.rs`); `sim.rs` is a simulated GO:KEYS memory; `consistency.rs`
  checks random runs (with Undo) leave the keyboard as a fresh launch would.

## Commands

```sh
just                 # source checks of the invariants, fmt, clippy (pedantic + nursery, warnings are errors), docs, tests
just check-nostd     # catalogue, looper and core without std (thumbv7em): CI runs it, `just` doesn't
just apple run       # build the Mac app and (re)open it: the copy the user runs
just apple build     # Mac build only (regenerates Swift types and the Xcode project)
just hooks           # once per clone: git runs the quick checks (.githooks/pre-commit) before every commit
```

## Who decides what

Reversible choices are made by whoever is closest; ones that are hard to
undo, or that the user sees or hears, wait for the user. In use since
10 December 2026 ("looks good for now"); reviewed at the first retro.

| The agent decides, and reports it | The agent proposes, then goes ahead unless the user objects | The user decides |
|---|---|---|
| Code structure and names inside the code; refactors that keep every invariant; tests and test tools; agent notes and their wording | UI changes within the design rules; Help and docs wording; Rust dependencies; how much the test suite costs to run | Scope and features; anything the user sees or hears changing; releases, pushes and tags; removing a feature; adding, changing or breaking an invariant; writing to the keyboard beyond invariant 16's list; non-Rust dependencies; crux-midi |

**Autonomy grows with checks.** An area with strong automatic checks (the
core: the simulated keyboard, the random runs, the invariants) earns more
room; one checked only by review (the UI's look) gets less. The user widens
the first column as the agent proves reliable in an area, at a retro.

**Asking.** One question at a time, standing on its own, about the work in
hand (one about later work waits in `status.md`): what it's about; the flow
now, step by step; each option's flow, pros and cons; a recommendation and a
default. Words the user sees, not code. **Questions first:** no code while
one is open, the user's own included. Ask, rather than guess, when:
confidence is low; the request is ambiguous; the work falls outside it; an
invariant or a decision is in the way (say which; never work round it).

## Definition of done

A change isn't done until:

1. a test fails without it and passes with it (run it against the old
   code), where behaviour changed; a new check, by its exit status;
2. `just` and `just check-nostd` pass; the Mac build too if the change can
   reach the app (below);
3. `just apple run` if the user will look at it; a change they'd hear gets
   a check in `status.md` ("To check on the GO:KEYS"), done with them before
   the release: tests show the simulated keyboard behaves, not the real one;
4. `status.md`, `decisions.md` and `CHANGELOG.md` (Unreleased) say what
   changed, in the same commit; text users read (docs, READMEs, Help) has
   been through the humaniser (`humanizer:humanizer`), every time;
5. before merging into `main`: a fresh-context review (`/code-review`), its
   findings fixed or answered. Ask it also: does each new test fail without
   the change; for what's saved or sent, what do a rename, a reorder, a new
   case, a changed default, an older or a newer build do to data kept?

Scale it: a spec (`/feature`) for work over an hour; a review per merge.
**Design check first** for anything kept, identifying or copied: kept by an id
(never a name or place)? A rename, reorder, older build? Which library or Apple
part does it? Reviewed fresh, then code.

**Every report ends with:** *Verified* (and how), *Not verified*, *Decided
without you* (anything from the first two columns above), *Needs you*.

## How to work here

- **Checks by stage:** iterating, only the tests of what changed (no `just`,
  no Mac build, no commit a step); a merge, `just` once (it runs
  `check-nostd`); a push or tag, `just` and the Mac build. Notes: `just check`.
- **Mac build only when it can matter** (Swift, or shell-facing types); say
  so when skipped; always when asked. Before they look, `just apple run`.
- **Quit and reopen the app yourself;** never ask the user to. **But never
  take over the laptop unasked:** pointer, keys or focus (`click`, `drag`,
  `scroll`, `type`, the app brought to the front): say what and for how long,
  and wait for the user's yes, each time.
- **Words, symbols and repeated UI have one home:** core labels in
  `shared/src/words.rs`; app words in `Wording.swift`; symbols in `Symbol`;
  UI written twice becomes a component. Sweep the whole app, not just the
  spot in hand.
- **The core works in values; the shell words them.**
- **Git:** features on branches, fast-forwarded into `main` at the user's
  word. Commits are sentences saying what changed, with `Fixes-main: none`
  or the commit fixed (hook-checked). Never push or tag unasked. Release
  notes: `docs/releases/vX.Y.Z.md`, from `CHANGELOG.md` (`/release`).
- **Keyboard tests with the user:** one exact ~20 s step a message; wait for go.
- **The P-6 is behind a switch** (About › Experimental › External MIDI
  device, off by default): while it's off, nothing in the app shows it. The
  docs say it's there (D-81). Blume is gone: don't use it.
- **Every correction the user gives goes in `retros.md`'s log at once;** one
  given twice becomes a check or an invariant.
- **Keep the context small:** a wide search across many files goes to a
  helper agent that returns only its conclusion; read only the parts of a
  file you need.
- **Another session in the repo: always a worktree of your own** (as
  `~/Sites/go-voices-presets`), its own branch, merged into `main` one at
  a time, `just` passing on each; never edit or build in the shared one.
- **Keep the notes small** (the Stop hook checks): `CLAUDE.md` 150 lines,
  `status.md` 200, `decisions.md` 300. Move finished items out (`status.md`
  keeps only what's open); archive old decisions rather than grow the files.
- **A retro after each release,** five minutes with the user: what slowed us,
  what went wrong, what to change; and three measures: corrections repeated,
  bugs found after merge (`Fixes-main:`), time to release. Each answer
  changes a rule, a check or a skill, or removes one not earning its cost.

## Skills (`.claude/skills/`)

- `/feature`: a one-page spec for work over about an hour, for the user's
  approval before building.
- `/device-check`: a check on the GO:KEYS or the P-6 with the user, step by
  step, its result recorded in `status.md`.
- `/ui-shot`: drive the running app and take screenshots (`tools/ui/`).
- `/release`: changelog to release notes, checks, push and tag, at the
  user's word.
