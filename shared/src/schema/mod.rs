#![deny(clippy::wildcard_enum_match_arm)]
//! The settings as they're kept: a format of their own, apart from the
//! app's types, so the app can change without changing what's kept
//! (D-54, invariant 30).
//!
//! - [`v1`]: what 1.2.0 and earlier kept, under [`LEGACY_KEY`]. Frozen.
//! - [`v2`]: what this build keeps, under [`KEY`], with `"format": "2"`.
//! - [`current`]: the app's types to and from the newest format: the one
//!   place the app's types meet the file.
//!
//! **Each conversion runs once.** Settings in an older format are
//! converted as they're read and saved in the newest, which records its
//! format; read again, there's nothing left to convert. The older copy is
//! kept: format 1 stays under [`LEGACY_KEY`], which nothing writes any
//! more, and settings converted from a later format are first copied to
//! [`backup_key`].
//!
//! **A newer build's settings are never saved over:** a format this build
//! doesn't know is read as [`Read::Newer`], and the app keeps nothing
//! while it runs (invariant 6).
//!
//! A new format: freeze the newest (`v2.rs` stays as it is), add `v3.rs`,
//! a conversion `v2::Settings` → `v3::Settings`, a branch in [`read`], and
//! point [`current`] at it.

pub mod current;
pub mod v1;
pub mod v2;

use alloc::{boxed::Box, format, string::String};

use serde::Serialize;
use serde_json::Value;

use crate::settings::Settings;

/// Where the settings are kept since format 2. Older builds don't read it.
pub const KEY: &str = "go-voices.settings";

/// Where 1.2.0 and earlier kept them (format 1). Read once, never written
/// again: those builds keep reading their own copy, and it stays as a
/// backup.
pub const LEGACY_KEY: &str = "settings.json";

/// The newest format, the one this build saves.
pub const FORMAT: &str = "2";

/// Where settings of format `format` are copied before they're converted.
#[must_use]
pub fn backup_key(format: &str) -> String {
    format!("go-voices.settings.format-{format}")
}

/// The ids format 2 gives the app's own presets, by the name format 1
/// recorded them added by. Frozen with format 1.
pub const CLASSIC_IDS: [(&str, &str); 48] = [
    ("Gypsy House Organ", "gypsy-house-organ"),
    ("Hide Lead", "hide-lead"),
    ("Rip Groove Bass", "rip-groove-bass"),
    ("Rip Groove A", "rip-groove-a"),
    ("Rip Groove B", "rip-groove-b"),
    ("Rip Groove C", "rip-groove-c"),
    ("Femme Rhodes", "femme-rhodes"),
    ("Femme Bass", "femme-bass"),
    ("Femme Strings", "femme-strings"),
    ("Femme Organ", "femme-organ"),
    ("Femme MS-20 Lead", "femme-ms-20-lead"),
    ("Femme Split", "femme-split"),
    ("All I Need Wurly", "all-i-need-wurly"),
    ("All I Need Strings", "all-i-need-strings"),
    ("All I Need Moog", "all-i-need-moog"),
    ("All I Need Guitar", "all-i-need-guitar"),
    ("All I Need Layer", "all-i-need-layer"),
    ("House Organ Bass", "house-organ-bass"),
    ("House Piano", "house-piano"),
    ("FM Deep Bass", "fm-deep-bass"),
    ("Deep House Chord", "deep-house-chord"),
    ("Acid Line", "acid-line"),
    ("Reese Bass", "reese-bass"),
    ("Detroit Strings", "detroit-strings"),
    ("Hoover", "hoover"),
    ("Rave Stab", "rave-stab"),
    ("Supersaw Lead", "supersaw-lead"),
    ("Gated Trance Pad", "gated-trance-pad"),
    ("Filter House Chords", "filter-house-chords"),
    ("Funk Acid Lead", "funk-acid-lead"),
    ("Flanged MS Lead", "flanged-ms-lead"),
    ("Solina Strings", "solina-strings"),
    ("Dreamy Rhodes", "dreamy-rhodes"),
    ("Moog Bass", "moog-bass"),
    ("Robot Voice", "robot-voice"),
    ("Growl Lead", "growl-lead"),
    ("Wobbly Keys", "wobbly-keys"),
    ("CS-80 Brass", "cs-80-brass"),
    ("Model Lead", "model-lead"),
    ("Warbly Tape Pad", "warbly-tape-pad"),
    ("Wobble Bass", "wobble-bass"),
    ("Garage Organ Bass", "garage-organ-bass"),
    ("808 Kit Whole", "808-kit-whole"),
    ("909 Kit Rebuilt", "909-kit-rebuilt"),
    ("808 Kit Long", "808-kit-long"),
    ("Lo-fi Kit", "lo-fi-kit"),
    ("EDM Kit 1 Whole", "edm-kit-1-whole"),
    ("Drum&Bs Kit Whole", "drum-and-bs-kit-whole"),
];

