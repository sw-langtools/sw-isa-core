//! Address-arithmetic primitives.
//!
//! [`AddressUnit`] tells the IR and codegen how the ISA addresses memory.
//! Word-addressed ISAs (IBM 1130) and byte-addressed ISAs (most others)
//! must not be silently mixed; per-ISA newtype wrappers around `AddressType`
//! enforce this at compile time.

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum AddressUnit {
    Byte,
    Word16,
    Word24,
    Word32,
}

impl AddressUnit {
    /// Bytes per address-unit step.
    pub const fn byte_size(self) -> usize {
        match self {
            AddressUnit::Byte => 1,
            AddressUnit::Word16 => 2,
            AddressUnit::Word24 => 3,
            AddressUnit::Word32 => 4,
        }
    }
}

/// Per-ISA address type. Newtype around an integer; arithmetic is in
/// address-units, not bytes.
pub trait AddressType: Copy + Ord {
    fn to_u64(self) -> u64;
    fn from_u64(v: u64) -> Self;
    /// Step `n` address-units forward (or backward if `n` is negative).
    fn step(self, n: i64) -> Self;
}
