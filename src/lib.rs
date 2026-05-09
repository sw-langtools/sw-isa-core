//! Core ISA description traits.
//!
//! Per-ISA crates implement [`Architecture`] for their concrete ISA type.
//! Trait surface follows `gen-isa/docs/design.md` Sec 2.

#![no_std]

pub mod address;
pub mod endian;
pub mod format;
pub mod register;

/// Pure ISA description: opcodes, encoding, decoding, disassembly.
///
/// No ABI, no codegen, no IR awareness. ABI lives in `sw-target-core`;
/// codegen in `sw-codegen-core`; IR in `sw-tir`.
pub trait Architecture {
    type Opcode: Copy + core::fmt::Debug + Eq + Mnemonic;
    type Register: Copy + core::fmt::Debug + Eq + register::RegisterId;
    type Instruction: Copy + core::fmt::Debug;
    type Address: address::AddressType;
    type Format: format::FormatInfo;

    const NAME: &'static str;
    const ENDIAN: endian::Endian;
    const ADDRESS_UNIT: address::AddressUnit;
    const WORD_BITS: u32;
    const MAX_INSTR_BYTES: usize;
    const MIN_INSTR_BYTES: usize;

    fn decode(bytes: &[u8], pc: Self::Address) -> Result<(Self::Instruction, usize), DecodeError>;

    fn encode(insn: &Self::Instruction, out: &mut [u8]) -> Result<usize, EncodeError>;

    fn disassemble(insn: &Self::Instruction, w: &mut dyn core::fmt::Write) -> core::fmt::Result;
}

/// Mnemonic accessor for opcode types.
pub trait Mnemonic {
    fn mnemonic(&self) -> &'static str;
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum DecodeError {
    Truncated,
    Invalid,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum EncodeError {
    BufferTooSmall,
    InvalidOperands,
}
