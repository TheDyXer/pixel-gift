//! The drawing kit: a 128x128 frame, sprites, text, room light and the GIF writer. The picture itself is in main.rs.
use color_quant::NeuQuant;
use std::{error::Error, fs::File};

pub const W: i32 = 128;
pub const H: i32 = 128;
pub type Rgb = [u8; 3];
pub const BAYER: [[i32; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];

/// Letters with a mark: which letters, the plain letters under them, and the two pixel rows of the mark.
const MARKS: [(&str, &str, [u8; 2]); 7] = [
    ("ÁÉÍÓÚÝĆŃŚŹ", "AEIOUYCNSZ", [0b00010, 0b00100]),
    ("ÄËÏÖÜ", "AEIOU", [0, 0b01010]),
    ("ŐŰ", "OU", [0b00101, 0b01010]),
    ("ÀÈÌÒÙ", "AEIOU", [0b01000, 0b00100]),
    ("ÂÊÎÔÛ", "AEIOU", [0b00100, 0b01010]),
    ("ČĎĚŇŘŠŤŽ", "CDENRSTZ", [0b01010, 0b00100]),
    ("ÃÑÕ", "ANO", [0b01101, 0b10110]),
];

pub struct Frame {
    pub px: Vec<Rgb>,
    /// Pixels that make their own light: light() leaves them alone.
    pub glow: Vec<bool>,
}

pub struct Lamp {
    pub at: (f32, f32),
    pub reach: f32,
    pub power: f32,
    pub tint: [f32; 3],
}

impl Frame {
    pub fn new() -> Self {
        let n = (W * H) as usize;
        Frame { px: vec![[0; 3]; n], glow: vec![false; n] }
    }

    pub fn set(&mut self, x: i32, y: i32, c: Rgb, glow: bool) {
        if (0..W).contains(&x) && (0..H).contains(&y) {
            let i = (y * W + x) as usize;
            self.px[i] = c;
            self.glow[i] = glow;
        }
    }

    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgb) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.set(xx, yy, c, false);
            }
        }
    }

    /// Each row is a string, each letter a color; letters that color() turns into None stay see-through.
    pub fn sprite(&mut self, x: i32, y: i32, rows: &[&str], color: impl Fn(char) -> Option<Rgb>, glow: bool) {
        for (r, row) in rows.iter().enumerate() {
            for (c, ch) in row.chars().enumerate() {
                if let Some(rgb) = color(ch) {
                    self.set(x + c as i32, y + r as i32, rgb, glow);
                }
            }
        }
    }

    /// 6 pixels per letter, 7 tall, marks 2 to 3 pixels above: 21 letters fill the width.
    pub fn text(&mut self, x: i32, y: i32, text: &str, c: Rgb, glow: bool) {
        for (j, ch) in text.chars().enumerate() {
            let left = x + 6 * j as i32;
            let (columns, mark) = glyph(ch.to_uppercase().next().unwrap_or(ch));
            for (dx, column) in (0..).zip(columns) {
                for dy in (0..7).filter(|dy| column >> dy & 1 == 1) {
                    self.set(left + dx, y + dy, c, glow);
                }
            }
            for (dy, row) in (0..).zip(mark) {
                for dx in (0..5).filter(|dx| row >> (4 - dx) & 1 == 1) {
                    self.set(left + dx, y - 3 + dy, c, glow);
                }
            }
        }
    }

    /// Call this last. ambient is the light in a dark room, tint is the color of each lamp.
    pub fn light(&mut self, ambient: [f32; 3], lamps: &[Lamp]) {
        for y in 0..H {
            for x in 0..W {
                let i = (y * W + x) as usize;
                if self.glow[i] {
                    continue;
                }
                let dither = (BAYER[(y & 3) as usize][(x & 3) as usize] as f32 + 0.5) / 16.0;
                let mut sum = ambient;
                for lamp in lamps {
                    let d = (x as f32 - lamp.at.0).hypot(y as f32 - lamp.at.1);
                    let v = ((1.0 - d / lamp.reach).max(0.0) * lamp.power * 6.0 + dither).floor() / 6.0;
                    for (s, tint) in sum.iter_mut().zip(lamp.tint) {
                        *s += v * tint;
                    }
                }
                for (p, s) in self.px[i].iter_mut().zip(sum) {
                    *p = (*p as f32 * s.min(1.2)).min(255.0) as u8;
                }
            }
        }
    }
}

/// The same two numbers always give the same value from 0 to 1, so every run draws the same picture.
pub fn noise(a: i32, b: i32) -> f32 {
    let mut n = (a.wrapping_mul(374_761_393) ^ b.wrapping_mul(668_265_263)) as u32;
    n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    ((n ^ (n >> 16)) % 1000) as f32 / 1000.0
}

