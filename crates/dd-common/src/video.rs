//! Image de sortie : 256 x 240, pixels 0x00RRGGBB.

pub const WIDTH: usize = 256;
pub const HEIGHT: usize = 240;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Framebuffer {
    pub pixels: Vec<u32>,
}

impl Framebuffer {
    pub fn new() -> Self {
        Self {
            pixels: vec![0; WIDTH * HEIGHT],
        }
    }
    pub fn row_mut(&mut self, y: usize) -> &mut [u32] {
        &mut self.pixels[y * WIDTH..(y + 1) * WIDTH]
    }
}

impl Default for Framebuffer {
    fn default() -> Self {
        Self::new()
    }
}
