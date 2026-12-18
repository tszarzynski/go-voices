//! Converts GO:Plus's `GO-sounds.md` (a Markdown table: patch, category,
//! MSB, LSB, PC) into `catalogue/data/patches.tsv`.
//!
//! `import-sounds <GO-sounds.md> <patches.tsv>`
//!
//! Rows that aren't a patch the keyboard has are left out and listed on
//! stderr, so they never reach the app. Known mistakes in the table are
//! corrected ([`CORRECTIONS`]).

use std::{env, fmt::Write, fs};

use anyhow::{Context, Result, bail};
use catalogue::Patch;

fn main() -> Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    let [source, target] = args.as_slice() else {
        bail!("usage: import-sounds <GO-sounds.md> <patches.tsv>");
    };
    let markdown = fs::read_to_string(source).with_context(|| format!("reading {source}"))?;
    let (patches, skipped) = convert(&markdown);
    for (line, row, error) in &skipped {
        eprintln!("{source}:{line}: skipped ({error}): {row}");
    }
    check(&patches)?;
    fs::write(target, tsv(&patches)).with_context(|| format!("writing {target}"))?;
    eprintln!(
        "{} patches written to {target}, {} rows skipped",
        patches.len(),
        skipped.len()
    );
    Ok(())
}

/// Rows whose program is wrong in `GO-sounds.md`: the row (name, MSB, LSB
/// and the wrong program) and the right program. In GM2, Clavi Bass and
/// Hammer are variations of Synth Bass 1 (program 39); the table gives 40,
/// which is Attack Pulse's address for Clavi Bass and no sound for Hammer.
/// The row's name is the only thing that tells it from Attack Pulse's,
/// which has the same address in the table: [`check`] makes sure each
/// correction is made once and no two sounds share an address, the id the
/// app knows a sound by.
const CORRECTIONS: [(&str, u8, u8, u8, u8); 2] =
    [("Clavi Bass", 121, 3, 40, 39), ("Hammer", 121, 4, 40, 39)];

/// `patch`, with its program corrected if it's a known mistake.
fn corrected(mut patch: Patch) -> Patch {
    if let Some(&(.., right)) = CORRECTIONS.iter().find(|&&(name, msb, lsb, pc, _)| {
        patch.name == name && (patch.msb, patch.lsb, patch.pc) == (msb, lsb, pc)
    }) {
        patch.pc = right;
    }
    patch
}

/// Fails unless each correction was made exactly once and every sound has
/// an address of its own: a table that spells a corrected row differently
/// would otherwise leave two sounds on one address.
fn check(patches: &[Patch]) -> Result<()> {
    for (name, msb, lsb, _, right) in CORRECTIONS {
        let made = patches
            .iter()
            .filter(|p| p.name == name && (p.msb, p.lsb, p.pc) == (msb, lsb, right))
            .count();
        if made != 1 {
            bail!("the correction of {name} was made {made} times, not once");
        }
    }
    let mut addresses: Vec<(u8, u8, u8)> = patches.iter().map(|p| (p.msb, p.lsb, p.pc)).collect();
    addresses.sort_unstable();
    if let Some(pair) = addresses.windows(2).find(|pair| pair[0] == pair[1]) {
        bail!(
            "two sounds at MSB {} LSB {} PC {}",
            pair[0].0,
            pair[0].1,
            pair[0].2
        );
    }
    Ok(())
}

/// The table's patches, and the rows that aren't one (line number, the row
/// and why).
fn convert(markdown: &str) -> (Vec<Patch>, Vec<(usize, &str, String)>) {
    let mut patches = Vec::new();
    let mut skipped = Vec::new();
    for (i, row) in table_rows(markdown) {
        let line = row
            .trim()
            .trim_matches('|')
            .split('|')
            .map(str::trim)
            .collect::<Vec<_>>()
            .join("\t");
        match line.parse::<Patch>() {
            Ok(patch) => patches.push(corrected(patch)),
            Err(e) => skipped.push((i + 1, row.trim(), e.to_string())),
        }
    }
    (patches, skipped)
}

/// The table's body rows, with their line indices: rows after the header
/// and its `|---|` separator.
fn table_rows(markdown: &str) -> impl Iterator<Item = (usize, &str)> {
    markdown
        .lines()
        .enumerate()
        .filter(|(_, line)| line.trim_start().starts_with('|'))
        .skip(2)
}

fn tsv(patches: &[Patch]) -> String {
    patches.iter().fold(String::new(), |mut out, p| {
        let _ = writeln!(
            out,
            "{}\t{}\t{}\t{}\t{}",
            p.name,
            p.category.code(),
            p.msb,
            p.lsb,
            p.pc
        );
        out
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const TABLE: &str = "\
| Patch | Category | MSB | LSB | PC |
|---|---|---|---|---|
|\t88StageGrand\t|\tPNO\t|\t087\t|\t064\t|\t001\t|
|\tGO Grand\t|\tPNO\t|\t0\t|\t68\t|\t1\t|
";

    #[test]
    fn converts_rows_and_reports_the_bad_ones() {
        let (patches, skipped) = convert(TABLE);
        assert_eq!(tsv(&patches), "88StageGrand\tPNO\t87\t64\t1\n");
        assert_eq!(skipped.len(), 1);
        assert_eq!(skipped[0].0, 4);
        assert_eq!(skipped[0].2, "no bank with MSB 0");
    }

    #[test]
    fn corrects_known_mistakes() {
        let (patches, _) = convert(
            "| Patch | Category | MSB | LSB | PC |\n|---|---|---|---|---|\n| Clavi Bass | SBS | 121 | 3 | 40 |\n",
        );
        assert_eq!(tsv(&patches), "Clavi Bass\tSBS\t121\t3\t39\n");
    }

    const HEAD: &str = "| Patch | Category | MSB | LSB | PC |\n|---|---|---|---|---|\n";

    #[test]
    fn a_correction_not_made_or_two_sounds_on_one_address_fail() {
        let both = "| Clavi Bass | SBS | 121 | 3 | 40 |\n| Hammer | SBS | 121 | 4 | 40 |\n";
        let (patches, _) = convert(&format!("{HEAD}{both}"));
        assert!(check(&patches).is_ok());
        // Spelled otherwise: not corrected, on Attack Pulse's address.
        let (patches, _) = convert(&format!(
            "{HEAD}| Clavi Bs | SBS | 121 | 3 | 40 |\n| Attack Pulse | SBS | 121 | 3 | 40 |\n| Hammer | SBS | 121 | 4 | 40 |\n"
        ));
        assert!(check(&patches).is_err());
        let (patches, _) = convert(&format!(
            "{HEAD}{both}| Clavi Bass | SBS | 121 | 3 | 39 |\n"
        ));
        assert!(check(&patches).is_err(), "two at one address");
    }
}
