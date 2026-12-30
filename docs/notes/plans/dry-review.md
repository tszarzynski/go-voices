# Code dryness review, 30 Dec 2026

Two read-only reviews of the Rust core and the Swift shell, for dryness and for clean, modular components; the findings checked against the code. Batch 1 (nothing the user would notice) was done on `dry-batch-1`, batch 2 on `dry-batch-2` (all six, "All six", 30 Dec; the unknown wave worded "Wave 3·12" everywhere). What's left, in the order proposed; each waits for the user's word (`status.md`, Parked).

## Batch 2, done: small fixes the user would notice

Checked with the user in the app on 30 Dec: "bass 808" finds 808 Kit with Long Bass; "pno ac" lists the Ac.Pno waves; Reset Key, faded, shows its tooltip; and on the GO:KEYS, with Follow on, the Kit Editor shows each drum struck (kick, snare, hi-hat), none wrongly.

- **Reset Key's tooltip.** It's disabled while faded, so its tooltip is lost (`KitWindow.swift`, Reset Key). The other Reset pads use `ResetButton`, which keeps it.
- **The kit's key follow reads raw bytes.** `kit.rs` (`follow_played`) scans `bytes.windows(3)`, so three bytes inside a SysEx can look like a note. It should read whole messages (`go_keys::messages`). The Looper's note-on/off match is written twice (`looper/src/lib.rs`).
- **One search matcher.** Sounds match word by word (`catalogue::Query`). Presets (`app.rs`) and waves (`layers/waves.rs`) match the query as one phrase, so "warm pad" finds "Pad Warm" only among sounds.
- **Wave names worded three ways.** An unknown wave is "Wave 3·12" in Layers and "Wave 12" in the kit (`layers/waves.rs`, `view/kit.rs`, `view/diagram.rs`). One `wave_view` belongs in the view, its words in `words.rs`.
- **Wave stepping twice.** `kit.rs` (`step_wave`) falls back to the nearest wave; `layers/waves.rs` doesn't. One `waves::next` and one `waves::pair` should serve both.
- **The first tag parsed from display text.** `SoundList.swift` splits the core's tags on " · ". The core should send a list.

## Batch 3, done: component structure (nothing the user would notice)

Done on `dry-batch-3` (30 Dec, "move on to batch 3"), each view drawn as before:
`ControlView::new`/`picked_from` and `ChoiceView::new`; `.rowTitle` and
`.listRow` (the scroll-bar inset a token) for the preset, sound, tree and wave
rows; `.rowInset()` and one `DeviceRow` (the P-6's without a button);
`.diagramBlock` for the three block buttons; `ChoicePads` for a choice cell's
pads and the Looper's Quantise; `PresetActions` for the bar's and the row's
menus; `EffectsSheet.swift` split (its lines in `EffectLines.swift`, `Link` and
`Lines` renamed `FlowLink` and `FlowLines` so as not to hide SwiftUI's `Link`),
`LayerControls.swift` split into it, `WavePicker`, `LayerRanges` and
`Modulation`; the shared diagram parts in `Design/Diagram.swift`; the bar in
`Arrangement/ArrangementBar.swift`; a `summary` text role; `.toolWindow`.

Left, and why: **one `ListRow` view** (the four rows differ in what they hold;
one title and one inset carry what they share); **`LabelledControl`** (two
cells, each a label over its control in two lines; a wrapper saves nothing);
**the black-key layout from `KeyAxis` or the core** (it touches the drawn
keyboard's geometry, best done with batch 4); **the Looper's key map** (it's
already a method of its own, outside the window's body, and reads the window's
private state).

The review as it was:

Swift:

- **One `ListRow`** for the preset, sound, tree and wave rows, the scroll-bar inset a token.
- **One row inset (`.rowInset()`) and one `DeviceRow`** for the device and card rows. The P-6 row is a DeviceRow without its button.
- **One `BlockFaceButton`** for the three kinds of diagram block.
- **One `LabelledControl`**, with the Looper's Quantise on ChoiceCell's choice row.
- **One `PresetActions`** for the bar's menu and the row's right-click menu.
- **The big files split up.** `EffectsSheet.swift` (913 lines, about 285 of them line routing) and `LayerControls.swift` (763 lines, four features).
- **Folders.** The shared diagram parts go in `Design/`, and the two Arrangement folders merge. The black-key layout should come from `KeyAxis` or the core.
- **The rest.** A `summary` text role, a `.toolWindowScene` modifier and the Looper's key map out of its window body.

Rust:

- **One `ControlView::new`** and `ChoiceView::new` for the six hand-filled view builders.

## Batch 4, done: larger refactors of the core

The user chose pieces 3 and 2 and the edits half of 1 ("3, 2, edits half of 1", 30 Dec) and approved one spec for them ("go ahead with the spec"). Done on `dry-batch-4`, nothing seen, heard or sent changed: `kit.rs` split into `kit/` (control, labels, reads, edit); each kit key and layer setting one row of one table (`Spec`: place, encoding, range, choices), checked by snapshots of every setting taken before the change (one row broken on purpose fails them); `KeyControl::WAVE_WORD` and `WAVE_NUMBER`; and `changes.rs`, the one store of changed bytes (now and was, kept whole, put back) both editors keep theirs in.

Parked: merging how the kit and the layers read from the keyboard and ask again (it changes what's sent: a check on the GO:KEYS), and the drawn keyboard's black keys from `KeyAxis` or the core (batch 3).

The review as it was:

- **One store of "read from the keyboard, plus edits"** for the kit and the layers (`kit.rs` `Kit`, `layers.rs` `Layers`). The copies have drifted in how a read finishes and retries; this touches what's sent.
- **Each kit and layer control described in one row,** as `part.rs`'s `Spec` does, in place of five or six matches kept in step by hand. The wave-word controls should be listed once (`KeyControl::WAVE_WORD`).
- **`kit.rs` split as the layers are:** controls, words, edits and reads.