/// Settings as read.
#[derive(Debug)]
pub enum Read {
    /// Read; `from` names the format they were converted from, if older.
    Settings {
        settings: Box<Settings>,
        from: Option<String>,
    },
    /// Of a format this build doesn't know: a newer build's.
    Newer,
    /// Not settings at all.
    Unreadable,
}

/// Reads settings of any format this build knows: one without a format is
/// format 1.
#[must_use]
pub fn read(json: &str) -> Read {
    let Ok(Value::Object(mut fields)) = serde_json::from_str::<Value>(json) else {
        return Read::Unreadable;
    };
    match fields.remove("format") {
        None => v1::read(json).map_or(Read::Unreadable, |old| Read::Settings {
            settings: Box::new(current::from_v2(v1::into_v2(old))),
            from: Some("1".into()),
        }),
        Some(Value::String(format)) if format == FORMAT => serde_json::from_value::<v2::Settings>(
            Value::Object(fields),
        )
        .map_or(Read::Unreadable, |kept| Read::Settings {
            settings: Box::new(current::from_v2(kept)),
            from: None,
        }),
        Some(_) => Read::Newer,
    }
}

/// The settings as kept, in the newest format.
#[must_use]
pub fn save(settings: &Settings) -> String {
    tagged(&current::to_v2(settings))
}

/// `kept` with its format recorded.
fn tagged<T: Serialize>(kept: &T) -> String {
    #[derive(Serialize)]
    struct Tagged<'a, T> {
        format: &'static str,
        #[serde(flatten)]
        kept: &'a T,
    }
    serde_json::to_string(&Tagged {
        format: FORMAT,
        kept,
    })
    .unwrap_or_default()
}

/// The names the app's own presets went by before, from
/// `data/classics.json`: each one's id and its earlier names.
#[must_use]
pub fn earlier_names(json: &str) -> alloc::vec::Vec<(String, alloc::vec::Vec<String>)> {
    let Ok(Value::Object(mut fields)) = serde_json::from_str::<Value>(json) else {
        return alloc::vec::Vec::new();
    };
    if fields.remove("format") != Some(Value::String(FORMAT.into())) {
        return alloc::vec::Vec::new();
    }
    serde_json::from_value::<v2::Classics>(Value::Object(fields))
        .map(|classics| {
            classics
                .presets
                .into_iter()
                .filter(|classic| !classic.was.is_empty())
                .map(|classic| (classic.id, classic.was))
                .collect()
        })
        .unwrap_or_default()
}

/// The app's own presets, from `data/classics.json` (format 2): each one's
/// id and preset; drafts (none published) only with `drafts`.
#[must_use]
pub fn classics(json: &str, drafts: bool) -> alloc::vec::Vec<(String, crate::settings::Preset)> {
    let Ok(Value::Object(mut fields)) = serde_json::from_str::<Value>(json) else {
        return alloc::vec::Vec::new();
    };
    if fields.remove("format") != Some(Value::String(FORMAT.into())) {
        return alloc::vec::Vec::new();
    }
    serde_json::from_value::<v2::Classics>(Value::Object(fields))
        .map(|classics| {
            classics
                .presets
                .into_iter()
                .filter(|classic| drafts || !classic.published.is_empty())
                .map(|classic| {
                    (
                        classic.id.clone(),
                        crate::settings::Preset {
                            id: 0,
                            name: classic.name,
                            factory: current::factory_from_v2(v2::Factory {
                                kind: classic.kind,
                                id: classic.id.clone(),
                                draft: classic.published.is_empty(),
                            }),
                            setup: current::setup_from_v2(classic.setup),
                        },
                    )
                })
                .collect()
        })
        .unwrap_or_default()
}
