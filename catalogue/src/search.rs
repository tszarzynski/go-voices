//! Finding patches by what you type.

use alloc::{string::String, vec::Vec};

use crate::Patch;

/// What's typed in the search field, prepared once to rank every patch.
#[derive(Clone, Debug)]
pub struct Query {
    /// Trimmed and lowercase.
    text: String,
    words: Vec<String>,
}

impl Query {
    /// Prepares `text` for matching.
    #[must_use]
    pub fn new(text: &str) -> Self {
        // Any letter, not only ASCII: a preset's name is the user's own
        // ("Ładny Pad").
        let text = text.trim().to_lowercase();
        let words = text.split_whitespace().map(String::from).collect();
        Self { text, words }
    }

    /// Whether every word typed appears in `text`, ignoring case, in any
    /// order: `warm pad` finds `Pad Warm`. How a preset's or a wave's name
    /// is searched; an empty query matches everything.
    #[must_use]
    pub fn matches(&self, text: &str) -> bool {
        let text = text.to_lowercase();
        self.words.iter().all(|word| text.contains(word.as_str()))
    }

    /// How well `patch` matches, or `None` if it doesn't. Lower is better:
    /// 0 when the name starts with the query, 1 when every word typed
    /// starts a word of the name, 2 for any other match by name or
    /// category, 3 for one only through its waves or tags.
    ///
    /// Every word of the query must appear, ignoring case, in the patch's
    /// name or its category's name or code: `warm pad` finds `Warm Pad`, and
    /// `Warm Strings` in the soft pad category. Failing that, in those or
    /// its waves' names and its tags: `303` finds the sounds on a TB303
    /// wave, `juno` those on a Juno's. An empty query matches everything.
    #[must_use]
    pub fn rank(&self, patch: &Patch) -> Option<u8> {
        if self.words.is_empty() {
            return Some(0);
        }
        let name = patch.name.to_ascii_lowercase();
        let mut category = [patch.category.name(), " ", patch.category.code()].concat();
        category.make_ascii_lowercase();
        if !self
            .words
            .iter()
            .all(|word| name.contains(word.as_str()) || category.contains(word.as_str()))
        {
            let mut sources = patch.wave_names.join(" ");
            for tag in &patch.tags {
                sources.push(' ');
                sources.push_str(tag.name());
            }
            sources.make_ascii_lowercase();
            let found = self.words.iter().all(|word| {
                [&name, &category, &sources]
                    .iter()
                    .any(|text| text.contains(word.as_str()))
            });
            return found.then_some(3);
        }
        if name.starts_with(self.text.as_str()) {
            return Some(0);
        }
        let name_words = name
            .split(|c: char| !c.is_ascii_alphanumeric())
            .filter(|w| !w.is_empty());
        let starts_words = self
            .words
            .iter()
            .all(|word| name_words.clone().any(|w| w.starts_with(word.as_str())));
        Some(if starts_words { 1 } else { 2 })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn patch(line: &str) -> Patch {
        line.parse().unwrap()
    }

    #[test]
    fn every_word_must_match_the_name_or_category() {
        let pad = patch("Warm Strings\tSPD\t87\t71\t1");
        assert_eq!(Query::new("warm pad").rank(&pad), Some(2));
        assert_eq!(Query::new("WARM spd").rank(&pad), Some(2));
        assert_eq!(Query::new("warm brass").rank(&pad), None);
    }

    #[test]
    fn ranks_name_prefixes_first() {
        let warm_pad = patch("Warm Pad\tSPD\t87\t71\t2");
        let soft_warm = patch("Soft Warm Pad\tSPD\t87\t71\t3");
        let swarmy = patch("Swarmy Pad\tSPD\t87\t71\t4");
        assert_eq!(Query::new("warm pad").rank(&warm_pad), Some(0));
        assert_eq!(Query::new("warm pad").rank(&soft_warm), Some(1));
        assert_eq!(Query::new("warm pad").rank(&swarmy), Some(2));
    }

    #[test]
    fn an_empty_query_matches_everything() {
        assert_eq!(Query::new("  ").rank(&patch("A\tPNO\t87\t64\t1")), Some(0));
    }

    #[test]
    fn a_word_not_in_the_name_is_looked_for_in_the_waves_and_tags() {
        let mut acid = patch("Squelch\tSBS\t87\t67\t1");
        acid.wave_names = alloc::vec!["TB303 Saw HD"];
        acid.tags = alloc::vec![crate::Tag::Tb303, crate::Tag::Saw];
        assert_eq!(Query::new("303").rank(&acid), Some(3));
        assert_eq!(Query::new("tb-303").rank(&acid), Some(3), "by tag");
        assert_eq!(Query::new("squelch").rank(&acid), Some(0), "by name first");
        assert_eq!(Query::new("303 bass").rank(&acid), Some(3), "a word each");
        assert_eq!(Query::new("juno").rank(&acid), None);
    }
}
