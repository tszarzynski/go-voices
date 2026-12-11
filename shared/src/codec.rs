//! How a setting's value is written to the keyboard and said: the one
//! encoding a part's settings ([`crate::part`]) and a sound's
//! ([`crate::layer`]) share, and their words for values.

use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};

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

    /// The bytes that write `value`.
    #[must_use]
    pub fn encode(self, value: i16) -> Vec<u8> {
        let byte = |value: i16| u8::try_from(value).unwrap_or_default();
        match self {
            Self::Byte => Vec::from([byte(value)]),
            Self::Signed => Vec::from([byte(value + 64)]),
            Self::Nibbles => Vec::from([byte(value >> 4 & 0x0F), byte(value & 0x0F)]),
            Self::Tune => [12, 8, 4, 0]
                .into_iter()
                .map(|shift| byte((value + 1024) >> shift & 0x0F))
                .collect(),
            Self::Word => [12, 8, 4, 0]
                .into_iter()
                .map(|shift| byte(value >> shift & 0x0F))
                .collect(),
        }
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
    /// So many, the `n`th's value and name read from a table.
    Listed(usize, fn(usize) -> (i16, &'static str)),
}

impl Choices {
    /// How many.
    #[must_use]
    pub const fn len(self) -> usize {
        match self {
            Self::None => 0,
            Self::Named(names) => names.len(),
            Self::Valued(pairs) => pairs.len(),
            Self::Listed(len, _) => len,
        }
    }

    /// None: a knob.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.len() == 0
    }

    /// The `n`th, in order.
    fn at(self, n: usize) -> (i16, &'static str) {
        match self {
            Self::None => (0, ""),
            Self::Named(names) => (i16::try_from(n).unwrap_or_default(), names[n]),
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
            let bytes = encoding.encode(value);
            assert_eq!(bytes.len(), usize::from(encoding.size()));
            assert_eq!(encoding.decode(|i| bytes[usize::from(i)]), value);
        }
        assert_eq!(Encoding::Nibbles.encode(140), [8, 12]);
        // The 808 Kit's snare, 2190, as the probe read it.
        assert_eq!(Encoding::Word.encode(2190), [0, 8, 8, 14]);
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
