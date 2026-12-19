# GO Voices. `just --list --list-submodules` shows every recipe.
#
#   just               check + test + check-nostd, as CI (run before committing)
#   just apple build   the Mac app (apple/Justfile; iPhone and iPad are parked)
#   just apple test    the shell's own tests, on the Mac

mod apple

default: check test check-nostd

# format Rust code
fix:
    cargo fmt

# formatting, lints (pedantic/nursery clippy) and doc links; warnings are errors
check: invariants numbers
    cargo fmt -- --check
    cargo clippy --workspace --all-targets --features shared_ffi/codegen -- -D warnings
    RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --quiet

# the invariants a source check can hold (docs/notes/invariants.md)
invariants:
    @# 5: the core writes every MIDI byte, the Swift shell builds no SysEx
    @! grep -rnE --include='*.swift' '0x[Ff][07]([^0-9A-Fa-f]|$)' apple/GoVoices || (echo "invariant 5: SysEx bytes in the Swift shell" && false)
    @# 18: nothing leaves the Mac: no network code in the shell or the core
    @! grep -rnE --include='*.swift' 'URLSession|URLRequest|NWConnection|import Network' apple/GoVoices || (echo "invariant 18: network code in the shell" && false)
    @! grep -nE '^name = "(reqwest|hyper|ureq|surf|isahc|tokio|async-std)"' Cargo.lock || (echo "invariant 18: a network crate in Cargo.lock" && false)
    @# 23: the core does no I/O but through Crux effects; catalogue and looper know nothing of it
    @! grep -rnE --include='*.rs' 'std::(fs|net|thread|process)|SystemTime|Instant::now' shared/src catalogue/src looper/src || (echo "invariant 23: I/O in the core" && false)
    @! grep -nE '^(shared|crux_core|crux_midi|crux_time)' catalogue/Cargo.toml looper/Cargo.toml || (echo "invariant 23: catalogue or looper depends on the core" && false)
    @# 26: colours only from the theme's tokens
    @! grep -rnE --include='*.swift' 'Color\((red|white|hue)|Color\.(red|blue|green|orange|gray|black|white|yellow|purple|pink)\b' apple/GoVoices --exclude=Theme.swift --exclude=Pads.swift || (echo "invariant 26: a colour outside the theme's tokens" && false)
    @# 30: a saved part setting's choices are their place only where Roland or music fixes the order (said on the line before)
    @! awk '/Choices::Named/ && prev !~ /Fixed by (Roland|music)/ {print FILENAME ":" FNR ": " $0; bad=1} {prev=$0} END {exit !bad}' shared/src/part.rs || (echo "invariant 30: a saved choice kept as its place in the app's own list" && false)
    @# 33: the shell redraws only what changed: `core.view` read by the store alone; the store by the scene roots and the menus alone; the app's body reads none of it
    @! grep -rnE --include='*.swift' 'core\.view([^A-Za-z]|$)' apple/GoVoices --exclude=ViewStore.swift || (echo "invariant 33: core.view read outside ViewStore.swift" && false)
    @! grep -rlE --include='*.swift' 'ViewStore|store: store' apple/GoVoices | grep -vE '/(ViewStore|SceneRoots|UndoMenu|GoVoicesApp)\.swift$' || (echo "invariant 33: the store reached outside the scene roots and the menus" && false)
    @! grep -nE 'store\.[a-z]' apple/GoVoices/GoVoicesApp.swift | grep -v 'store\.send(' || (echo "invariant 33: the app's body reads the store" && false)
    @# 33: every field the store keeps is written in `take` (the build catches one missing from `init` or `view`; one missing here would silently go stale)
    @missing=$(for f in $(sed -nE 's/^ *private\(set\) var ([A-Za-z]+):.*/\1/p' apple/GoVoices/ViewStore.swift); do awk '/func take\(/,/^    }$/' apple/GoVoices/ViewStore.swift | grep -qE "[{ ]$f = " || echo $f; done); test -z "$missing" || (echo "invariant 33: ViewStore.take doesn't write: $missing" && false)
    @# 30: a snapshot not yet accepted (insta's .snap.new) is never committed
    @test -z "$(git ls-files '*.snap.new')" || (echo "invariant 30: snapshots not accepted are tracked:" && git ls-files '*.snap.new' && false)
    @# 6, 30: only the format's own code reads or writes the settings' JSON (the app's types know nothing of it)
    @test -z "$(grep -rl 'serde_json' shared/src | grep -v '^shared/src/schema/')" || (echo "invariants 6, 30: serde_json outside shared/src/schema:" && grep -rl 'serde_json' shared/src | grep -v '^shared/src/schema/' && false)
    @# 30, 31: no catch-all match on an enum where what's saved, written or sent is decided (clippy then refuses one)
    @missing=$(for f in shared/src/app.rs shared/src/app/update.rs shared/src/schema/mod.rs shared/src/go_keys.rs shared/src/codec.rs shared/src/app/outgoing.rs shared/src/part.rs shared/src/mfx.rs shared/src/layer.rs shared/src/kit.rs; do head -1 $f | grep -q '^#!\[deny(clippy::wildcard_enum_match_arm)\]' || echo $f; done); test -z "$missing" || (echo "invariants 30, 31: these must deny clippy::wildcard_enum_match_arm on their first line: $missing" && false)
    @# 30: kept data is frozen: the fixtures and format 1's tables never change once on main (add a new one)
    @base=$(git merge-base main HEAD 2>/dev/null || git merge-base origin/main HEAD) || (echo "invariant 30: no main to compare the frozen data with" && false) && test -z "$(git diff --name-only --diff-filter=MDR "$base" -- shared/tests/fixtures shared/src/schema/v1_tables.json)" || (echo "invariant 30: frozen settings data changed (add a new fixture or format instead):" && git diff --name-only --diff-filter=MDR main -- shared/tests/fixtures shared/src/schema/v1_tables.json && false)
    @# 30: each release from format 2 on leaves a file it wrote as a fixture, which every later build must read
    @since=$(git log --diff-filter=A --format=%H -- shared/tests/app/snapshots/app__formats__the_newest_format_on_disk_is_as_snapshotted.snap | tail -1); missing=$(for t in $(git tag -l 'v*' --contains "$since"); do ls shared/tests/fixtures/*-from-${t#v}*.json >/dev/null 2>&1 || echo $t; done); test -z "$missing" || (echo "invariant 30: no file kept from release $missing as a fixture (shared/tests/fixtures/settings-format-N-from-X.Y.Z.json, /release step 4)" && false)
    @# 34: drafts stay out of a release, which is built without debug assertions: none turned on for it, and the release workflow builds optimised
    @! grep -rn 'debug-assertions *= *true' Cargo.toml */Cargo.toml || (echo "invariant 34: debug assertions on in a profile, so a release would add draft presets" && false)
    @grep -q 'boltffi pack apple --release' .github/workflows/mac-app.yml || (echo "invariant 34: the release workflow no longer builds the core optimised, so drafts would ship" && false)
    @# 27: no system button styles, popovers or system steppers
    @! grep -rnE --include='*.swift' '\.buttonStyle\(\.(bordered|borderedProminent|borderless|link)\)|\.popover\(|[^a-zA-Z]Stepper\(' apple/GoVoices || (echo "invariant 27: a system control in the shell" && false)

# a branch's decision and invariant numbers mean what they mean on main (two branches at once can take the same ones)
numbers:
    @tools/checks/numbers.sh

# mutation testing of Undo, its history, what's sent and the settings' format (cargo install cargo-mutants): ~40 min; every miss caught or explained before a release
mutants:
    cargo mutants -p shared -f shared/src/app/undo.rs -f shared/src/history.rs -f shared/src/app/outgoing.rs -f 'shared/src/schema/*.rs' -f shared/src/settings.rs --test-tool nextest -j 4 --output target/mutants

# use the repo's git hooks (.githooks): the quick checks before every commit
hooks:
    git config core.hooksPath .githooks

# the helpers that drive the Mac app (tools/ui/README.md), into target/ui-tools
ui-tools:
    mkdir -p target/ui-tools
    for t in ax click drag scroll type wins; do swiftc -O tools/ui/$t.swift -o target/ui-tools/$t; done

# Rust unit and Crux app tests
test:
    cargo nextest run --workspace

# the core builds without std
check-nostd:
    cargo build -p catalogue -p looper -p shared --no-default-features --features crux_core/critical-section --target thumbv7em-none-eabihf

# rebuild the catalogue from GO:Plus's list of sounds
import-sounds source="../goplus/GO-sounds.md":
    cargo run -p import-sounds -- {{ source }} catalogue/data/patches.tsv

# serve the documentation pages locally (MkDocs Material, through uv)
docs:
    uvx --with mkdocs-material==9.8.2 mkdocs serve
