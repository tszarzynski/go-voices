# Invariants

Rules that must always hold. Each says why, and what enforces it: a test
or a check that fails if it breaks, or review where no machine can tell.
**Don't break one without the user's word;** if a change needs to, say so
first. A new invariant comes with its enforcement, or says plainly that
review is all there is. Tests are in `shared/tests/app/` unless named
otherwise. Decisions behind them are in `decisions.md`.

## The keyboard and MIDI

### 1. The keyboard ends as the saved settings say

Whatever the run of changes, Undo and Redo among them, the GO:KEYS ends
exactly as a fresh launch with the same saved settings would leave it.

- **Why:** the app's whole promise; a byte left behind is a sound that
  plays wrong with no sign on screen.
- **Enforced by:** `consistency.rs`, 100 random runs on the simulated
  keyboard (`sim.rs`): sounds, parts, keys, presets, layer, drum kit and
  effect edits; with Undo and Redo; and undone all the way back and redone
  forward.

### 2. One message every 10 ms per keyboard, a newer write replacing one waiting

- **Why:** a GO:KEYS loses SysEx sent faster over Bluetooth (checked: a few
  KB at once lost messages, one every 10 ms lost none of 15.5 KB). Replacing
  a waiting write to the same place keeps a knob drag from lagging.
- **Enforced by:** `keyboard::messages_to_a_keyboard_go_one_every_10_ms`;
  crux-midi's outbox tests (`a_newer_value_replaces_a_waiting_one_in_its_place`,
  `a_newer_value_after_a_message_without_a_key_goes_last`).

### 3. A value of several bytes is read and written whole

- **Why:** the keyboard ignores a write of part of one (wave numbers, LFO
  rates, nibble values).
- **Enforced by:** `reads::values_of_several_bytes_are_written_whole`,
  `kit::a_wave_is_written_whole`, the unit test
  `a_value_of_several_bytes_is_changed_whole` in `shared/src/kit.rs`, and the made-whole tests in
  `persistence.rs` for older saved edits.

### 4. Parts the app doesn't play are silent and off the keys

Of parts 1–7, those not played get level 0 and their keys off; part 8
(Loop Mix's) only loses its keys.

- **Why:** a key range only filters the keyboard's own keys: without level
  0, MIDI on that channel (Live, the looper) plays whatever the last preset
  left there.
- **Enforced by:** `parts::a_preset_of_fewer_parts_leaves_the_rest_silent_not_only_off_the_keys`.
  Part 8's treatment is open (`status.md`).

### 5. The core writes every MIDI byte; the shell only transmits

- **Why:** one tested place for framing, pacing and every address; a shell
  for another platform needs no MIDI knowledge.
- **Enforced by:** `just invariants` (part of `just check`) fails if the
  Swift shell holds a SysEx start or end byte; review for the rest (no
  message building, no pacing in Swift).

### 34. Nothing is published by accident

A preset the app comes with is a draft until it's marked published, with
the release it first came with (`"published": "1.0.1"` in
`shared/data/classics.json`). Drafts are added only by a build from source
(debug assertions on), never by a release. What a release comes with is
snapshotted; a commit that changes it says why (`Published:`).

- **Why:** the user (14 Dec 2026): "i want to have a full control that
  nothing gets published accidentally" (D-67). Drafts to pick between were
  shipped before (Rip Groove A, B, C since 1.0.1).
- **Enforced by:** `classics::tests::a_release_leaves_the_drafts_out`;
  `classics::the_published_presets_are_as_snapshotted`, with
  `tools/checks/says-why.sh` (commit-msg hook and CI) asking for
  `Published:`; `just invariants` fails if a profile turns debug
  assertions on or the release workflow stops building optimised;
  `/release` lists the drafts left out.

### 31. Every byte of a data set is 7-bit

A data set for the keyboard is built only from 7-bit bytes (`codec::U7`):
`go_keys::dt1` takes nothing else, an encoding gives none for a value it
can't write, and bytes from elsewhere are checked as they're turned into
one (`go_keys::write`), which sends nothing if one isn't. Every setting
names its own encoding and range, and its range is one its encoding can
write.

- **Why:** a byte of 128 or more is a status byte: it ends the message
  there and starts another, so the keyboard takes the rest as something
  else. A setting's encoding and range fell to a default when none was
  given (11 Dec 2026, D-55).
- **Enforced by:** the type (`dt1(address: [U7; 4], data: &[U7])`); the
  build (clippy's `wildcard_enum_match_arm` denied where encodings,
  ranges and defaults are decided);
  `codec::tests::a_value_an_encoding_can_t_write_gives_no_bytes`;
  `part::tests::each_setting_written_alone_has_a_range_its_encoding_can_write`,
  `layer::tests::each_setting_s_range_is_one_its_encoding_can_write`,
  `kit::tests::each_setting_s_range_is_one_its_encoding_can_write`; tests
  stop at a byte `go_keys::write` refuses.

### 32. What the editor shows is what the keyboard holds

Once nothing waits to be sent, every setting the Layers and Kit tabs show
is the value the keyboard's memory holds for it, and each is written
where Roland's MIDI Implementation puts it. Compare held is the one
exception: it plays the sound as made, the changes still shown.

- **Why:** a setting shown changed but never written, or written but not
  shown, plays wrong with no sign on screen; a test of one button checked
  a layer it never edited, and passed with Reset keys doing nothing
  (15 Dec 2026, D-60).
- **Enforced by:** the fake shell's `assert_shown_is_held`, after every
  step of every test (the random runs every 10th change and at the end),
  against the simulated keyboard (`sim.rs`), which takes in what the app
  sends and what the keyboard answers;
  `kit::tests::each_setting_is_written_where_roland_s_midi_implementation_names_it`,
  `layer::tests::each_setting_is_written_where_roland_s_midi_implementation_names_it`,
  against Roland's table (`shared/tests/fixtures/juno-ds-midi-implementation.txt`,
  made by `tools/roland-tables.py`, never edited); and through Roland's
  address map, every part, zone, effect and keyboard address the app
  writes (`go_keys::roland_addresses`).

