# Mutation testing

History: what `cargo mutants` found over the core, and what was done about
each run. Moved from `status.md` on 16 Dec 2026, all of it done. What's
still open is in `status.md`.

`just mutants` (Undo, its history, what's sent), last run 11 Dec 2026
for 1.2.0: 278 changes, 57 missed, all below (10 Dec: 63). Tests added for the Undo diff, a setting back to
From sound and the keyboard effect's channel. Known not to change
behaviour: `addresses`' `|`/`^` and the first byte's shift, and
`effect_channel`'s `Unit::Keyboard` arm. The settings' format and
loading (`schema/`, `settings.rs`), first run 11 Dec 2026: 196 changes,
29 missed, all now caught by tests or gone as unused code. Undo's step
names and `History::settle` (14 Dec 2026): every event is named in full,
no catch-all, so a name dropped doesn't build; the guarded names, a
settle and restore's preset loaded each have a test, or the code went.
Run again over `undo.rs` and `history.rs`: 138 changes, only the four
known in `addresses` missed. The effect types' rewrite and the nine
added (D-59), over the lines they changed (`--in-diff` 5e6b986..main,
14 Dec 2026): 85 changes, 65 caught, 20 that don't build, none missed.
The rest of the core that writes the sound (15 Dec 2026, branch
`mutation-gaps`): 2,552 changes, 347 missed. Group 1, where bytes go
(about 70): done. Each kit, layer, part, effect and keyboard setting,
and the wave's bytes, are checked against Roland's own MIDI Implementation table
(`tools/roland-tables.py`, its fixture), through the tooltips' Roland
names; every sound and kit byte found where it's written; route numbers
past the last refused; Reset keys and "follows" set by value written.
The random runs take the Layers tab's own events too. Known not to
change behaviour: `|`/`^` where bits don't overlap (`decode`, `linear`,
`wave`, `stop_all`). The fake shell now checks, after every step of
every test once nothing waits to be sent, that each Layers and Kit tab
setting shown is what the simulated keyboard holds (its answers taken
as the sound's own, the app's writes kept); the random runs every 10th
change. Group 2, the words shown: one snapshot of every setting's name,
tooltip, choices and value text (`words_shown.rs`), each range sampled
where its words change: 216 word changes, all caught but four that can't
change a word (`pan`'s and `pan_offset`'s `<`, the centre matched first;
a layer rate's `v > 127`, which falls back to the number either way).
Group 3, the logic (branch `mutation-logic`): 134 of 804 missed, then
tests for dimming, Compare, parts, layers, keys, presets, more like this,
the kit's reads, older saved settings and the red pad; a key pasted outside
the kit refused; only the user ends a Compare (D-62). The 38 left can't
change anything (bits apart, `editing()`'s clamp, the Undo guard, reads).


The changes since 1.2.0 (`--in-diff` v1.2.0..main, 19 Dec 2026, branch
`mutation-misses`): the core, 919 changes, 42 missed and 3 timed out,
run on `main` before review-fixes; the looper, run on review-fixes, 10
missed. Of the core's 45, 18 now have a test (a key pasted only once it's
back, the velocity curves drawn, the Mix and Modulation resetting the
whole sound, a part's effect named by the chain, the keyboard sheet's
icons, a part and a send shown selected and on, only a switch a toggle,
an effect at 1300 ms left alone by a new tempo, a rate's note switch
written off, the tempo read again when one of two links drops, and its
answer waited for as long as the presses take); 6 were already caught
by tests review-fixes added (preset ids, a lost read, the browser's
words); 11 went with review-fixes' rewrites (`span`, now the `span!`
macro; `ask`'s count of presses; `edit_part`'s clamp, now
`Model::part_index`); one arm went as unused (an effect setting's two
choices, which the general rule already shows as a menu); the two in
`effects_follow` time out, so are caught. Known not to change behaviour:
the Undo guard, `panel_tempo`'s `|`/`^` (bits apart), a layer rate's
`v > 127` (twice), the looper's `may_send` guard (it sends only notes
and controllers), `ask`'s `presses > 0` (no presses, none of either
way) and `nothing`'s `vec![]`. The looper's 10 each have a test in the
looper (a clip kept the same, `set_playback` and `set_stops` saying
whether they changed, the granular level kept through a load). Run again
over what was answered (42 changes, the looper 44): only the 7 known
above missed, the two in `effects_follow` timed out, the rest caught.
