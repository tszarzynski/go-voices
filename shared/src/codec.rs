#![deny(clippy::wildcard_enum_match_arm)]
//! How a setting's value is written to the keyboard and said: the one
//! encoding a part's settings ([`crate::part`]) and a sound's
//! ([`crate::layer`]) share, and their words for values.

use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};

/// A 7-bit byte, 0–127: all a data set for the keyboard carries. A byte
/// with its top bit set is a status byte, which would cut the message
/// short and start another; there's no making one of those here.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct U7(u8);

impl U7 {
    /// `byte`, if it's 0–127.
    #[must_use]
    pub const fn new(byte: u8) -> Option<Self> {
        if byte <= 0x7F { Some(Self(byte)) } else { None }
    }

    /// `value`, if it's 0–127.
    #[must_use]
    pub fn of(value: impl TryInto<u8>) -> Option<Self> {
        Self::new(value.try_into().ok()?)
    }

    /// The low 4 bits of `value`: one of the nibbles a wider value is
    /// written as.
    #[must_use]
    pub const fn nibble(value: u32) -> Self {
        Self((value & 0x0F) as u8)
    }

    /// Each of `bytes`, if every one is 0–127.
    #[must_use]
    pub fn all(bytes: &[u8]) -> Option<Vec<Self>> {
        bytes.iter().map(|&byte| Self::new(byte)).collect()
    }

    /// The byte.
    #[must_use]
    pub const fn get(self) -> u8 {
        self.0
    }
}

/// 7-bit bytes, each checked when the code is built: `u7![0x10, 1]`.
#[macro_export]
macro_rules! u7 {
    ($($byte:expr),* $(,)?) => {
        [$(const {
            match $crate::codec::U7::new($byte) {
                Some(byte) => byte,
                None => panic!("not a 7-bit byte"),
            }
        }),*]
    };
}

/// How a value is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Encoding {
    /// One byte, as it is.
    Byte,
    /// One byte, offset by 64: 0 at 64.
    Signed,
    /// Two bytes of four bits each, high then low (values up to 255).
    Nibbles,
    /// Four bytes of four bits each, offset by 1024: the master tune, in
    /// tenths of a cent.
    Tune,
    /// Four bytes of four bits each, as it is: a wave's number.
    Word,
}

impl Encoding {
    /// How many bytes a value takes.
    #[must_use]
    pub const fn size(self) -> u8 {
        match self {
            Self::Byte | Self::Signed => 1,
            Self::Nibbles => 2,
            Self::Tune | Self::Word => 4,
        }
    }

    /// The values it can write, lowest and highest.
    #[must_use]
    pub const fn span(self) -> (i16, i16) {
        match self {
            Self::Byte => (0, 127),
            Self::Signed => (-64, 63),
            Self::Nibbles => (0, 255),
            Self::Tune => (-1024, i16::MAX - 1024),
            Self::Word => (0, i16::MAX),
        }
    }

    /// The bytes that write `value`; none if it can't be written this way.
    #[must_use]
    pub fn encode(self, value: i16) -> Option<Vec<U7>> {
        let (low, high) = self.span();
        if !(low..=high).contains(&value) {
            return None;
        }
        let nibbles = |value: i32, count: u32| {
            (0..count)
                .rev()
                .map(move |n| U7::nibble(value.cast_unsigned() >> (4 * n)))
        };
        let value = i32::from(value);
        Some(match self {
            Self::Byte => Vec::from([U7::of(value)?]),
            Self::Signed => Vec::from([U7::of(value + 64)?]),
            Self::Nibbles => nibbles(value, 2).collect(),
            Self::Tune => nibbles(value + 1024, 4).collect(),
            Self::Word => nibbles(value, 4).collect(),
        })
    }

    /// The value these bytes write, the first at `byte(0)`.
    #[must_use]
    pub fn decode(self, byte: impl Fn(u8) -> u8) -> i16 {
        let first = i16::from(byte(0));
        match self {
            Self::Byte => first,
            Self::Signed => first - 64,
            Self::Nibbles => (first & 0x0F) << 4 | i16::from(byte(1) & 0x0F),
            Self::Tune => (0..4).fold(0, |value, n| value << 4 | i16::from(byte(n) & 0x0F)) - 1024,
            Self::Word => (0..4).fold(0, |value, n| value << 4 | i16::from(byte(n) & 0x0F)),
        }
    }
}

/// The lowest and highest of a table's values, each row's first field:
/// `span!(pairs)`, in a `const` too.
#[macro_export]
macro_rules! span {
    ($table:expr) => {{
        let table = $table;
        let (mut low, mut high) = (i16::MAX, i16::MIN);
        let mut n = 0;
        while n < table.len() {
            let value = table[n].0;
            if value < low {
                low = value;
            }
            if value > high {
                high = value;
            }
            n += 1;
        }
        (low, high)
    }};
}

/// The last of `len` values counted from 0.
#[expect(
    clippy::cast_possible_wrap,
    clippy::cast_possible_truncation,
    reason = "a short list"
)]
const fn last(len: usize) -> i16 {
    len as i16 - 1
}

