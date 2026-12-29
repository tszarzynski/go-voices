#![deny(clippy::wildcard_enum_match_arm)]
//! The settings as they're kept: a format of their own, apart from the
//! app's types, so the app can change without changing what's kept
//! (D-54, invariant 30).
//!
//! - [`v2`]: what this build keeps, under [`KEY`], with `"format": "2"`.
//! - [`current`]: the app's types to and from it: the one place the app's
//!   types meet the file.
//!
//! **A newer build's settings are never saved over:** a format this build
//! doesn't know is read as [`Read::Newer`], and the app keeps nothing
//! while it runs (invariant 6).

pub mod current;
pub mod v2;

use alloc::{boxed::Box, string::String};

use serde::Serialize;
use serde_json::Value;

use crate::settings::Settings;

/// Where the settings are kept.
pub const KEY: &str = "go-voices.settings";

/// Where settings this build couldn't read are put aside, before it saves
/// its own: each under a key of its own, so none is lost (invariant 6).
#[must_use]
pub fn unreadable_key(uuid: &crate::preset_id::Uuid) -> String {
    alloc::format!("go-voices.settings.unreadable.{uuid}")
}

/// The newest format, the one this build saves.
pub const FORMAT: &str = "2";

/// Settings as read.
#[derive(Debug)]
pub enum Read {
    /// Read.
    Settings(Box<Settings>),
    /// Of a format this build doesn't know: a newer build's.
    Newer,
    /// Not settings at all.
    Unreadable,
}

/// Reads settings kept in this build's format.
#[must_use]
pub fn read(json: &str) -> Read {
    let Ok(Value::Object(mut fields)) = serde_json::from_str::<Value>(json) else {
        return Read::Unreadable;
    };
    match fields.remove("format") {
        Some(Value::String(format)) if format == FORMAT => {
            serde_json::from_value::<v2::Settings>(Value::Object(fields))
                .map_or(Read::Unreadable, |kept| {
                    Read::Settings(Box::new(current::from_v2(kept)))
                })
        }
        Some(_) => Read::Newer,
        None => Read::Unreadable,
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

/// The app's own presets, from `data/classics.json` (format 2); drafts
/// (none published) only with `drafts`.
#[must_use]
pub fn classics(json: &str, drafts: bool) -> alloc::vec::Vec<crate::settings::Preset> {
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
                .filter_map(current::classic_from_v2)
                .filter(|preset| drafts || !preset.draft)
                .collect()
        })
        .unwrap_or_default()
}
