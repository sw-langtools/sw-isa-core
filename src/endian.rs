//! Endianness declaration.

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Endian {
    Big,
    Little,
    /// COR24-style: instruction bytes are a flat stream; multi-byte
    /// fields are positional rather than endian-interpreted.
    ByteStream,
}
