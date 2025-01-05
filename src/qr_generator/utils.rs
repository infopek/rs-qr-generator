#[derive(Debug, Clone)]
pub enum Version {
    Ver1,
    Ver2,
    Ver3,
    Ver4,
    Ver10,
    Ver25,
    Ver40,
}

#[derive(Debug, PartialEq)]
pub enum EncodingType {
    Numeric,
    Alphanumeric,
    Byte,
    JapaneseKanji,
}

/// Represents the error correction level
pub enum Level {
    L,
    M,
    Q,
    H,
}

pub struct QRParams {
    pub version: Version,
    pub encoding: EncodingType,
    pub level: Level,
}

pub fn get_qr_params(message: &str, level: &str) -> QRParams {
    let level = match level {
        "L" => Level::L,
        "M" => Level::M,
        "Q" => Level::Q,
        "H" => Level::H,
        _ => {
            panic!("Should have been caught by arg parser");
        }
    };
    let version = detect_version(message, &level);
    let encoding = detect_encoding_type(message);

    QRParams {
        version,
        encoding,
        level,
    }
}

fn detect_version(message: &str, level: &Level) -> Version {
    const VERSION_PROGRESSION: [Version; 1] = [Version::Ver2];
    for version in VERSION_PROGRESSION.iter() {
        if message.len() <= max_bits(version, level) {
            return version.clone();
        }
    }

    panic!("Message too large to fit in implemented versions");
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

/// TODO: Fix this XD
fn is_kanji(c: char) -> bool {
    let code = c as u32;
    (0x8140..=0x9FFC).contains(&code) || (0xE040..=0xEBBF).contains(&code)
}

pub fn max_bits(version: &Version, level: &Level) -> usize {
    const CAPACITIES: [usize; 4] = [272, 224, 176, 128];
    let level_idx = match level {
        Level::L => 0,
        Level::M => 1,
        Level::Q => 2,
        Level::H => 3,
    };

    CAPACITIES[level_idx]
}

pub fn length_num_bits(params: &QRParams) -> usize {
    let lengths = [10, 9, 8, 8, 12, 11, 16, 10, 14, 13, 16, 12];
    let version_idx = match params.version {
        Version::Ver2 => 0,
        _ => panic!("Not implemented"),
    };
    let encoding_idx = match params.encoding {
        EncodingType::Byte => 2,
        _ => panic!("Not implemented"),
    };

    lengths[version_idx * 4 + encoding_idx]
}

pub fn get_num_data(version: &Version, level: &Level) -> usize {
    let data_bytes = [19, 16, 13, 9, 34, 28, 22, 16];
    let version_idx = match version {
        Version::Ver2 => 1,
        _ => panic!("Not implemented"),
    };
    let level_idx = match level {
        Level::L => 0,
        Level::M => 1,
        Level::Q => 2,
        Level::H => 3,
    };

    data_bytes[version_idx * 4 + level_idx]
}

pub fn get_num_ecc(version: &Version, level: &Level) -> usize {
    let eccs = [7, 10, 13, 17, 10, 16, 22, 28];
    let version_idx = match version {
        Version::Ver2 => 1,
        _ => panic!("Not implemented"),
    };
    let level_idx = match level {
        Level::L => 0,
        Level::M => 1,
        Level::Q => 2,
        Level::H => 3,
    };

    eccs[version_idx * 4 + level_idx]
}

pub fn get_remainder_bits(version: &Version) -> usize {
    match version {
        Version::Ver1 => 1,
        Version::Ver2 | Version::Ver3 | Version::Ver4 => 7,
        _ => panic!("Unsupported agane"),
    }
}

pub fn get_ec_integer(level: &Level) -> u8 {
    match level {
        Level::L => 1,
        Level::M => 0,
        Level::Q => 3,
        Level::H => 2,
    }
}

pub fn get_mask_fn(mask_number: u8) -> Box<dyn Fn(usize, usize) -> bool> {
    match mask_number {
        0 => Box::new(|row, col| (row + col) % 2 == 0),
        1 => Box::new(|row, _col| row % 2 == 0),
        2 => Box::new(|_row, col| col % 3 == 0),
        3 => Box::new(|row, col| (row + col) % 3 == 0),
        4 => Box::new(|row, col| ((row / 2) + (col / 3)) % 2 == 0),
        5 => Box::new(|row, col| ((row * col) % 2) + ((row * col) % 3) == 0),
        6 => Box::new(|row, col| (((row * col) % 2) + ((row * col) % 3)) % 2 == 0),
        7 => Box::new(|row, col| (((row + col) % 2) + ((row * col) % 3)) % 2 == 0),
        _ => panic!("Invalid mask number: {}", mask_number),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Other tests
    #[test]
    fn message_detector_detects_encoding_type() {
        let msg1 = String::from("12345");
        let msg2 = String::from("HELLO WORLD");
        let msg3 = String::from("user@example.com");
        let msg4 = String::from("漢字");

        let enc1 = detect_encoding_type(&msg1);
        let enc2 = detect_encoding_type(&msg2);
        let enc3 = detect_encoding_type(&msg3);
        let enc4 = detect_encoding_type(&msg4);

        assert_eq!(enc1, EncodingType::Numeric);
        assert_eq!(enc2, EncodingType::Alphanumeric);
        assert_eq!(enc3, EncodingType::Byte);
        assert_eq!(enc4, EncodingType::JapaneseKanji);
    }
}
