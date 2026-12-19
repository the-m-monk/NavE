use std::{fs::File, io::BufWriter};

pub struct U32Bitmap {
    pub valid_bit_count: u32,
    pub data: Vec<u32>,
}

impl U32Bitmap {
    pub fn save(&self, f: &BufWriter<File>) -> Result<(), std::io::Error> {
        //save vec len
        //save u8 of valid_bit_count % (vec.len * 8) (note: is this math right?)
        //save vec data
        Ok(())
    }
}