/// A setting's choices, each a value and its name, from tables that are
/// there already: nothing built to look one up.
#[derive(Clone, Copy)]
pub enum Choices {
    /// A knob, not a choice.
    None,
    /// Values 0, 1, 2 … named in order. For a setting presets keep, only
    /// where Roland or music fixes the order (invariant 30).
    Named(&'static [&'static str]),
    /// Each value with its name.
    Valued(&'static [(i16, &'static str)]),
    /// A switch: off (0) then on (1), so named; shown as a toggle.
    Switch(&'static [&'static str; 2]),
    /// So many, the `n`th's value and name read from a table.
    Listed(usize, fn(usize) -> (i16, &'static str)),
}

impl Choices {
    /// Off and on, the switch every unit and setting shares.
    pub const OFF_ON: Self = Self::Switch(&[crate::words::OFF, crate::words::ON]);

    /// How many.
    #[must_use]
    pub const fn len(self) -> usize {
        match self {
            Self::None => 0,
            Self::Named(names) => names.len(),
            Self::Valued(pairs) => pairs.len(),
            Self::Listed(len, _) => len,
            Self::Switch(names) => names.len(),
        }
    }

    /// A switch, off or on.
    #[must_use]
    pub const fn is_switch(self) -> bool {
        matches!(self, Self::Switch(_))
    }

    /// None: a knob.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.len() == 0
    }

    /// Their lowest and highest values, where the table says them without
    /// looking each up: none for a knob or a listed table.
    #[must_use]
    pub const fn span(self) -> Option<(i16, i16)> {
        match self {
            Self::None | Self::Listed(..) => None,
            Self::Named(names) => Some((0, last(names.len()))),
            Self::Switch(names) => Some((0, last(names.len()))),
            Self::Valued(pairs) => Some(span!(pairs)),
        }
    }

    /// The `n`th, in order.
    fn at(self, n: usize) -> (i16, &'static str) {
        match self {
            Self::None => (0, ""),
            Self::Named(names) => (i16::try_from(n).unwrap_or_default(), names[n]),
            Self::Switch(names) => (i16::try_from(n).unwrap_or_default(), names[n]),
            Self::Valued(pairs) => pairs[n],
            Self::Listed(_, at) => at(n),
        }
    }

    /// Each, in order.
    pub fn iter(self) -> impl Iterator<Item = (i16, &'static str)> {
        (0..self.len()).map(move |n| self.at(n))
    }

    /// `value`'s name, if it's one of them.
    #[must_use]
    pub fn name(self, value: i16) -> Option<&'static str> {
        self.iter()
            .find(|&(each, _)| each == value)
            .map(|(_, name)| name)
    }
}

/// A value in words, signed ones with their sign: `+7`, `−12`, `0`, `100`.
#[must_use]
pub fn number(value: i16, signed: bool) -> String {
    match value {
        v if signed && v > 0 => format!("+{v}"),
        v if v < 0 => format!("−{}", -v),
        v => v.to_string(),
    }
}

/// A pan in words, 64 the centre: `C`, `L20`, `R63`.
#[must_use]
pub fn pan(value: i16) -> String {
    match value {
        64 => "C".into(),
        v if v < 64 => format!("L{}", 64 - v),
        v => format!("R{}", v - 64),
    }
}

/// A pan from the middle in words, 0 the centre: `0`, `L20`, `R63`.
#[must_use]
pub fn pan_offset(value: i16) -> String {
    match value {
        0 => "0".into(),
        v if v < 0 => format!("L{}", -v),
        v => format!("R{v}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_round_trip() {
        for (encoding, value) in [
            (Encoding::Byte, 100),
            (Encoding::Signed, -20),
            (Encoding::Nibbles, 140),
            (Encoding::Word, 2190),
        ] {
            let bytes = encoding.encode(value).unwrap();
            assert_eq!(bytes.len(), usize::from(encoding.size()));
            assert_eq!(encoding.decode(|i| bytes[usize::from(i)].get()), value);
        }
        assert_eq!(Encoding::Nibbles.encode(140), Some(u7![8, 12].into()));
        // The 808 Kit's snare, 2190, as the probe read it.
        assert_eq!(Encoding::Word.encode(2190), Some(u7![0, 8, 8, 14].into()));
    }

    #[test]
    fn a_value_an_encoding_can_t_write_gives_no_bytes() {
        // 128 as one byte would be a status byte: the message cut short.
        assert_eq!(Encoding::Byte.encode(128), None);
        assert_eq!(Encoding::Byte.encode(-1), None);
        assert_eq!(Encoding::Signed.encode(64), None);
        assert_eq!(Encoding::Nibbles.encode(256), None);
        assert_eq!(Encoding::Word.encode(-1), None);
        for encoding in [
            Encoding::Byte,
            Encoding::Signed,
            Encoding::Nibbles,
            Encoding::Tune,
            Encoding::Word,
        ] {
            for value in <[i16; 2]>::from(encoding.span()) {
                let bytes = encoding.encode(value).unwrap();
                assert_eq!(encoding.decode(|i| bytes[usize::from(i)].get()), value);
            }
        }
    }

    #[test]
    fn values_in_words() {
        assert_eq!(number(7, true), "+7");
        assert_eq!(number(7, false), "7");
        assert_eq!(number(-12, false), "−12");
        assert_eq!(pan(44), "L20");
        assert_eq!(pan_offset(-20), "L20");
    }
}
