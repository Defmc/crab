use std::time::Instant;

use crate::{
    Argb,
    comps::{ASCII_RENDER, BarComp},
};

pub struct Benchmark {
    pub last_call: Instant,
    pub bg: Argb,
    pub fg: Argb,
}

impl Benchmark {
    pub fn new() -> Self {
        Self {
            last_call: Instant::now(),
            bg: Argb::new(0, 0, 0, 255),
            fg: Argb::new(255, 255, 255, 255),
        }
    }
}

impl BarComp for Benchmark {
    fn update(&mut self, buf: &mut [u8], buf_width: usize) {
        let now = Instant::now();
        let diff = (now - self.last_call).as_millis();
        let mut cursor_x = 0;
        let mut cursor_y = 0;
        ASCII_RENDER.write_n(
            diff,
            buf,
            buf_width,
            self.bg,
            self.fg,
            &mut cursor_x,
            &mut cursor_y,
        );
        ASCII_RENDER.write_str(
            "ms",
            buf,
            buf_width,
            self.bg,
            self.fg,
            &mut cursor_x,
            &mut cursor_y,
        );
    }
}
