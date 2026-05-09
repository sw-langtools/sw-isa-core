//! Instruction format info.
//!
//! Length-only ISAs (COR24, CDP1802, IBM 1130) can use [`Length`].
//! Multi-format ISAs (S/370 RR/RX/RS/SI/SS) define their own enum and
//! implement [`FormatInfo`] for it.

pub trait FormatInfo: Copy + core::fmt::Debug {
    fn size_bytes(&self) -> usize;
}

/// Default format type for ISAs whose format is just instruction length.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Length {
    B1,
    B2,
    B3,
    B4,
    B6,
    B8,
}

impl FormatInfo for Length {
    fn size_bytes(&self) -> usize {
        match self {
            Length::B1 => 1,
            Length::B2 => 2,
            Length::B3 => 3,
            Length::B4 => 4,
            Length::B6 => 6,
            Length::B8 => 8,
        }
    }
}
