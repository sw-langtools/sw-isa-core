//! Register identification.
//!
//! Per-ISA crates define a concrete `Register` type (enum or newtype)
//! and implement [`RegisterId`] for it.

pub trait RegisterId: Copy {
    fn index(self) -> u32;
    fn name(self) -> &'static str;
}
