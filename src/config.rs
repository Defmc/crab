use crate::Argb;

pub const LEFT_GAP: u32 = 16;
pub const RIGHT_GAP: u32 = 16;
pub const TOP_GAP: u32 = 16;
pub const BOTTOM_GAP: u32 = 0;
pub const DEFAULT_BACKGROUND: Argb = Argb::new(0x00, 0x00, 0x00, 0x00);

pub const FONT_SIZE: f32 = 16.0;

pub const FONTS: &[&[u8]] = &[
    include_bytes!("/usr/share/fonts/NerdFonts/ttf/JetBrainsMonoNLNerdFontMono-Regular.ttf"),
    include_bytes!("/usr/share/fonts/OTF/Font Awesome 6 Free-Regular-400.otf"),
];

pub const BAR_HEIGHT: u32 = 32 + BOTTOM_GAP + TOP_GAP;