## Settings and presets

### 6. Saved settings are never lost

Read leniently (a field missing, or a value of the wrong kind, takes its
default), never saved before they're read, never saved as nothing. Kept in
a format of their own (`shared/src/schema`), apart from the app's types and
recording its number, under `go-voices.settings`, which never changes, as
JSON text. Each launch that saves first keeps what it read, the last 3
(`go-voices.settings.backup.0` to `.2`), counting on from the newest
backup's launch. Settings this build can't read (a presets list that
isn't one included) are kept for good under a key of their own, and the
app starts from the newest backup it reads, written at once, or else
fresh, and says which (31 Dec 2026, "From a backup"). A format tag that isn't a number this build
knows is a newer build's. A later format's are opened without saving, and
the app says so. Nothing is converted (D-76, D-77). Older builds' own
copies, read by nothing, are forgotten at each launch: 1.2.0's
(`settings.json`) and the first build's (`settings`), at the user's word,
30 Dec 2026 ("Delete both"), knowing 1.2.0 then finds none. Text Size
and Theme are in them (format 4); what the Mac app kept itself before
(`textSize`, `look`) is carried over once, then forgotten (31 Dec 2026,
"carry them over"), and left while a newer build's settings are kept.

- **Why:** the settings hold the user's presets and edits; a launch must
  not wipe them, nor an older build opened after a newer one (D-54).
- **Enforced by:** `formats::the_settings_read_are_kept_as_they_were`,
  `each_launch_keeps_what_it_read_the_last_three_kept`,
  `settings_that_can_t_be_read_are_kept_and_the_app_says_so`,
  `unreadable_settings_start_from_the_newest_backup_that_reads`,
  `a_later_format_or_one_this_build_can_t_make_out_is_a_newer_build_s`,
  `a_newer_build_s_settings_are_never_saved_over_and_the_app_says_so`,
  `an_unreadable_file_is_kept_for_good_and_the_backups_go_on`,
  `older_builds_settings_are_forgotten_at_launch`,
  `text_size_and_theme_the_mac_app_kept_are_carried_over_once`,
  `the_mac_app_s_text_size_and_theme_stay_while_a_newer_build_s_settings_are_kept`;
  `just invariants`: no sound's address ever leaves the catalogue;
  `schema::tests::where_the_settings_are_kept_never_changes`;
  `settings::tests::a_field_or_setting_this_build_doesn_t_know_is_left_out`,
  `a_value_the_app_can_t_read_takes_its_default_and_keeps_the_rest`;
  `persistence::a_field_of_the_wrong_kind_doesn_t_lose_the_rest`,
  `nothing_is_saved_before_the_settings_have_loaded`,
  `settings_survive_a_relaunch`.

### 30. Saved settings never depend on an order the app chose

What a preset or the settings keep names things by what the keyboard or
music defines (Roland's numbers, parameter slots and byte values, patch
addresses, notes) or by a name of its own, never by a place in a list the
app ordered, nor by the app's own names for its types. Every value is
kept, defaults included. So reordering a menu, renaming a type in the
code or retuning a default changes no saved preset.

By design: the kept format (`schema/v2.rs`) is its own set of types, and
`schema/current.rs` maps the app's to it in matches without a catch-all,
so a setting added or renamed in the app stops the build there. **It is
only ever added to** (D-77): a field or case is never renamed, removed,
retyped or given another default or meaning, and each addition is a new
format number with its schema frozen beside the others
(`schema/frozen/format-N.json`, written once by `just freeze-schema`). A build reads
every format up to its own with the same types. The app's own presets
(`classics.json`) ship with the code and may change with it.

- **Why:** effect types were kept as their place in the app's list, held
  only by a comment: reordering it would have made every saved preset
  play another effect (11 Dec 2026, D-53, D-54).
- **Enforced by:** the build (`schema/current.rs`'s matches; what's kept
  comes from every setting, `Control::every`, never from the Edit panel's
  groups; no catch-all match where data is decided: clippy's
  `wildcard_enum_match_arm` denied in the modules that decide it, which
  `just invariants` checks);
  `schema::tests::the_format_is_its_number_s_frozen_schema` (any change
  to what's saved, by name), `every_earlier_format_is_still_read`,
  `the_check_refuses_a_rename_a_removal_a_retype_and_a_new_default`;
  `just invariants`: a frozen schema unchanged once on `main`;
  `formats::every_setting_is_kept_with_its_value_defaults_too`,
  `a_value_kept_wins_over_a_default_changed_since`,
  `the_format_on_disk_is_as_snapshotted` (insta); what the keyboard is
  sent for kept settings, at launch and each preset recalled:
  `sent::*_send_as_snapshotted` (insta);
  a commit changing the format, fixtures or either snapshot says
  why (`Saved-data:`, `Sounds-changed:`: the commit-msg hook and CI,
  `tools/checks/says-why.sh`);
  `just invariants`: a part setting's `Choices::Named`,
  whose values are places, only under a `Fixed by Roland` or `Fixed by
  music` comment); `part::tests::the_values_presets_keep_for_a_choice_never_change`;
  `mfx::tests::each_type_has_its_own_roland_number_which_settings_keep`;
  an effect's setting known by its parameter's number (`mfx::Slot`),
  never its place in the type's list, which the build holds to;
  `effects::the_settings_keep_an_effect_type_as_roland_s_number`;
  `effect_types::every_effect_type_as_snapshotted` (insta: each type as
  shown, sent and kept).

### 7. A setup has one form

No part's change equals that part's own default (an effect's settings
aside, kept as set). A part that moves or is copied keeps its
place-dependent settings (its effect, its reverb send) as changes.

- **Why:** two setups that play the same must compare equal (Undo, "edited"
  marks); and a part must not quietly change when it moves (reverb send 60
  on part 2 isn't part 1's 50).
- **Enforced by:** `consistency.rs` checks every saved setup's form after
  each run (`assert_one_form`), and compares undone and redone setups
  directly; `parts::a_part_that_moves_keeps_its_reverb_send`.

## Undo

### 8. What a preset keeps is undoable; nothing else is

Steps are recorded where the settings are kept, by outcome, so a new
feature is undoable without registering anything. Never undone: playing
live (launch, stop, arm, solo, compare), preferences, what's shown,
favourites, recents, and changes the keyboard's replies make.

- **Why:** complete by construction, without an undo routine per action to
  forget; nothing surprising undone.
- **Enforced by:** `undo::favourites_recents_and_solo_stay_as_they_are`,
  `nothing_to_undo_at_launch_and_the_first_change_can_be`,
  `the_app_s_presets_are_no_step_to_undo`,
  `a_change_the_keyboard_s_reply_makes_is_no_step`, and the consistency
  runs.

### 9. Undo sends the keyboard only what differs

Compared byte by byte and sent as whole messages; a part whose sound
changes is written whole; Looper clips put back slot by slot while the rest
play on.

- **Why:** a full rewrite per ⌘Z would flood Bluetooth (rule 2) and
  interrupt playing loops.
- **Enforced by:** `undo::a_knob_turned_is_one_step_and_undoing_it_sends_that_setting_alone`,
  `a_layer_change_undone_writes_its_bytes_back_without_reading_the_sound_again`,
  `kit::a_key_s_setting_undone_goes_back_without_reading_the_kit_again`,
  `loops::undo_puts_a_clip_back_as_it_plays_and_waits_while_one_records`,
  and the consistency runs for correctness.

## Code

### 10. Drum kit and layers stay separate in code

Their own view models, events and resets, even where one window shows
either.

- **Why:** the user's rule (6 Dec 2026); the two edit different memory and
  reset differently.
- **Enforced by:** review.

### 11. One home for each word and symbol

Core labels in `shared/src/words.rs`, app words in `Wording`, symbols in
`Symbol`, sizes in `GoKeysText`/`GoKeysIcon`. A change to one is swept
app-wide. (UI pieces: invariant 29.)

- **Why:** the user found the same word written ~60 times.
- **Enforced by:** review (grep the whole app for other copies before
  calling a change done).

### 12. The catalogue, the looper and the core build without `std`

- **Why:** they're meant to run on embedded targets too.
- **Enforced by:** `just check-nostd` (thumbv7em), run by CI.

## UI

### 13. Settings cards share one minimum height; cards side by side match

- **Why:** the user's most repeated correction.
- **Enforced by:** review: every settings card passes
  `minHeight: GoKeys.settingsHeight`; look at side-by-side cards in Effects
  and the Edit panel after any layout change.

### 14. Part and track numbers are always `[n]`

- **Why:** the user's rule (9 Dec 2026, "square brackets always").
- **Enforced by:** review: numbers go through `PartHeading`, never restyled.

## Security and trust boundaries

What comes from outside the app's control: MIDI from any device (the
GO:KEYS, the P-6, other gear), the saved settings file, and what the user
does. What the app could harm: the keyboard's stored memory, and the
Bluetooth link (invariant 2).

