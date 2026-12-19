use std::{
    fs::File,
    io::{BufWriter, Write},
};

pub struct U32Bitmap {
    pub valid_bit_count: u32,
    pub data: Vec<u32>,
}

impl U32Bitmap {
    pub fn save(&self, f: &mut BufWriter<File>) -> Result<(), std::io::Error> {
        if self.data.len() != self.valid_bit_count.div_ceil(32) as usize {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "bitmap length does not match valid bit count",
            ));
        }

        f.write_all(
            &u32::try_from(self.data.len())
                .map_err(|_| {
                    std::io::Error::new(std::io::ErrorKind::InvalidInput, "length exceeds u32::MAX")
                })?
                .to_le_bytes(),
        )?;

        f.write_all(&[(self.valid_bit_count % 8) as u8])?;

        for u in &self.data {
            f.write_all(&u.to_le_bytes())?;
        }

        Ok(())
    }
}
