# Storage review, 30 Dec 2026

Two read-only reviews of how presets, settings, edits and the Looper's tracks are kept ("i want another review on how we store information"), their findings checked against the code. In good shape overall: one format (`schema/v2.rs`), converted in one place (`schema/current.rs`); everything by id or Roland's address, nothing matched by name; read leniently, a newer format opened without being saved over; the Looper's notes shared, not copied, across the session, presets and Undo.

## Done (`lighter-saves`, "1 and 2")

- **Saved once a run of changes stops**, 0.5 s after the last, not every 0.5 s while a knob turns (`app/keep.rs`, `Event::SaveDue`).
- **Older builds' copies deleted at launch** ("Delete both"): 1.2.0's (`settings.json`, 127 KB) and the first build's (`settings`), read by nothing; 1.2.0 opened after this starts empty. Invariant 6, D-76 and CHANGELOG say so (`ForgetSettings`, `schema::GONE`).
- **The presets written once per list** and reused while it's the same (`schema::save_reusing`): a save costs about the same with 9 presets as with 200. A debug check in every save, the random runs' included, compares it with writing them all again.

Measured on the user's Mac: 9 presets, about 23 KB each; 212 KB a save; the preferences about 980 KB (the settings, three backups of about 212 KB, and 1.2.0's copy under `settings.json`, 127 KB, plus `settings`, 414 bytes).

## Waiting for the user

1. **The Looper's song rides along while the Looper is off**: a preset recalled loads its song (`app/update.rs`, `replace`), and every preset saved after keeps it (`settings.rs`, `setup`). Load and keep songs only while it's on, or as now. Small.
2. **Settings that can't be read start empty** even when a backup reads (`app/update.rs`, around the backups). Start from the newest backup that reads, and say so: changes D-77's "starts fresh". Small.
3. **Text Size and Theme are kept by the shell** (`Design/Theme.swift`, `Appearance`), under their Swift cases' names, outside the core's settings and backups. Fixed saved names now (trivial), or into the core's settings (a saved-data change).
4. **A kept quantise the app doesn't offer keeps the last song's** (`app/loops.rs`, `set_song_settings`; `looper`, `set_quantum`): fall back to a bar. Tiny.
5. **Tidy:** `LayerEdit` and `KitEdit` the same struct twice (`settings.rs`); `part::Edit` derives Serialize, never used.
7. **Presets in a file of their own** (Application Support), out of the preferences: a spec first.
8. Parked by the user's stance on versions: an older build opened after a newer one drops a newer build's effect types or sounds from presets, and cuts a clip longer than it allows.
