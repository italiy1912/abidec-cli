#[path = "../src/abi.rs"]
mod abi;

use abi::{decode_static, parse_types, DecodeError, StaticType, Value};

fn word(hex: &str) -> String {
    format!("{:0>64}", hex)
}

fn data(words: &[&str]) -> String {
    let mut body = String::from("0x");
    for part in words {
        body.push_str(&word(part));
    }
    body
}

#[test]
fn decodes_uint_and_address() {
    let types = parse_types("uint256,address").unwrap();
    let input = data(&["2a", "1111111111111111111111111111111111111111"]);
    let values = decode_static(&types, &input).unwrap();
    assert_eq!(values[0].to_string(), "42");
    assert_eq!(values[1].to_string(), "0x1111111111111111111111111111111111111111");
}

#[test]
fn formats_zero_uint() {
    let types = parse_types("uint").unwrap();
    let values = decode_static(&types, &data(&["0"])).unwrap();
    assert_eq!(values[0].to_string(), "0");
}

#[test]
fn decodes_bool_and_bytes32() {
    let types = parse_types("bool,bytes32").unwrap();
    let input = data(&["01", "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"]);
    let values = decode_static(&types, &input).unwrap();
    assert_eq!(values[0], Value::Bool(true));
    assert_eq!(values[1].to_string(), format!("0x{}", "aa".repeat(32)));
}

#[test]
fn decodes_zero_address() {
    let types = parse_types("address").unwrap();
    let values = decode_static(&types, &data(&["0"])).unwrap();
    assert_eq!(values[0].to_string(), "0x0000000000000000000000000000000000000000");
}

#[test]
fn rejects_dirty_address_padding() {
    let types = vec![StaticType::Address];
    let dirty = format!("0x01{}", "00".repeat(31));
    assert_eq!(decode_static(&types, &dirty), Err(DecodeError::AddressPadding));
}

#[test]
fn rejects_bad_bool_word() {
    let types = vec![StaticType::Bool];
    let bad = format!("0x{}02", "00".repeat(31));
    assert_eq!(decode_static(&types, &bad), Err(DecodeError::BoolWord));
}

#[test]
fn rejects_short_data() {
    let types = vec![StaticType::Uint256];
    assert_eq!(decode_static(&types, "0x00"), Err(DecodeError::BadLength(1)));
}

#[test]
fn rejects_unknown_type() {
    assert_eq!(
        parse_types("uint256,string"),
        Err(DecodeError::UnknownType("string".to_string()))
    );
}

#[test]
fn accepts_uppercase_hex() {
    let types = vec![StaticType::Uint256];
    let upper = format!("0x{}2A", "00".repeat(31));
    let values = decode_static(&types, &upper).unwrap();
    assert_eq!(values[0].to_string(), "42");
}
