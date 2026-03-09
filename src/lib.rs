pub mod bar;
pub mod cached_fr;
pub mod comps;
pub mod config;

#[derive(Default, Debug, Clone, Copy)]
pub struct Argb {
    storage: [u8; 4],
}

impl Argb {
    pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self {
            storage: [b, g, r, a],
        }
    }

    pub fn write_to(&self, buffer: &mut [u8]) {
        buffer.copy_from_slice(&self.storage)
    }

    pub fn blend(alpha: u8, bg: Self, fg: Self) -> Self {
        Self {
            storage: [
                Self::blend_var(alpha as u32, bg.storage[0] as u32, fg.storage[0] as u32) as u8, // b
                Self::blend_var(alpha as u32, bg.storage[1] as u32, fg.storage[1] as u32) as u8, // g
                Self::blend_var(alpha as u32, bg.storage[2] as u32, fg.storage[2] as u32) as u8, // r
                255, // fully opaque result
            ],
        }
    }

    pub fn blend_var(alpha: u32, bg: u32, fg: u32) -> u32 {
        (alpha * fg + bg * (255 - alpha)) / 255
    }
}