### 15. Nothing from outside crashes the core

No panic on any MIDI bytes, SysEx reply or settings file.

- **Why:** a crash loses the session and leaves notes hanging; a damaged
  settings file or a stray device must not stop the app.
- **Enforced by:** clippy forbids `unwrap`, `expect` and `panic!` outside
  tests in `shared`, `catalogue` and `looper` (`#![deny(…)]` in each
  `lib.rs`, tests allowed by `clippy.toml`); the few exemptions say why with
  `#[expect(…, reason = …)]` (built-in data checked by its tests; a
  programming mistake documented under Panics).
  `robustness::any_midi_from_a_keyboard_leaves_the_core_running` (6,000
  noisy and half-valid messages while a sound is read) and
  `any_settings_file_leaves_the_core_running` (200 damaged files).

### 16. The app never writes the keyboard's stored memory

Only the temporary performance (`10 …`), each part's temporary sound and
kit (`11 …`–`14 …`), the effect switches in Setup (`01 00 00 0A–0E`) and the
System settings it sets: the Keys settings and Patch Remain
(`02 00 00 00–07`, `02 00 40 02–03`); and under the panel's model ID
(`00 00 00 28`), only a press of a tempo button (`01 00 05 03`, `04`,
written 0; D-71). Never the user patches, kits or performances.

