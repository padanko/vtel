use std::collections::HashMap;

pub struct UrlEncode;

fn hex_char_to_num(hex_char: char) -> u8 {
    match hex_char {
        '0' => 0,
        '1' => 1,
        '2' => 2,
        '3' => 3,
        '4' => 4,
        '5' => 5,
        '6' => 6,
        '7' => 7,
        '8' => 8,
        '9' => 9,
        'A' => 10,
        'B' => 11,
        'C' => 12,
        'D' => 13,
        'E' => 14,
        'F' => 15,
        _ => 0 
    }
}

impl UrlEncode {
    pub fn decode(encoded: &str) -> HashMap<String, String> {
        let mut result = HashMap::new();

        for row in encoded.split("&") {
            let columns = row.splitn(2, "=")
                .map(|column| column.to_string())
                .collect::<Vec<String>>();

            if let (Some(key), Some(val)) = (columns.get(0), columns.get(1)) {
                let mut is_encoded = false;
                let mut is_encoded_top = false;
                let mut temporary_byte: u8 = 0;
                let mut bytes: Vec<u8> = Vec::new();

                for char in val.chars() {
                    if is_encoded {
                        if is_encoded_top {
                            let byte = hex_char_to_num(char);
                            temporary_byte = byte << 4;
                            is_encoded_top = false;
                        } else {
                            let byte = hex_char_to_num(char);
                            temporary_byte = temporary_byte | byte;

                            bytes.push(temporary_byte);

                            is_encoded = false;
                        }
                    } else {
                        if char == '%' {
                            is_encoded = true;
                            is_encoded_top = true;
                        } else {
                            bytes.append(&mut char.to_string().into_bytes());
                        }
                    }
                }

                result.insert(key.to_string(), String::from_utf8_lossy(&bytes).to_string());
            }
        }

        result
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn decode_check() {
        let result = UrlEncode::decode("test=%E3%81%82&foo=a%E8%83%A4b");
        assert_eq!(result.get("test").unwrap(), "あ");
        assert_eq!(result.get("foo").unwrap(), "a胤b");
    }
}