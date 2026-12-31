#![deny(clippy::wildcard_enum_match_arm)]
//! The settings as they're kept: a format of their own, apart from the
//! app's types, so the app can change without changing what's kept
//! (D-54, invariant 30).
//!
//! - [`v2`]: what this build keeps, under [`KEY`], with `"format": "4"`.
//! - [`current`]: the app's types to and from it: the one place the app's
//!   types meet the file.
//!
//! **Only ever added to** (invariant 30): a field or case is never
//! renamed, removed, retyped or given another meaning, and each addition
//! is a new format number. So a build reads every format up to its own
//! with the same types, and one above its own is a newer build's: read
//! as [`Read::Newer`], opened without saving (invariant 6). The schema
//! test refuses a change that isn't an addition, and an addition without
//! a new number.

pub mod current;
pub mod v2;

use alloc::{boxed::Box, string::String, sync::Arc, vec::Vec};

use serde::Serialize;
use serde_json::Value;

use crate::settings::{Preset, Settings};

/// Where the settings are kept.
pub const KEY: &str = "go-voices.settings";

/// How many launches' settings are kept as they were read (invariant 6).
pub const BACKUPS: u32 = 3;

/// Where older builds kept their settings, read by nothing now, forgotten
/// at each launch: 1.2.0's (`settings.json`) and the first build's
/// (`settings`). At the user's word, 30 Dec 2026 ("Delete both").
pub const GONE: [&str; 2] = ["settings.json", "settings"];

/// Where the Mac app kept Text Size and Theme itself, before the core
/// did: carried over once, then forgotten (31 Dec 2026, "carry them
/// over").
pub const SHELL_LOOKS: [&str; 2] = ["textSize", "look"];

/// Text Size as the Mac app kept it.
#[must_use]
pub fn shell_text_size(text: &str) -> Option<crate::view::TextSize> {
    match text {
        "comfortable" => Some(crate::view::TextSize::Comfortable),
        "compact" => Some(crate::view::TextSize::Compact),
        _ => None,
    }
}

/// Theme as the Mac app kept it.
#[must_use]
pub fn shell_look(text: &str) -> Option<crate::view::Look> {
    match text {
        "red" => Some(crate::view::Look::Red),
        "dark" => Some(crate::view::Look::Dark),
        _ => None,
    }
}

/// Where settings this build couldn't read are kept for good, each under a
/// key of its own, before it saves its own (invariant 6).
#[must_use]
pub fn unreadable_key(uuid: &crate::preset_id::Uuid) -> String {
    alloc::format!("go-voices.settings.unreadable.{uuid}")
}

/// Where the settings read at launch `launch` are kept as they were, before
/// anything is saved: one of [`BACKUPS`], the oldest replaced.
#[must_use]
pub fn backup_key(launch: u32) -> String {
    alloc::format!("go-voices.settings.backup.{}", launch % BACKUPS)
}

/// The format this build saves: it reads this one and every one before it
/// back to [`OLDEST`].
pub const FORMAT: u32 = 4;

/// The oldest format this build reads.
pub const OLDEST: u32 = 2;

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

/// Reads settings kept in a format this build knows.
#[must_use]
pub fn read(json: &str) -> Read {
    let Ok(Value::Object(mut fields)) = serde_json::from_str::<Value>(json) else {
        return Read::Unreadable;
    };
    let Some(tag) = fields.remove("format") else {
        return Read::Unreadable;
    };
    // A tag this build can't make out is a later build's, never saved over.
    match format_of(Some(&tag)) {
        Some(format) if format > FORMAT => Read::Newer,
        Some(OLDEST..) => serde_json::from_value::<v2::Settings>(Value::Object(fields))
            .map_or(Read::Unreadable, |kept| {
                Read::Settings(Box::new(current::from_v2(kept)))
            }),
        // Before the oldest this build reads: an earlier build's, not read.
        Some(_) => Read::Unreadable,
        None => Read::Newer,
    }
}

/// The format a file says it's in: its number, kept as text (`"2"`).
fn format_of(tag: Option<&Value>) -> Option<u32> {
    tag?.as_str()?.parse().ok()
}

/// How many launches the settings `json` were saved after, read from them
/// even if nothing else can be.
#[must_use]
pub fn launches(json: &str) -> u32 {
    serde_json::from_str::<Value>(json)
        .ok()
        .and_then(|kept| kept.get("launches")?.as_u64())
        .and_then(|n| u32::try_from(n).ok())
        .unwrap_or(0)
}

