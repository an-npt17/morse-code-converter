use chinese_telegraph::Table;
use chinese_telegraph::to_telegraph_string;
use ripmors::encode_string;

pub struct MorseConverter {}

impl MorseConverter {
    pub fn morse_converter(&self, text: &str) -> String {
        text.chars()
            .filter_map(|ch| {
                let char_str = ch.to_string();
                // Convert character to 4-digit telegraph code, e.g. "6638"
                let code = to_telegraph_string(&char_str, Table::Both)?;
                // Encode that 4-digit string as Morse
                let morse = encode_string(&code);
                Some(morse)
            })
            // Separate each character's Morse block with " / "
            .collect::<Vec<_>>()
            .join("    ")
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use ripmors::encode_string;

    #[test]
    fn test_morse_converter_with_katakana() {
        let converter = MorseConverter {};
        let input = "hello\nhi"; // already Katakana
        let output = converter.morse_converter(input);

        // The result should not be empty
        assert!(!output.is_empty(), "Morse code should not be empty");

        // Ensure encode_string does something meaningful
        assert_eq!(output, encode_string(&input.to_string()));
    }
}
