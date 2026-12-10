# Building

Go:Voices is open source: the code is on [GitHub](https://github.com/tszarzynski/go-voices), where you can also [report a problem](https://github.com/tszarzynski/go-voices/issues).

## What you need

A Mac with:

- Xcode 16 or later
- Rust, through [rustup](https://rustup.rs) (`rust-toolchain.toml` installs the targets)
- [`just`](https://github.com/casey/just), [`xcodegen`](https://github.com/yonaskolb/XcodeGen) and, optionally, [`swiftlint`](https://github.com/realm/SwiftLint): `brew install just xcodegen swiftlint`
- [`cargo-nextest`](https://nexte.st): `cargo install cargo-nextest`
- the BoltFFI CLI, at exactly this version: `cargo install boltffi_cli@0.30.1`

`just apple doctor` checks that the Apple tools are in place, and `just hooks` (once per clone) has git run the quick checks before every commit.

## Commands

```sh
just                 # format check, clippy (pedantic + nursery), doc links and tests
just check-nostd     # build the catalogue and core without std
just apple build     # Swift types, BoltFFI package, Xcode project, Mac build
just apple run       # build the Mac app and open it, without Xcode
just apple test      # the shell's own tests (range dragging), on the Mac
just apple open      # generate everything, then open it in Xcode
just import-sounds   # rebuild the catalogue (needs GO:Plus cloned next to this repo)
just docs            # serve these pages locally, with live reload
```

The Xcode project, the Swift packages and the generated types aren't committed: `just apple build` (or `just apple open`) makes them.

## How it's built

The app is a [Crux](https://github.com/redbadger/crux) app. A Rust core makes every decision, MIDI framing and pacing included, and hands the Swift shell a view model to draw. The shell only opens devices, passes raw MIDI packets along and runs timers.

| Path | What |
|---|---|
| `catalogue/` | The sounds and their data: `data/patches.tsv`, the drum kits read from the keyboard (`data/kits.tsv`) and the waves each sound plays (`data/sound-waves.tsv`). Also categories, banks, tags and search. `no_std`. |
| `shared/` | The Crux core: the sidebar's places, search, selection, favourites and recents, the parts and their keys, every editor's settings and their SysEx, saved settings, and the view model. |
| `shared_ffi/` | The BoltFFI bridge and the Swift type generator. |
| `apple/` | The SwiftUI app for macOS 15 (XcodeGen). The iPhone and iPad code is kept but not built. |
| `docs/` | These pages (MkDocs), the MIDI reference and the release notes. `docs/notes/` holds the working notes, for agents and developers, and isn't published. |
| `tools/import-sounds/` | Rebuilds `patches.tsv` from GO:Plus's `GO-sounds.md`. |
| `tools/ui/` | Helpers that drive the Mac app (click, type, screenshots), for checks and docs images; `just ui-tools` builds them. |
| `tools/hooks/` | The Claude Code hook run when an agent finishes (`.claude/settings.json`): the invariants' source checks, and a reminder to update the notes. |
| `tools/probes/sounds.py` | Reads every sound's layers and waves from a connected keyboard into `sound-index.json` (about 13 minutes). `tools/catalogue/sound_waves.py` then turns that into `sound-waves.tsv`. |

What the app writes to the keyboard, and what we learned by trying it, is in [The GO:KEYS over MIDI](../go-keys-midi.md).

## CI

- `.github/workflows/checks.yml` runs `just` and the `no_std` build on every push and pull request.
- `.github/workflows/mac-app.yml` builds the Mac app and publishes it as a release when a `vX.Y.Z` tag is pushed. To try a build before tagging, run it by hand from the Actions tab (Run workflow). The release text comes from `docs/releases/<tag>.md`.
- `.github/workflows/docs.yml` publishes these pages to GitHub Pages on every push to `main` that changes them.

## Other platforms

The iPhone and iPad versions are on hold. The plan's [iOS parked](https://github.com/tszarzynski/go-voices/blob/main/docs/notes/plans/go-voices.md#ios-parked-2026-12-02) section explains how to bring them back.

The core makes every decision, so another platform needs only a shell: one that opens MIDI devices, passes packets along, runs timers and draws the view model. A shell for Windows, Linux, Android or the web can be developed on request: [open an issue](https://github.com/tszarzynski/go-voices/issues) to ask.
