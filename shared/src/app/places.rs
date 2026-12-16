//! Where the app runs, and the browser's places.

use super::*;

/// Where the app runs: it decides how Bluetooth keyboards are paired.
#[derive(Facet, Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub enum Platform {
    /// Paired in Audio MIDI Setup.
    #[default]
    Mac,
    /// Paired in the system's Bluetooth MIDI sheet, opened from the app.
    Ios,
    /// Scanned for and connected in the app.
    Android,
}

/// A place in the sidebar tree: which patches the list holds before
/// searching.
#[derive(Facet, Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub enum Place {
    /// The whole catalogue.
    #[default]
    All,
    /// Starred patches.
    Favourites,
    /// The last patches picked, most recent first.
    Recent,
    /// The presets: the list shows them instead of sounds.
    Presets,
    /// The presets of one group.
    Group(PresetGroup),
    /// One bank.
    Bank(Bank),
    /// One category of one bank.
    Category {
        /// The bank.
        bank: Bank,
        /// The category.
        category: Category,
    },
    /// The sounds with a tag: built on a machine's waves, or a kind's.
    Tag(Tag),
    /// The sounds built on the same waves as this one (its id), the most
    /// alike first; it leads.
    Like(u32),
}

impl Place {
    /// The bank it's in, if it's in one.
    #[must_use]
    pub const fn bank(self) -> Option<Bank> {
        match self {
            Self::Bank(bank) | Self::Category { bank, .. } => Some(bank),
            Self::All
            | Self::Favourites
            | Self::Recent
            | Self::Presets
            | Self::Group(_)
            | Self::Tag(_)
            | Self::Like(_) => None,
        }
    }

    /// Its category, if it's one.
    #[must_use]
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "a place's category, if it has one: none for the rest"
    )]
    pub const fn category(self) -> Option<Category> {
        match self {
            Self::Category { category, .. } => Some(category),
            _ => None,
        }
    }

    /// Listed in an order of its own (the latest, the most alike), not by
    /// category.
    #[must_use]
    pub const fn ordered(self) -> bool {
        matches!(self, Self::Recent | Self::Like(_))
    }

    /// Whether the list shows presets: all of them, or a group's.
    #[must_use]
    pub const fn presets(self) -> bool {
        matches!(self, Self::Presets | Self::Group(_))
    }

    /// Its presets' group, if it's one.
    #[must_use]
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "a place's presets' group, if it has one: none for the rest"
    )]
    pub const fn group(self) -> Option<PresetGroup> {
        match self {
            Self::Group(group) => Some(group),
            _ => None,
        }
    }

    /// Its tag, if it's one.
    #[must_use]
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "a place's tag, if it has one: none for the rest"
    )]
    pub const fn tag(self) -> Option<Tag> {
        match self {
            Self::Tag(tag) => Some(tag),
            _ => None,
        }
    }
}

/// A group of presets in the tree (D-69): the person's own, the app's
/// by kind, or the app's drafts.
#[derive(
    Facet, Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord,
)]
#[repr(C)]
pub enum PresetGroup {
    /// The person's own.
    #[default]
    Yours,
    /// The app's sounds to play.
    Sounds,
    /// The app's backing tracks, for the Looper.
    Backing,
    /// The app's demo songs, for the Looper.
    Demos,
    /// The app's not published yet: only in a build from source.
    Drafts,
}

impl PresetGroup {
    /// In the tree's order.
    pub const ALL: [Self; 5] = [
        Self::Yours,
        Self::Sounds,
        Self::Backing,
        Self::Demos,
        Self::Drafts,
    ];
}

/// Where the settings kept are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stored {
    /// Not read yet.
    Loading,
    /// Read, or there were none: changes are saved.
    Read,
    /// Kept, but not in a form this build reads: kept as they are.
    Unreadable,
    /// Kept by a newer build, in a format this one doesn't know: never
    /// saved over (invariant 6), and the app says so.
    Newer,
}
