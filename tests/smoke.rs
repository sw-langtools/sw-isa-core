use sw_isa_core::address::AddressUnit;
use sw_isa_core::endian::Endian;
use sw_isa_core::format::{FormatInfo, Length};

#[test]
fn length_size_bytes() {
    assert_eq!(Length::B1.size_bytes(), 1);
    assert_eq!(Length::B2.size_bytes(), 2);
    assert_eq!(Length::B4.size_bytes(), 4);
    assert_eq!(Length::B6.size_bytes(), 6);
}

#[test]
fn address_unit_byte_size() {
    assert_eq!(AddressUnit::Byte.byte_size(), 1);
    assert_eq!(AddressUnit::Word16.byte_size(), 2);
    assert_eq!(AddressUnit::Word24.byte_size(), 3);
    assert_eq!(AddressUnit::Word32.byte_size(), 4);
}

#[test]
fn endian_variants_compile() {
    let _ = [Endian::Big, Endian::Little, Endian::ByteStream];
}
