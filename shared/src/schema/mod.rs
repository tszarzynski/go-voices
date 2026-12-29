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
                .map(current::classic_from_v2)
                .collect()
        })
        .unwrap_or_default()
}
