# Storage review, 30 Dec 2026

Two read-only reviews of how presets, settings, edits and the Looper's tracks are kept ("i want another review on how we store information"), their findings checked against the code. In good shape overall: one format (`schema/v2.rs`), converted in one place (`schema/current.rs`); everything by id or Roland's address, nothing matched by name; read leniently, a newer format opened without being saved over; the Looper's notes shared, not copied, across the session, presets and Undo.

## Done (`lighter-saves`, "1 and 2")

- **Saved once a run of changes stops**, 0.5 s after the last, not every 0.5 s while a knob turns (`app/keep.rs`, `Event::SaveDue`); at the latest 2 s after its first, so the Looper recording or a long sweep can't put it off (`Event::SaveLatest`, from the review). Each change clears the last one's wait.
- **Older builds' copies deleted at launch** ("Delete both"): 1.2.0's (`settings.json`, 127 KB) and the first build's (`settings`), read by nothing; 1.2.0 opened after this starts empty. Invariant 6, D-76 and CHANGELOG say so (`ForgetSettings`, `schema::GONE`).
- **The presets written once per list** and reused while it's the same (`schema::save_reusing`), put back at the settings' own `presets` key, found by depth (never one inside the setup; else all written again, in a release build too): a save costs about the same with 9 presets as with 200. A debug check in every save, the random runs' included, compares it with writing them all again.

Measured on the user's Mac: 9 presets, about 23 KB each; 212 KB a save; the preferences about 980 KB (the settings, three backups of about 212 KB, and 1.2.0's copy under `settings.json`, 127 KB, plus `settings`, 414 bytes).

## The strategy (D-82, 31 Dec, "Adopt it, phase 1 next")

1. **The core owns storage; each platform's shell only reads and writes.** Four operations on names the core gives, relative to the app's data folder (Application Support, AppData, the iOS container): read, write (a temporary file swapped in, never half-written), delete, list. About 30 lines a platform; in the tests an in-memory folder, so the random runs cover storage.
2. **Kept by how often it changes and how big it grows:** `session.json` (what's playing, the channel, the Looper's settings, Text Size and Theme moved into the core; constantly; about 15 KB); `library.json` (starred, recents, the presets' order, ids and names; sometimes; about 100 bytes a preset); `presets/<id>.json` (one preset, its name, what it plays, its song; when saved; about 23 KB).
3. **Only what changed is written:** a knob turn writes the session; a preset saved, its file (and the library if its name or place changed). A save costs the same with 10 presets or 10,000.
4. **Each file its own format number,** on today's rules: read leniently, only ever added to, a newer one opened without saving over it.
5. **Pointing by id, one way:** the session and the library point to presets; presets point at nothing. A preset's file is written before the library; an id with no file is skipped.
6. **Backups by kind:** the session and the library the last 3 launches', as now; a preset keeps its previous version when overwritten; a deleted one goes to `trash/` for 30 days (the user's to decide).
7. **Held by checks:** a test of the bytes a knob turn writes (one file, under about 50 KB) and the files a preset save writes (one or two); each file's format frozen, as format 2 is.

What it gives: Windows or iOS get the same files and format, only the four operations written again; a preset file is the export format, so sharing is copying it; the library holds every name, so at thousands of presets the list can show before the presets are read; a folder of small files suits sync.

| Phase | What | When |
|---|---|---|
| 0, done | saved once a run stops, presets reused as written, older builds' keys deleted | `lighter-saves` |
| 1, done | Text Size and Theme into the core (format 3), the Mac app's carried over once ("carry them over"); the test of what a knob turn writes. The four operations moved to phase 2, built with the files that use them | `core-looks` |
| 2 | session, library and a file per preset, trash and backups; presets moved out of the preferences once | before Windows, before sharing, or past about 50 presets |
| 3 | a preset read only when recalled | only if the list gets slow |

Known, from the review: while a newer build's settings are kept (opened without saving), Text Size and Theme chosen aren't kept either, as every other change; before, the Mac app kept them itself. Left so, by the user's stance on versions.

Needs the user: the one move out of the preferences in phase 2 (D-76 says no migration code: the old copy kept a release as a fallback, then deleted); Text Size and Theme into the core (saved data); a deleted preset to the trash.

## Waiting for the user

1. **The Looper's song rides along while the Looper is off**: a preset recalled loads its song (`app/update.rs`, `replace`), and every preset saved after keeps it (`settings.rs`, `setup`). Load and keep songs only while it's on, or as now. Small.
2. **Settings that can't be read start empty** even when a backup reads (`app/update.rs`, around the backups). Start from the newest backup that reads, and say so: changes D-77's "starts fresh". Small.
3. **A kept quantise the app doesn't offer keeps the last song's** (`app/loops.rs`, `set_song_settings`; `looper`, `set_quantum`): fall back to a bar. Tiny.
4. **Tidy:** `LayerEdit` and `KitEdit` the same struct twice (`settings.rs`); `part::Edit` derives Serialize, never used.
5. Parked by the user's stance on versions: an older build opened after a newer one drops a newer build's effect types or sounds from presets, and cuts a clip longer than it allows.
