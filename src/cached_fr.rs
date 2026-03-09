use fontdue::{Font, Metrics};

use crate::Argb;

pub struct FontStack {
    pub fonts: Vec<Font>,
}

impl FontStack {
    pub fn new(fonts: Vec<Font>) -> Self {
        Self { fonts }
    }

    pub fn rasterize(&self, c: char, size: f32) -> Option<(Metrics, Vec<u8>)> {
        for font in self.fonts.iter() {
            if font.lookup_glyph_index(c) == 0 {
                continue;
            }
            return Some(font.rasterize(c, size));
        }
        None
    }
}

pub struct CachedFontRender {
    pub font_size: f32,
    pub range: (char, char),
    pub cached_range: Vec<(Metrics, Vec<u8>)>,
}

impl<'a> CachedFontRender {
    pub fn new(fonts: &FontStack, font_size: f32, start: char, end: char) -> Self {
        let mut cached_range = Vec::with_capacity(end as usize - start as usize + 1);
        for c in start..=end {
            cached_range.push(fonts.rasterize(c, font_size).unwrap());
        }
        Self {
            font_size,
            range: (start, end),
            cached_range,
        }
    }

    pub fn get(&self, c: char) -> &(Metrics, Vec<u8>) {
        &self.cached_range[c as usize - self.range.0 as usize]
    }

    pub fn write_str(
        &self,
        text: &str,
        buf: &mut [u8],
        buf_width: usize,
        bg: Argb,
        fg: Argb,
        cursor_x: &mut usize,
        cursor_y: &mut usize,
    ) {
        for c in text.chars() {
            self.write_c(c, buf, buf_width, bg, fg, cursor_x, cursor_y);
        }
    }

    pub fn write_c(
        &self,
        c: char,
        buf: &mut [u8],
        buf_width: usize,
        bg: Argb,
        fg: Argb,
        cursor_x: &mut usize,
        cursor_y: &mut usize,
    ) {
        let (metrics, bitmap) = self.get(c);
        for row in 0..metrics.height {
            let y = *cursor_y as isize
                + (self.font_size as isize + row as isize
                    - metrics.ymin as isize
                    - metrics.height as isize);
            if y < 0 {
                continue;
            }
            let y = y as usize;
            for col in 0..metrics.width {
                let x = *cursor_x + col + metrics.xmin as usize;
                let coverage = bitmap[row * metrics.width + col];
                let pixel_idx = (y * buf_width + x) * 4;
                if pixel_idx + 4 > buf.len() {
                    eprintln!("can't render font outside the buffer");
                    continue;
                }
                let blended = Argb::blend(coverage, bg, fg);
                blended.write_to(&mut buf[pixel_idx..pixel_idx + 4]);
            }
        }
        *cursor_x += metrics.advance_width.round() as usize;
    }

    pub fn write_n(
        &self,
        n: u128,
        buf: &mut [u8],
        buf_width: usize,
        bg: Argb,
        fg: Argb,
        cursor_x: &mut usize,
        cursor_y: &mut usize,
    ) {
        if n == 0 {
            self.write_c('0', buf, buf_width, bg, fg, cursor_x, cursor_y);
            return;
        }
        let mut divisor = 10;
        while divisor * 10 <= n {
            divisor *= 10;
        }

        while divisor > 0 {
            let digit = (n / divisor) % 10;
            self.write_c(
                (b'0' + digit as u8) as char,
                buf,
                buf_width,
                bg,
                fg,
                cursor_x,
                cursor_y,
            );
            divisor /= 10;
        }
    }
}
