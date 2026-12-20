use std::io::Write;

pub struct U32Bitmap {
    pub valid_bit_count: u32,
    pub data: Vec<u32>,
}

impl U32Bitmap {
    pub fn save(&self, writer: &mut impl Write) -> Result<(), std::io::Error> {
        if self.data.len() != self.valid_bit_count.div_ceil(32) as usize {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "bitmap length does not match valid bit count",
            ));
        }

        writer.write_all(&self.valid_bit_count.to_le_bytes())?;

        for u in &self.data {
            writer.write_all(&u.to_le_bytes())?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_writes_valid_bit_count_and_words() {
        let bitmap = U32Bitmap {
            valid_bit_count: 33,
            data: vec![0xDEAD_BEEF, 0x0000_0001],
        };

        let mut buf = Vec::new();
        bitmap.save(&mut buf).unwrap();

        let mut expected = Vec::new();
        expected.extend_from_slice(&33u32.to_le_bytes());
        expected.extend_from_slice(&0xDEAD_BEEFu32.to_le_bytes());
        expected.extend_from_slice(&0x0000_0001u32.to_le_bytes());
        assert_eq!(buf, expected);
    }

    #[test]
    fn save_empty_bitmap() {
        let bitmap = U32Bitmap {
            valid_bit_count: 0,
            data: vec![],
        };

        let mut buf = Vec::new();
        bitmap.save(&mut buf).unwrap();

        assert_eq!(buf, 0u32.to_le_bytes());
    }

    #[test]
    fn save_rejects_mismatched_length() {
        let bitmap = U32Bitmap {
            valid_bit_count: 33,
            data: vec![0],
        };

        let mut buf = Vec::new();
        let err = bitmap.save(&mut buf).unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::InvalidInput);
    }
}