- **Why:** those hold the user's own work on the keyboard; the app has no
  way to back them up. Saving to them is parked until it has.
- **Enforced by:** the core: every message for the GO:KEYS leaves through
  `go_keys::outgoing` or `may_send`, which refuse a data set outside that
  list (`go_keys::WRITABLE`), so a mistake in a write's address sends
  nothing (D-55), and any Roland message to another device or model ID;
  `go_keys::tests::a_write_to_the_keyboard_s_stored_memory_is_never_sent`,
  `roland_messages_to_another_device_or_model_are_refused`.
  Second, the tests: the refusal stops a test where it happens, and the
  tests' shell checks every data set against its own copy of the list
  (`shell.rs`, `WRITABLE`), so all of the app tests hold it;
  `keyboard::a_write_to_the_keyboard_s_stored_memory_is_caught`. Under the
  panel's model ID, `go_keys::tests::under_the_panel_s_model_only_a_tempo_button_is_pressed`
  and the tests' shell's own check.

### 17. Only the GO:KEYS and the P-6 connect by themselves

Other MIDI gear connects only when the user picks it.

- **Why:** the app sends SysEx meant for a GO:KEYS; another device mustn't
  get it unasked.
- **Enforced by:** `keyboard::only_the_go_keys_and_a_p6_connect_by_themselves`,
  `loops::the_p6_connects_by_itself_and_gets_none_of_the_keyboards_bytes`.

