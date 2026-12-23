use std::io::Write;

pub struct U32Bitmap {
    pub valid_bit_count: u32,
    pub data: Vec<u32>,
}

impl U32Bitmap {
    pub fn new(valid_bit_count: u32) -> Self {
        Self::filled(valid_bit_count, false)
    }

    pub fn filled(valid_bit_count: u32, value: bool) -> Self {
        let word_count = valid_bit_count.div_ceil(32) as usize;
        let mut data = vec![if value { u32::MAX } else { 0 }; word_count];

        let remainder = valid_bit_count % 32;
        if value && remainder != 0 {
            if let Some(last) = data.last_mut() {
                *last = (1u32 << remainder) - 1;
            }
        }

        Self {
            valid_bit_count,
            data,
        }
    }

    pub fn set(&mut self, index: u32) {
        assert!(index < self.valid_bit_count, "bitmap index out of bounds");
        let word = (index / 32) as usize;
        let bit = index % 32;
        self.data[word] |= 1u32 << bit;
    }

    pub fn clear(&mut self, index: u32) {
        assert!(index < self.valid_bit_count, "bitmap index out of bounds");
        let word = (index / 32) as usize;
        let bit = index % 32;
        self.data[word] &= !(1u32 << bit);
    }

    pub fn get(&self, index: u32) -> bool {
        assert!(index < self.valid_bit_count, "bitmap index out of bounds");
        let word = (index / 32) as usize;
        let bit = index % 32;
        (self.data[word] & (1u32 << bit)) != 0
    }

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

    #[test]
    fn new_prepopulates_zeroed_words() {
        let bitmap = U32Bitmap::new(33);
        assert_eq!(bitmap.valid_bit_count, 33);
        assert_eq!(bitmap.data, vec![0, 0]);
    }

    #[test]
    fn filled_true_masks_trailing_bits() {
        let bitmap = U32Bitmap::filled(35, true);
        assert_eq!(bitmap.valid_bit_count, 35);
        assert_eq!(bitmap.data, vec![u32::MAX, 0b111]);

        let aligned = U32Bitmap::filled(32, true);
        assert_eq!(aligned.data, vec![u32::MAX]);

        let empty = U32Bitmap::filled(0, true);
        assert!(empty.data.is_empty());
    }

    #[test]
    fn set_get_and_clear_bits() {
        let mut bitmap = U32Bitmap::new(65);
        assert!(!bitmap.get(0));
        assert!(!bitmap.get(32));
        assert!(!bitmap.get(64));

        bitmap.set(0);
        bitmap.set(32);
        bitmap.set(64);
        assert!(bitmap.get(0));
        assert!(bitmap.get(32));
        assert!(bitmap.get(64));

        bitmap.clear(32);
        assert!(!bitmap.get(32));
        assert!(bitmap.get(0));
        assert!(bitmap.get(64));
    }
}
