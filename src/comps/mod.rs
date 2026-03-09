use std::sync::LazyLock;

use fontdue::{Font, FontSettings};

pub mod benchmark;

use crate::{
    cached_fr::{CachedFontRender, FontStack},
    config,
};

pub static FONT_STACK: LazyLock<FontStack> = LazyLock::new(|| {
    FontStack::new(
        config::FONTS
            .iter()
            .map(|&f| Font::from_bytes(f, FontSettings::default()).unwrap())
            .collect(),
    )
});

pub static ASCII_RENDER: LazyLock<CachedFontRender> =
    LazyLock::new(|| CachedFontRender::new(&*FONT_STACK, config::FONT_SIZE, '0', 'z'));

pub trait BarComp {
    fn update(&mut self, buf: &mut [u8], buf_width: usize);
}
