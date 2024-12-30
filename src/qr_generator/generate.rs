use crate::{max_capacity, Level, Version};
use std::{fmt::Binary, ops::RangeBounds};

#[derive(Debug, PartialEq)]
enum EncodingType {
    Numeric,
    Alphanumeric,
    Byte,
    JapaneseKanji,
}

fn detect_encoding_type(message: &str) -> EncodingType {
    if message.chars().all(|c| c.is_ascii_digit()) {
        return EncodingType::Numeric;
    }

    const ALPHANUMERIC_SET: &str = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ $%*+-./:";
    if message.chars().all(|c| ALPHANUMERIC_SET.contains(c)) {
        return EncodingType::Alphanumeric;
    }

    // Fallback to Byte mode (supports all characters in ISO 8859-1)
    if message.is_ascii() {
        return EncodingType::Byte;
    }

    // Check for Kanji (Shift JIS encoding, optional)
    if message.chars().all(is_kanji) {
        return EncodingType::JapaneseKanji;
    }

    // If none of the above, default to Byte mode
    EncodingType::Byte
}

fn append_bits(buffer: &mut Vec<u8>, value: u32, bit_count: usize) {
    for i in (0..bit_count).rev() {
        let bit = (value >> i) & 1;
        buffer.push(bit as u8);
    }
}

fn bits_to_bytes(bit_buffer: &[u8]) -> Vec<u8> {
    let mut byte_buffer = Vec::new();
    let mut current_byte = 0u8;
    for (i, &bit) in bit_buffer.iter().enumerate() {
        current_byte = (current_byte << 1) | bit;
        if (i + 1) % 8 == 0 {
            byte_buffer.push(current_byte);
            current_byte = 0;
        }
    }

    if bit_buffer.len() % 8 != 0 {
        byte_buffer.push(current_byte << (8 - (bit_buffer.len() % 8)));
    }

    byte_buffer
}

/// TODO: Fix this XD
fn is_kanji(c: char) -> bool {
    let code = c as u32;
    (0x8140..=0x9FFC).contains(&code) || (0xE040..=0xEBBF).contains(&code)
}

pub struct GeneratePipeline2<'a> {
    message: &'a str,
    level: &'a Level,
    encoding: EncodingType,
    data: Vec<u8>,
}

impl<'a> GeneratePipeline2<'a> {
    pub fn new(message: &'a str, level: &'a Level) -> Self {
        let encoding = detect_encoding_type(message);
        Self {
            message,
            level,
            encoding,
            data: Vec::new(),
        }
    }

    /// Turns the original message into an array of bit sequences
    /// Format:
    /// - 1st 4 bits: type of encoding
    ///   - 0001: num
    ///   - 0010: alphanum
    ///   - 0100: byte
    ///   - 1000: Japanese kanji
    /// - 2nd 8 bits: content length (# of bit sequences)
    ///
    /// The number of data segments is determined by version and error correction level.
    /// All of them must be filled, so if message length is not sufficient, padding is added.
    ///
    /// The first element could be one of the following:
    /// - 0001: num
    /// - 0010: alphanum
    /// - 0100: byte
    /// - 1000: Japanese kanji
    pub fn encode(self) -> Self {
        match self.encoding {
            EncodingType::Numeric => self.encode_numeric(),
            EncodingType::Alphanumeric => self.encode_alphanumeric(),
            EncodingType::Byte => self.encode_byte(),
            EncodingType::JapaneseKanji => self.encode_japanese_kanji(),
        }
    }

    pub fn result(self) -> Vec<u8> {
        self.data
    }

    fn encode_numeric(mut self) -> Self {
        self
    }

    fn encode_alphanumeric(mut self) -> Self {
        self
    }

    fn encode_byte(mut self) -> Self {
        let max_capacity = max_capacity(&Version::Ver2, self.level);

        let mut bit_buffer = Vec::new();

        // Metadata
        append_bits(&mut bit_buffer, 0b0100, 4);
        append_bits(&mut bit_buffer, self.message.len() as u32, 8);

        // Message bits
        for &byte in self.message.as_bytes() {
            append_bits(&mut bit_buffer, byte as u32, 8);
        }

        // Bit padding, align to next byte boundary
        let bit_padding = (8 - (bit_buffer.len() % 8)) % 8;
        append_bits(&mut bit_buffer, 0, bit_padding);

        let mut byte_data = bits_to_bytes(&bit_buffer);

        // Byte padding for missing data slots
        let padding_bytes = [0xEC, 0x11];
        while byte_data.len() < max_capacity {
            byte_data.push(padding_bytes[byte_data.len() % 2]);
        }

        self.data = byte_data;
        self
    }

    fn encode_japanese_kanji(mut self) -> Self {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// QR code generator pipeline tests
    #[test]
    fn message_pipeline_correctly_encodes_message() {
        let msg = "messag.e@";
        let level = Level::L;
        let pipeline = GeneratePipeline2::new(msg, &level);

        let result = pipeline.encode().result();

        assert_eq!(
            result,
            [
                4, 10, 109, 101, 115, 115, 97, 103, 46, 101, 64, 0, 236, 17, 236, 17, 236, 17, 236,
                17, 236, 17, 236, 17, 236, 17, 236, 17, 236, 17, 236, 17
            ]
        );
    }

    /// Other tests
    #[test]
    fn message_detector_detects_encoding_type() {
        let msg1 = "12345";
        let msg2 = "HELLO WORLD";
        let msg3 = "user@example.com";
        //let msg4 = "漢字";

        assert_eq!(detect_encoding_type(msg1), EncodingType::Numeric);
        assert_eq!(detect_encoding_type(msg2), EncodingType::Alphanumeric);
        assert_eq!(detect_encoding_type(msg3), EncodingType::Byte);
        //assert_eq!(detect_encoding_type(msg4), EncodingType::JapaneseKanji);
    }
}
