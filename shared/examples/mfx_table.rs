//! Prints the app's multi-effect table, one setting a line: type number,
//! parameter slot, label, default. `tools/probes/mfx.py summary --table`
//! reads it, to set the keyboard's own values beside the app's.
//!
//!     cargo run -q -p shared --example mfx_table > mfx-table.tsv

use shared::mfx;

fn main() {
    for kind in &mfx::TYPES {
        for param in kind.settings {
            println!(
                "{}\t{}\t{}\t{}\t{}",
                kind.number, kind.name, param.slot.0, param.label, param.default
            );
        }
    }
}