/// Five columns, lowest bit on top, and the mark above the letter.
fn glyph(ch: char) -> ([u8; 5], [u8; 2]) {
    for (marked, plain, mark) in MARKS {
        if let Some(base) = marked.chars().zip(plain.chars()).find_map(|(m, p)| (m == ch).then_some(p)) {
            return (glyph(base).0, mark);
        }
    }
    let columns = match ch {
        ' ' => [0; 5],
        'A' => [0x7E, 0x11, 0x11, 0x11, 0x7E],
        'B' => [0x7F, 0x49, 0x49, 0x49, 0x36],
        'C' => [0x3E, 0x41, 0x41, 0x41, 0x22],
        'D' => [0x7F, 0x41, 0x41, 0x41, 0x3E],
        'E' => [0x7F, 0x49, 0x49, 0x49, 0x41],
        'F' => [0x7F, 0x09, 0x09, 0x09, 0x01],
        'G' => [0x3E, 0x41, 0x49, 0x49, 0x3A],
        'H' => [0x7F, 0x08, 0x08, 0x08, 0x7F],
        'I' => [0x00, 0x41, 0x7F, 0x41, 0x00],
        'J' => [0x20, 0x40, 0x41, 0x3F, 0x01],
        'K' => [0x7F, 0x08, 0x14, 0x22, 0x41],
        'L' => [0x7F, 0x40, 0x40, 0x40, 0x40],
        'M' => [0x7F, 0x02, 0x0C, 0x02, 0x7F],
        'N' => [0x7F, 0x04, 0x08, 0x10, 0x7F],
        'O' => [0x3E, 0x41, 0x41, 0x41, 0x3E],
        'P' => [0x7F, 0x09, 0x09, 0x09, 0x06],
        'Q' => [0x3E, 0x41, 0x51, 0x21, 0x5E],
        'R' => [0x7F, 0x09, 0x19, 0x29, 0x46],
        'S' => [0x46, 0x49, 0x49, 0x49, 0x31],
        'T' => [0x01, 0x01, 0x7F, 0x01, 0x01],
        'U' => [0x3F, 0x40, 0x40, 0x40, 0x3F],
        'V' => [0x1F, 0x20, 0x40, 0x20, 0x1F],
        'W' => [0x3F, 0x40, 0x38, 0x40, 0x3F],
        'X' => [0x63, 0x14, 0x08, 0x14, 0x63],
        'Y' => [0x07, 0x08, 0x70, 0x08, 0x07],
        'Z' => [0x61, 0x51, 0x49, 0x45, 0x43],
        '0' => [0x3E, 0x51, 0x49, 0x45, 0x3E],
        '1' => [0x00, 0x42, 0x7F, 0x40, 0x00],
        '2' => [0x42, 0x61, 0x51, 0x49, 0x46],
        '3' => [0x21, 0x41, 0x45, 0x4B, 0x31],
        '4' => [0x18, 0x14, 0x12, 0x7F, 0x10],
        '5' => [0x27, 0x45, 0x45, 0x45, 0x39],
        '6' => [0x3C, 0x4A, 0x49, 0x49, 0x30],
        '7' => [0x01, 0x71, 0x09, 0x05, 0x03],
        '8' => [0x36, 0x49, 0x49, 0x49, 0x36],
        '9' => [0x06, 0x49, 0x49, 0x29, 0x1E],
        '!' => [0x00, 0x00, 0x5F, 0x00, 0x00],
        '?' => [0x02, 0x01, 0x51, 0x09, 0x06],
        '.' => [0x00, 0x60, 0x60, 0x00, 0x00],
        ',' => [0x00, 0x50, 0x30, 0x00, 0x00],
        ':' => [0x00, 0x36, 0x36, 0x00, 0x00],
        '-' => [0x08; 5],
        '_' => [0x40; 5],
        '+' => [0x08, 0x08, 0x3E, 0x08, 0x08],
        '/' => [0x20, 0x10, 0x08, 0x04, 0x02],
        '\'' => [0x00, 0x05, 0x03, 0x00, 0x00],
        '&' => [0x36, 0x49, 0x55, 0x22, 0x50],
        _ => panic!("no pixel letter for {ch:?}: add it to glyph() in engine.rs"),
    };
    (columns, [0; 2])
}

/// 12.5 frames a second, looping forever. Only pixels that changed are stored, which keeps the file small.
pub fn save_gif(path: &str, frames: &[Frame]) -> Result<(), Box<dyn Error>> {
    let rgba = |p: &Rgb| [p[0], p[1], p[2], 255];
    let sample: Vec<u8> = frames.iter().step_by(3).flat_map(|f| f.px.iter().flat_map(rgba)).collect();
    let colors = NeuQuant::new(3, 255, &sample);
    let mut palette = colors.color_map_rgb();
    palette.resize(256 * 3, 0);
    let mut out = gif::Encoder::new(File::create(path)?, W as u16, H as u16, &palette)?;
    out.set_repeat(gif::Repeat::Infinite)?;
    let mut last: Option<&Frame> = None;
    for f in frames {
        let same = |i: usize| last.is_some_and(|l| l.px[i] == f.px[i]);
        let buffer: Vec<u8> =
            f.px.iter().enumerate().map(|(i, p)| if same(i) { 255 } else { colors.index_of(&rgba(p)) as u8 }).collect();
        out.write_frame(&gif::Frame {
            width: W as u16,
            height: H as u16,
            delay: 8,
            transparent: Some(255),
            dispose: gif::DisposalMethod::Keep,
            buffer: buffer.into(),
            ..Default::default()
        })?;
        last = Some(f);
    }
    Ok(())
}

/// Six frames at 4x in one still picture, to look at while drawing.
pub fn save_sheet(path: &str, frames: &[&Frame; 6]) -> Result<(), Box<dyn Error>> {
    let (w, h) = (W as usize * 4, H as usize * 4);
    let mut rgb = Vec::with_capacity(w * 3 * h * 2 * 3);
    for y in 0..h * 2 {
        for x in 0..w * 3 {
            let f = frames[y / h * 3 + x / w];
            rgb.extend(f.px[(y % h / 4) * W as usize + x % w / 4]);
        }
    }
    let still = gif::Frame::from_rgb_speed((w * 3) as u16, (h * 2) as u16, &rgb, 10);
    gif::Encoder::new(File::create(path)?, still.width, still.height, &[])?.write_frame(&still)?;
    Ok(())
}