### 18. Nothing leaves the Mac

No network access in the app; the only links open in the user's browser
(the docs, the repository).

- **Why:** nothing it does needs the network, and the user's settings stay
  theirs.
- **Enforced by:** `just invariants`: no network API in the Swift shell, no
  network crate in `Cargo.lock`.

### 19. No unsafe Rust

- **Enforced by:** the workspace lint `unsafe_code = "forbid"`.

## Code quality

### 20. Clean by the tools

Formatted, clippy clean at pedantic and nursery with warnings as errors,
doc links whole.

- **Enforced by:** `just check`, in CI on every push.

### 21. Idiomatic Rust

`?`, `if let`/`let … else`, iterator chains over hand loops, no needless
allocation or cloning, small functions named for what they do, doc comments
saying what and why.

- **Why:** the code is read by agents and the user more than it's written.
- **Enforced by:** clippy (invariant 20) catches much of it; review against
  the house style (the `rust-programming` skill) for the rest.

### 22. A change in behaviour comes with a test that fails without it

- **Why:** a test that passes on the old code proves nothing about the new.
- **Enforced by:** review: run the new test against the code without the
  change (`git stash` the source) and see it fail.

## Architecture

### 23. Dependencies point one way

`catalogue` and `looper` know nothing of the core or Crux; the core does no
I/O except through Crux effects (no files, network, threads or clocks of
its own).

- **Why:** the core runs the same under any shell (Mac, a future Android),
  in tests and on embedded targets (invariant 12).
- **Enforced by:** `just invariants` (no I/O in the core's sources; neither
  crate depends on the core), and `just check-nostd`.

### 24. The core works in values; the shell words them

- **Enforced by:** review.

### 25. crux-midi changes stay additive

- **Why:** other projects use it.
- **Enforced by:** review; semver on its tags.

### 33. The shell redraws only what changed

The core's view model is read from `ViewStore`, field by field, and only
by each scene's root and the menus, which pass values down; the app's own
body reads none of it (D-63). For now the main window's root reads it all
(`store.view`); giving its views only their pieces is a to-do in
`status.md`.

- **Why:** the core sends the whole model after every change. A view
  reading it from too high up redraws after every render; the menu bar,
  rebuilt so, jumped each time the Window menu opened.
- **Enforced by:** `just invariants`: `core.view` only in `ViewStore.swift`,
  the store only in the scene roots, the menus and the app file, and no
  read of it in the app's body; `ViewStoreTests` (a field changed leaves
  readers of the others alone).

## Design language

The rules in full are in `../design-system.md`, Rules.

### 26. Colours only from the theme's tokens

- **Enforced by:** `just invariants`: no colour literal in Swift outside
  `Theme.swift` and `Pads.swift`.

### 27. No system button styles, popovers or system steppers

Pads change things, quiet buttons get about; settings live in cards.

- **Enforced by:** `just invariants`. (`.buttonStyle(.plain)` is allowed: it
  strips the system look from a button the app draws itself.)

### 28. One lit thing

Only the selection is lit (orange); everything else that's on is silver.

- **Enforced by:** review.

### 29. Every UI element is a component with a clean API

Nothing is drawn inline twice: a piece of UI used in two places is one
component (`docs/notes/visual-review.md`, "The UI's shared pieces", lists
them), with parameters saying what varies and nothing else, so the same
element is never recreated.

- **Why:** the user's rule (10 Dec 2026): copies drift apart, and the app
  starts to look inconsistent.
- **Enforced by:** review: before adding UI, look for the component that
  does it; when a second copy would appear, make it a component.
