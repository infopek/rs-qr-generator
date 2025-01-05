// Represents the content of a QR code.
#[derive(Debug)]
pub struct QRData {
    pub mode: [u8; 4],
    pub length: Vec<u8>,
    pub data: Vec<u8>,
    pub bit_padding: Vec<u8>,
    pub byte_padding: Vec<u8>,
    pub error_correction: Vec<u8>,
    pub remainder: Vec<u8>,
}

impl QRData {
    pub fn new() -> Self {
        Self {
            mode: [0, 0, 0, 0],
            length: Vec::new(),
            data: Vec::new(),
            bit_padding: Vec::new(),
            byte_padding: Vec::new(),
            error_correction: Vec::new(),
            remainder: Vec::new(),
        }
    }

    pub fn get_repr(&self) -> Vec<String> {
        let mut repr = Vec::new();

        repr.push(
            self.mode
                .iter()
                .map(|&bit| format!("{:b}", bit))
                .collect::<String>(),
        );

        let length_str = self
            .length
            .iter()
            .map(|&bit| format!("{}", bit))
            .collect::<String>();
        repr.push(length_str);

        for &byte in &self.data {
            repr.push(format!("{:08b}", byte));
        }

        for &byte in &self.bit_padding {
            repr.push(byte.to_string());
        }

        for &byte in &self.byte_padding {
            repr.push(format!("{:08b}", byte));
        }

        for &byte in &self.error_correction {
            repr.push(format!("{:08b}", byte));
        }

        repr.push(
            self.remainder
                .iter()
                .map(|&bit| format!("{:b}", bit))
                .collect::<String>(),
        );

        repr
    }
}

impl Default for QRData {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn filled_data_get_repr_correct_representation() {
        let qr_data = QRData {
            mode: [0, 0, 1, 0],
            length: vec![0, 0, 0, 0, 1, 0, 0, 1],
            data: vec![109, 101, 97, 64],
            bit_padding: vec![0, 0, 0, 0],
            byte_padding: vec![0xEC, 0x11, 0xEC, 0x11],
            error_correction: vec![85, 170, 240, 15],
            remainder: vec![0, 0, 0],
        };

        let repr = qr_data.get_repr();
        assert_eq!(
            repr,
            vec![
                "0010", "00001001", "01101101", "01100101", "01100001", "01000000", "0000",
                "11101100", "00010001", "11101100", "00010001", "01010101", "10101010", "11110000",
                "00001111", "000"
            ]
        );
    }
}
