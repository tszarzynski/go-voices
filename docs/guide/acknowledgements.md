# Acknowledgements

- **[GO:Plus](https://github.com/waldt/goplus)** by waldt (Apache License 2.0), for the research into what the GO keyboards accept over MIDI, and for `GO-sounds.md`, the list of GO:KEYS sounds with their bank and program numbers. `tools/import-sounds` turns it into `catalogue/data/patches.tsv`; what was changed is listed in [`catalogue/data/NOTICE`](https://github.com/tszarzynski/go-voices/blob/main/catalogue/data/NOTICE).
- **[GO Tone Bridge](https://github.com/madbadware/go-tone-bridge)** by madbadware (MIT License), for the names of the waves the keyboard's sounds are built from (`catalogue/data/waves.tsv`, see its [`NOTICE`](https://github.com/tszarzynski/go-voices/blob/main/catalogue/data/NOTICE)), and for finding that the GO:KEYS takes the JUNO-DS's whole patch map, which the Layers Editor relies on.
- **[Space Grotesk](https://github.com/floriankarsten/space-grotesk)** (© 2020 The Space Grotesk Project Authors), **[JetBrains Mono](https://github.com/JetBrains/JetBrainsMono)** (© 2020 The JetBrains Mono Project Authors) and **[Quicksand](https://github.com/andrew-paglinawan/QuicksandFamily)** (© 2011 The Quicksand Project Authors), all under the SIL Open Font License 1.1. They're bundled with their licences in `apple/GoVoices/Resources/Fonts/`.
- **[Crux](https://github.com/redbadger/crux)** by Red Badger (Apache License 2.0) for the app's architecture, with [crux-midi](https://github.com/tszarzynski/crux-midi) for MIDI devices and connections, and crux_time for timers.
- **[BoltFFI](https://crates.io/crates/boltffi)** for the bridge between the core and Swift.
- **[Material for MkDocs](https://squidfunk.github.io/mkdocs-material/)** for these pages.

The app icon, the keyboard's round button with GO:V on it, is drawn by `apple/scripts/icon.swift`. Its first lines explain how to run it again.

Roland, GO:KEYS, GO:PIANO and JUNO-DS are trademarks of Roland Corporation. Go:Voices isn't affiliated with or endorsed by Roland.
