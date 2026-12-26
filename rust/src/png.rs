//! From a number to a PNG file.
use crate::draw::{cell_at, GRID};
use crate::{rgb, Peek};
use alloc::vec::Vec;

impl Peek {
    /// The picture as a PNG file, `size` pixels wide and high. A size of 0 gives no bytes.
    ///
    /// Set a limit if the size comes from a request.
    pub fn png(self, size: u32) -> Vec<u8> {
        let mut out = Vec::new();
        if size == 0 {
            return out;
        }
        let (colours, cells) = self.draw();
        let palette: Vec<u8> = colours.iter().flat_map(|&c| rgb(c)).collect();
        // At most 16 colours, so two pixels fit in each byte.
        let mut data = Vec::with_capacity((size as usize).div_ceil(2) * size as usize);
        for y in 0..size {
            let row = cell_at(y, size) * GRID;
            let at = |x| {
                if x < size {
                    cells[row + cell_at(x, size)]
                } else {
                    0
                }
            };
            data.extend((0..size).step_by(2).map(|x| at(x) << 4 | at(x + 1)));
        }
        let mut encoder = png::Encoder::new(&mut out, size, size);
        encoder.set_color(png::ColorType::Indexed);
        encoder.set_depth(png::BitDepth::Four);
        encoder.set_palette(palette);
        encoder
            .write_header()
            .and_then(|mut writer| writer.write_image_data(&data))
            .expect("a valid image written to memory cannot fail");
        out
    }
}
