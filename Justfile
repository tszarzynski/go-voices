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
check:
    cargo fmt -- --check
    @# The core writes every MIDI byte: the Swift shell builds no SysEx.
    @! grep -rnE --include='*.swift' '0x[Ff][07]([^0-9A-Fa-f]|$)' apple/GoVoices || (echo "SysEx bytes in the Swift shell: the core writes MIDI" && false)
    cargo clippy --workspace --all-targets --features shared_ffi/codegen -- -D warnings
    RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --quiet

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
