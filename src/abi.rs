//! Static ABI decoding for fixed-size return words.
//!
//! Only static types are supported. Dynamic arrays and strings need offset
//! handling, so they are rejected by the type parser.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeError {
    EmptyTypes,
    UnknownType(String),
    InvalidHex,
    BadLength(usize),
    AddressPadding,
    BoolWord,
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyTypes => write!(f, "type list is empty"),
            Self::UnknownType(name) => write!(f, "unsupported type: {name}"),
            Self::InvalidHex => write!(f, "hex data must contain pairs of 0-9a-f"),
            Self::BadLength(len) => write!(f, "expected 32-byte words, got {len} bytes"),
            Self::AddressPadding => write!(f, "address word has non-zero padding"),
            Self::BoolWord => write!(f, "bool word must be zero or one"),
        }
    }
}

impl std::error::Error for DecodeError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StaticType {
    Uint256,
    Address,
    Bool,
    Bytes32,
}

impl StaticType {
    pub fn parse(input: &str) -> Result<Self, DecodeError> {
        match input.trim() {
            "uint256" | "uint" => Ok(Self::Uint256),
            "address" => Ok(Self::Address),
            "bool" => Ok(Self::Bool),
            "bytes32" => Ok(Self::Bytes32),
            other => Err(DecodeError::UnknownType(other.to_string())),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Uint256 => "uint256",
            Self::Address => "address",
            Self::Bool => "bool",
            Self::Bytes32 => "bytes32",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct U256 {
    bytes: [u8; 32],
}

impl U256 {
    pub fn from_word(bytes: [u8; 32]) -> Self {
        Self { bytes }
    }

    pub fn to_decimal(&self) -> String {
        if self.bytes.iter().all(|byte| *byte == 0) {
            return "0".to_string();
        }
        let mut value = self.bytes;
        let mut digits = Vec::new();
        while value.iter().any(|byte| *byte != 0) {
            let mut remainder = 0u16;
            for byte in value.iter_mut() {
                let current = (remainder << 8) | u16::from(*byte);
                *byte = (current / 10) as u8;
                remainder = current % 10;
            }
            digits.push(b'0' + remainder as u8);
        }
        digits.reverse();
        String::from_utf8(digits).expect("decimal digits are valid utf-8")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Uint(U256),
    Address([u8; 20]),
    Bool(bool),
    FixedBytes([u8; 32]),
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Uint(value) => write!(f, "{}", value.to_decimal()),
            Self::Address(bytes) => write!(f, "0x{}", hex_encode(bytes)),
            Self::Bool(value) => write!(f, "{value}"),
            Self::FixedBytes(bytes) => write!(f, "0x{}", hex_encode(bytes)),
        }
    }
}

pub fn parse_types(input: &str) -> Result<Vec<StaticType>, DecodeError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(DecodeError::EmptyTypes);
    }
    trimmed.split(',').map(StaticType::parse).collect()
}

pub fn decode_static(types: &[StaticType], data: &str) -> Result<Vec<Value>, DecodeError> {
    if types.is_empty() {
        return Err(DecodeError::EmptyTypes);
    }
    let bytes = decode_hex(data)?;
    let expected = types.len() * 32;
    if bytes.len() != expected {
        return Err(DecodeError::BadLength(bytes.len()));
    }
    let mut values = Vec::with_capacity(types.len());
    for (index, kind) in types.iter().enumerate() {
        let mut word = [0u8; 32];
        word.copy_from_slice(&bytes[index * 32..(index + 1) * 32]);
        values.push(decode_word(*kind, word)?);
    }
    Ok(values)
}

fn decode_word(kind: StaticType, word: [u8; 32]) -> Result<Value, DecodeError> {
    match kind {
        StaticType::Uint256 => Ok(Value::Uint(U256::from_word(word))),
        StaticType::Address => {
            if word[..12].iter().any(|byte| *byte != 0) {
                return Err(DecodeError::AddressPadding);
            }
            let mut address = [0u8; 20];
            address.copy_from_slice(&word[12..]);
            Ok(Value::Address(address))
        }
        StaticType::Bool => {
            if word[..31].iter().any(|byte| *byte != 0) {
                return Err(DecodeError::BoolWord);
            }
            match word[31] {
                0 => Ok(Value::Bool(false)),
                1 => Ok(Value::Bool(true)),
                _ => Err(DecodeError::BoolWord),
            }
        }
        StaticType::Bytes32 => Ok(Value::FixedBytes(word)),
    }
}

fn decode_hex(input: &str) -> Result<Vec<u8>, DecodeError> {
    let body = input
        .strip_prefix("0x")
        .or_else(|| input.strip_prefix("0X"))
        .unwrap_or(input);
    if body.len() % 2 != 0 {
        return Err(DecodeError::InvalidHex);
    }
    let mut bytes = Vec::with_capacity(body.len() / 2);
    let chars = body.as_bytes();
    let mut index = 0;
    while index < chars.len() {
        let high = hex_value(chars[index]).ok_or(DecodeError::InvalidHex)?;
        let low = hex_value(chars[index + 1]).ok_or(DecodeError::InvalidHex)?;
        bytes.push((high << 4) | low);
        index += 2;
    }
    Ok(bytes)
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

pub fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 0x0f) as usize] as char);
    }
    out
}
