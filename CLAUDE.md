# Go:Voices: notes for agents

A Mac app that browses, arranges and edits the sounds of a Roland GO:KEYS
(GO-61K) over Bluetooth MIDI. The keyboard is a JUNO-DS inside: the app
reaches its 1,408 sounds, 33 drum kits, layers and effects. Users' docs are
at https://tszarzynski.github.io/go-voices/ (`docs/`, MkDocs).

## Where the knowledge is

| Read | When |
|---|---|
| `docs/notes/status.md` | First, for any "what's next" or open work: the **only** live list of to-dos, checks and parked ideas |
| `docs/notes/decisions.md` | Before proposing features or changing behaviour: what's in scope, what was decided and why, in the user's words |
| `docs/notes/invariants.md` | Before any change: the rules that must always hold, and the test or check that enforces each. Don't break one without the user's word |
| `docs/design-system.md` | Before any UI work: tokens, components and **Rules** |
| `docs/go-keys-midi.md`, `docs/hardware.md` | Before touching MIDI: every address, value and what was checked on the keyboard |
| `docs/notes/p6-midi.md` | The P-6 (Looper) |
| `docs/notes/plans/` | History: one finished plan per feature, with what was heard on the keyboard. Open items there point to `status.md` |
| `docs/notes/visual-review.md`, `docs/notes/looper-backlog.md` | Why the UI looks as it does; the Looper's history |

When something is decided or done, update `status.md` / `decisions.md` in
the same commit. Don't start a new to-do list anywhere else.

## Layout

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
```

## How to work here

- **Before any commit that may be pushed, and always before a tag:** `just`
  and `just check-nostd` both pass.
- **Mac build only when it can matter:** a change to Swift, or to types the
  shell sees (`Event`, `LoopEvent`, `ViewModel` and view types, effect
  operations). Say when you skipped it. Before the user looks at anything,
  `just apple run` (a plain `just apple build` doesn't update their copy).
- **Quit and reopen the app yourself** (`osascript … quit`, then `pkill`,
  then `open`/`just apple run`); never ask the user to.
- **Words, symbols and repeated UI have one home:** core labels in
  `shared/src/words.rs`; app words in `Wording.swift`; symbols in `Symbol`;
  UI written twice becomes a component. Sweep the whole app, not just the
  spot in hand.
- **The core works in values; the shell words them.**
- **Git:** features on branches, merged into `main` by fast-forward at the
  user's word, no pull requests. Commit messages are sentences saying what
  changed. Never push or tag without being asked. Release notes are
  `docs/releases/vX.Y.Z.md` (the release workflow reads them).
- **Keyboard tests with the user:** one ~20 s step per message, exact
  instructions, and wait for them to say go.
- **The Looper is behind a feature switch** (About › Experimental, off by
  default): keep it and the P-6 out of the published docs and of Help shown
  while it's off.
- Blume is gone: don't use it.
