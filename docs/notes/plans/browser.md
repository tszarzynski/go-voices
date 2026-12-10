# Browser: indexing and tags

> **History.** Done and released (1.0, 6 Dec 2026). The idea noted for later is in [status.md](../status.md).

The person, 6 Dec 2026: "i like the idea of indexing and tagging to help organise".

## Steps
- [x] Probe: every sound's playing layers and waves (`tools/probes/sounds.py index`, 1,381 sounds in 13 min on part 8, `tools/probes/sound-index.json`; GM2's two kits have no layers). Six sounds play only waves the GO:KEYS lacks (87/72 59–64) {#index}
- [x] 1: the waves each sound plays shipped (`catalogue/data/sound-waves.tsv`, `tools/catalogue/sound_waves.py`); tags told from them (`Tag`: machines TB-303, Juno, Jupiter-8, SH, Moog, Oberheim, Prophet-5, D-50, JD-800, TR; kinds super saw, saw, square, sine, triangle, noise, pad, vocal; Pad and Vocal also by category, "add vocal and pad tags too"); search matches waves and tags after names; the silent six marked {#search}
- [x] 2: a Tags section in the tree (machines, then kinds, with counts), each sound's first three tags in the list, giving way to its name ("useful but when editing is open the names are truncated"; "works", 6 Dec 2026) {#tags}
- [x] 3: More Like This (a sound's menu): the sounds sharing its waves, by those both play over those either does, it first {#like}

Noted for later (6 Dec 2026):
- A preset playing a drum kit marked in its map of parts (its lane icon).