/// The settings as kept, in this build's format; none if they can't be
/// written, so nothing is saved over what's kept.
#[must_use]
pub fn save(settings: &Settings) -> Option<String> {
    tagged(&current::to_v2(settings))
}

/// The presets as last written, while they're the same list: a save
/// writes only the rest again.
#[derive(Clone, Debug, Default)]
pub struct PresetsWritten(Option<(Arc<Vec<Preset>>, String)>);

/// Where the presets go in what [`save`] writes, written empty: the
/// settings' own key `presets`, at the top ([`top_level`]), never one
/// inside the setup.
const NO_PRESETS: &str = r#""presets":[]"#;

/// Where in `text`, JSON, the top object's own `key` starts: found by
/// depth, outside strings, so a key of the same name further in never is.
fn top_level(text: &str, key: &str) -> Option<usize> {
    let (mut depth, mut in_string, mut escaped) = (0_u32, false, false);
    for (at, byte) in text.bytes().enumerate() {
        if in_string {
            match byte {
                _ if escaped => escaped = false,
                b'\\' => escaped = true,
                b'"' => in_string = false,
                _ => {}
            }
            continue;
        }
        match byte {
            b'"' if depth == 1 && text[at..].starts_with(key) => return Some(at),
            b'"' => in_string = true,
            b'{' | b'[' => depth += 1,
            b'}' | b']' => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
    None
}

/// [`save`], the same text, with the presets written again only when
/// they're another list than `written` has: a knob turned costs as much
/// with 9 presets as with 200.
pub fn save_reusing(settings: &Settings, written: &mut PresetsWritten) -> Option<String> {
    let presets = match &written.0 {
        Some((of, json)) if Arc::ptr_eq(of, &settings.presets) => json.clone(),
        _ => {
            let json = serde_json::to_string(&current::presets_to_v2(&settings.presets)).ok()?;
            written.0 = Some((Arc::clone(&settings.presets), json.clone()));
            json
        }
    };
    let mut rest = current::to_v2(&Settings {
        presets: Arc::default(),
        ..settings.clone()
    });
    rest.presets.clear();
    let text = tagged(&rest)?;
    let Some(at) = top_level(&text, NO_PRESETS) else {
        return save(settings);
    };
    let text = alloc::format!(
        "{}\"presets\":{presets}{}",
        &text[..at],
        &text[at + NO_PRESETS.len()..]
    );
    debug_assert_eq!(
        Some(&text),
        save(settings).as_ref(),
        "the presets reused as written"
    );
    Some(text)
}

/// `kept` with its format recorded.
fn tagged<T: Serialize>(kept: &T) -> Option<String> {
    #[derive(Serialize)]
    struct Tagged<'a, T> {
        format: String,
        #[serde(flatten)]
        kept: &'a T,
    }
    let text = serde_json::to_string(&Tagged {
        format: alloc::format!("{FORMAT}"),
        kept,
    });
    debug_assert!(text.is_ok(), "settings that can't be written: {text:?}");
    text.ok()
}

/// The app's own presets, from `data/classics.json` (format 2); drafts
/// (none published) only with `drafts`.
#[must_use]
pub fn classics(json: &str, drafts: bool) -> alloc::vec::Vec<crate::settings::Preset> {
    let Ok(Value::Object(mut fields)) = serde_json::from_str::<Value>(json) else {
        return alloc::vec::Vec::new();
    };
    if !format_of(fields.remove("format").as_ref())
        .is_some_and(|format| (OLDEST..=FORMAT).contains(&format))
    {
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

#[cfg(test)]
mod tests {
    //! The format is only ever added to (invariant 30): its schema, made from
    //! [`v2`]'s types, is frozen for each format number in `frozen/`.
    //! This build's must be its number's exactly, and hold every earlier
    //! one: a field or case renamed, removed, retyped or with another
    //! default fails here, by name.

    extern crate std;

    use alloc::{format, string::String, vec::Vec};

    use serde_json::{Map, Value};

    use super::*;

    /// Each format's frozen schema. A new number's is written by
    /// `just freeze-schema`, once; never edited.
    const FROZEN: [(u32, &str); 3] = [
        (2, include_str!("frozen/format-2.json")),
        (3, include_str!("frozen/format-3.json")),
        (4, include_str!("frozen/format-4.json")),
    ];

    /// This build's schema: every type inlined, so only what's in the file
    /// counts (not the Rust names), without the docs.
    fn schema() -> Value {
        let generator = schemars::generate::SchemaSettings::draft2020_12()
            .with(|settings| settings.inline_subschemas = true)
            .into_generator();
        let mut schema = serde_json::to_value(generator.into_root_schema_for::<v2::Settings>())
            .expect("a schema");
        without_docs(&mut schema);
        schema
    }

    fn without_docs(value: &mut Value) {
        match value {
            Value::Object(fields) => {
                for doc in ["description", "title", "$schema"] {
                    fields.remove(doc);
                }
                fields.values_mut().for_each(without_docs);
            }
            Value::Array(items) => items.iter_mut().for_each(without_docs),
            Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
        }
    }

    /// Where `old` isn't held by `new`: each of its fields there and held,
    /// each of its choices among `new`'s, nothing newly required.
    fn breaks(old: &Value, new: &Value, at: &str, found: &mut Vec<String>) {
        match (old, new) {
            (Value::Object(old), Value::Object(new)) => breaks_object(old, new, at, found),
            (Value::Array(old), Value::Array(new)) => {
                for item in old {
                    let mut none = Vec::new();
                    if !new.iter().any(|new| {
                        none.clear();
                        breaks(item, new, at, &mut none);
                        none.is_empty()
                    }) {
                        found.push(format!("{at}: {item} gone"));
                    }
                }
            }
            _ if old == new => {}
            _ => found.push(format!("{at}: {old} is now {new}")),
        }
    }

    fn breaks_object(
        old: &Map<String, Value>,
        new: &Map<String, Value>,
        at: &str,
        found: &mut Vec<String>,
    ) {
        for (key, old) in old.iter().filter(|(key, _)| *key != "required") {
            let at = format!("{at}/{key}");
            match new.get(key) {
                None => found.push(format!("{at}: gone")),
                Some(new) => breaks(old, new, &at, found),
            }
        }
        // A restriction an earlier format didn't have refuses what it kept.
        for key in RESTRICTS
            .iter()
            .filter(|key| new.contains_key(**key) && !old.contains_key(**key))
        {
            found.push(format!("{at}/{key}: new"));
        }
        // A field newly required: an earlier format's files lack it.
        let required = |fields: &Map<String, Value>| match fields.get("required") {
            Some(Value::Array(names)) => names.clone(),
            _ => Vec::new(),
        };
        let was = required(old);
        for field in required(new).iter().filter(|field| !was.contains(field)) {
            found.push(format!("{at}: {field} newly required"));
        }
    }

    /// The schema words that narrow what reads.
    const RESTRICTS: [&str; 12] = [
        "enum",
        "const",
        "maximum",
        "minimum",
        "exclusiveMaximum",
        "exclusiveMinimum",
        "maxLength",
        "minLength",
        "maxItems",
        "pattern",
        "additionalProperties",
        "unevaluatedProperties",
    ];

    fn frozen(json: &str) -> Value {
        serde_json::from_str(json).expect("a frozen schema")
    }

    #[test]
    fn the_format_is_its_number_s_frozen_schema() {
        let now = schema();
        let Some((_, json)) = FROZEN.iter().find(|(format, _)| *format == FORMAT) else {
            panic!(
                "format {FORMAT} has no frozen schema: `just freeze-schema`, then list it in FROZEN"
            );
        };
        assert!(
            frozen(json) == now,
            "the saved format changed. Only an addition is allowed, and it is a new format: \
             FORMAT + 1, its schema frozen (`just freeze-schema`). Anything else would break settings \
             already kept (invariant 30)."
        );
    }

    #[test]
    fn every_earlier_format_is_still_read() {
        let now = schema();
        for (format, json) in FROZEN {
            let mut found = Vec::new();
            breaks(&frozen(json), &now, "", &mut found);
            assert!(
                found.is_empty(),
                "format {format}'s settings would no longer read: {found:#?}"
            );
        }
    }

    fn fields(schema: &mut Value) -> &mut Map<String, Value> {
        schema["properties"].as_object_mut().unwrap()
    }

    #[test]
    fn the_check_refuses_a_rename_a_removal_a_retype_and_a_new_default() {
        let old = schema();
        let changed = |change: fn(&mut Value)| {
            let mut new = old.clone();
            change(&mut new);
            let mut found = Vec::new();
            breaks(&old, &new, "", &mut found);
            found
        };
        let renamed = changed(|s| {
            let channel = fields(s).remove("channel").unwrap();
            fields(s).insert("midi-channel".into(), channel);
        });
        assert!(
            renamed.iter().any(|f| f.contains("channel: gone")),
            "{renamed:?}"
        );
        assert!(
            !changed(|s| {
                fields(s).remove("presets");
            })
            .is_empty(),
            "removed"
        );
        assert!(
            !changed(|s| fields(s)["channel"]["type"] = "string".into()).is_empty(),
            "retyped"
        );
        assert!(
            !changed(|s| fields(s)["channel"]["default"] = 5.into()).is_empty(),
            "a new default"
        );
        assert!(
            changed(|s| {
                fields(s).insert("tags".into(), serde_json::json!({"type": "array"}));
            })
            .is_empty(),
            "an addition is allowed"
        );
        assert!(
            !changed(|s| fields(s)["channel"]["maximum"] = 16.into()).is_empty(),
            "a new restriction"
        );
        assert!(
            !changed(|s| s["required"] = serde_json::json!(["channel"])).is_empty(),
            "newly required"
        );
    }

    /// Every field of the fixture, given a value of the wrong kind: the file
    /// still reads, and every other top-level field reads as before. Only
    /// the format tag and the presets list, if not one, make it unreadable.
    #[test]
    fn a_wrong_value_anywhere_loses_only_that_value() {
        const FIXTURE: &str = include_str!("../../tests/fixtures/settings-format-2.json");
        fn saved(json: &Value) -> Map<String, Value> {
            let Read::Settings(settings) = read(&json.to_string()) else {
                panic!("not read");
            };
            let Value::Object(fields) = serde_json::from_str(&save(&settings).unwrap()).unwrap()
            else {
                panic!("not an object");
            };
            fields
        }
        fn paths(value: &Value, at: &mut Vec<String>, all: &mut Vec<Vec<String>>) {
            let children: Vec<(String, &Value)> = match value {
                Value::Object(fields) => fields.iter().map(|(k, v)| (k.clone(), v)).collect(),
                Value::Array(items) => items
                    .iter()
                    .enumerate()
                    .map(|(i, v)| (i.to_string(), v))
                    .collect(),
                Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => return,
            };
            for (key, child) in children {
                at.push(key);
                all.push(at.clone());
                paths(child, at, all);
                at.pop();
            }
        }
        let fixture: Value = serde_json::from_str(FIXTURE).unwrap();
        let before = saved(&fixture);
        let mut all = Vec::new();
        paths(&fixture, &mut Vec::new(), &mut all);
        for path in all.iter().filter(
            |path| !matches!(path.as_slice(), [only] if only == "format" || only == "presets"),
        ) {
            let mut changed = fixture.clone();
            let field = path.iter().fold(&mut changed, |value, key| match value {
                Value::Array(items) => &mut items[key.parse::<usize>().unwrap()],
                value @ (Value::Null
                | Value::Bool(_)
                | Value::Number(_)
                | Value::String(_)
                | Value::Object(_)) => &mut value[key.as_str()],
            });
            *field = if field.is_string() {
                7.into()
            } else {
                "wrong".into()
            };
            let after = saved(&changed);
            for (key, value) in &before {
                if *key != path[0] {
                    assert_eq!(after.get(key), Some(value), "{path:?} lost {key}");
                }
            }
        }
    }

    /// This build's schema, for `just freeze-schema`.
    #[test]
    #[ignore = "run by `just freeze-schema`"]
    fn print_the_schema() {
        std::println!("{}", serde_json::to_string_pretty(&schema()).unwrap());
    }

    #[test]
    fn where_the_settings_are_kept_never_changes() {
        assert_eq!(KEY, "go-voices.settings");
        assert_eq!(backup_key(4), "go-voices.settings.backup.1");
    }

    #[test]
    fn the_presets_go_only_where_the_settings_own_key_is() {
        let key = r#""presets":[]"#;
        // Inside the setup, or inside a string, never.
        let text = r#"{"setup":{"presets":[]},"name":"\"presets\":[]","presets":[]}"#;
        let at = super::top_level(text, key).unwrap();
        assert_eq!(&text[at - 1..], r#","presets":[]}"#);
        assert_eq!(super::top_level(r#"{"setup":{"presets":[]}}"#, key), None);
    }
}
