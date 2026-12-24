//! The picture: a living room on Christmas Eve. Change what is in it, then run "cargo run" and look at sheet.gif.
mod engine;
use engine::{BAYER, Frame, H, Lamp, Rgb, W, noise, save_gif, save_sheet};

const HEADLINE: &str = "MERRY CHRISTMAS";
const TAG: &str = "TO YOU FROM CLAUDE";
/// The story: power on, lights one by one, star, headline, sleigh, tag, then the power goes out and it starts again.
const FRAMES: i32 = 140;
const ON: i32 = 6;
const OFF: i32 = 132;
/// The six moments that sheet.gif shows.
const SHEET: [usize; 6] = [3, 30, 58, 86, 120, 136];

/// Make the number of lights mean something: one for each thing they finished, won or survived.
const BULBS: [(i32, i32); 21] = [
    (95, 34),
    (91, 41),
    (99, 42),
    (103, 49),
    (96, 50),
    (89, 49),
    (84, 57),
    (92, 58),
    (100, 58),
    (107, 57),
    (108, 74),
    (99, 75),
    (91, 75),
    (83, 74),
    (80, 82),
    (91, 83),
    (102, 83),
    (112, 82),
    (107, 89),
    (96, 90),
    (85, 89),
];
const BULB_COLORS: [Rgb; 5] = [[255, 84, 84], [255, 209, 92], [92, 214, 255], [255, 140, 220], [150, 255, 130]];
/// Tree tiers: top y, bottom y, half width at the top, half width at the bottom.
const TIERS: [(i32, i32, i32, i32); 3] = [(27, 45, 1, 12), (40, 66, 6, 18), (60, 92, 10, 24)];
const TREE_X: i32 = 96;

const STAR: &[&str] = &[
    "....o....",
    ".o..o..o.",
    "..o.o.o..",
    "...ooo...",
    "ooooooooo",
    "...ooo...",
    "..o.o.o..",
    ".o..o..o.",
    "....o....",
];
const CAT: &[&str] = &[
    "............o..o.",
    "............oooo.",
    "....ooooo..oeooeo",
    "..ooOooOooooownwo",
    ".oooOooOoooowwww.",
    ".ooooOooOooooooo.",
    "oo.oooooooooooooo",
    ".ooooooooooww.www",
];
const SLEIGH: &[&str] = &[
    "...................h.h..",
    "...................hh...",
    "..ry..............bbbbn.",
    "r.yrr.r.yyyybbbbbbbb....",
    "rrrrrrr.....bbbbbbb.....",
    ".rrrrr......b.b..b.b....",
    "yyyyyyy.................",
];

fn in_window(x: i32, y: i32) -> bool {
    (10..57).contains(&x) && (24..61).contains(&y)
}

/// Like Frame::sprite, but only the part you can see through the window.
fn outside(f: &mut Frame, x: i32, y: i32, rows: &[&str], color: impl Fn(char) -> Option<Rgb>) {
    for (r, row) in rows.iter().enumerate() {
        for (c, ch) in row.chars().enumerate() {
            let (px, py) = (x + c as i32, y + r as i32);
            if let Some(rgb) = color(ch)
                && in_window(px, py)
            {
                f.set(px, py, rgb, true);
            }
        }
    }
}

fn tree_half(y: i32) -> Option<i32> {
    TIERS.iter().filter(|t| (t.0..t.1).contains(&y)).map(|t| t.2 + (y - t.0) * (t.3 - t.2) / (t.1 - t.0)).max()
}

fn has_power(t: i32) -> bool {
    (ON..OFF).contains(&t)
}

fn bulb_on(i: usize, t: i32) -> bool {
    has_power(t) && t >= 14 + 2 * i as i32
}

fn room(f: &mut Frame) {
    for y in 0..H {
        for x in 0..W {
            let c = if y < 90 {
                if (x + 4) % 16 == 0 { [52, 92, 98] } else { [60, 104, 108] }
            } else if y < 93 {
                [214, 200, 170]
            } else if (y - 93) % 7 == 0 || (x + (y - 93) / 7 * 29) % 48 == 0 {
                [104, 66, 44]
            } else {
                [142, 92, 58]
            };
            f.set(x, y, c, false);
        }
    }
    for y in 97..119 {
        for x in 0..84 {
            let d = ((x - 40) as f32 / 38.0).powi(2) + ((y - 108) as f32 / 9.5).powi(2);
            if d < 1.0 {
                f.set(x, y, if (0.62..0.8).contains(&d) { [236, 206, 150] } else { [168, 44, 58] }, false);
            }
        }
    }
}

fn window(f: &mut Frame, t: i32) {
    f.rect(8, 22, 51, 41, [226, 214, 188]);
    for y in 24..61 {
        for x in 10..57 {
            let k = (y - 24 + BAYER[(y & 3) as usize][(x & 3) as usize] / 3) / 9;
            let c = [[26, 32, 84], [34, 44, 104], [46, 60, 126], [64, 80, 148], [84, 100, 168]][k.clamp(0, 4) as usize];
            f.set(x, y, c, true);
            if noise(x, y) > 0.988 && y < 44 {
                f.set(x, y, [200, 210, 255], true);
            }
            let (dx, dy) = (x - 47, y - 32);
            if dx * dx + dy * dy <= 30 {
                f.set(x, y, if noise(x / 2, y / 2) > 0.8 { [222, 212, 176] } else { [250, 242, 212] }, true);
            }
            let hill = 55.0 + 2.6 * (x as f32 * 0.21).sin();
            if y as f32 > hill {
                f.set(x, y, if y as f32 > hill + 1.0 { [150, 172, 220] } else { [214, 226, 250] }, true);
            }
        }
    }
    for x in [16, 25, 39] {
        f.rect(x, 53, 5, 4, [58, 44, 62]);
        f.rect(x - 1, 52, 7, 1, [236, 242, 255]);
        for (px, py) in
            (x - 1..x + 6).map(|px| (px, 52)).chain((53..57).flat_map(|py| (x..x + 5).map(move |px| (px, py))))
        {
            let c = f.px[(py * W + px) as usize];
            f.set(px, py, c, true);
        }
        f.set(x + 1, 54, [255, 214, 110], true);
        f.set(x + 3, 54, [255, 214, 110], true);
    }
    // The surprise guest: swap this sprite for something only they will recognize.
    if t >= 62 {
        let x = 10 + (t - 62) * 3 / 2 - 24;
        let y = 34 + (2.5 * (t as f32 * 0.16).sin()).round() as i32;
        outside(f, x, y, SLEIGH, |c| match c {
            'r' => Some([214, 44, 52]),
            'y' => Some([246, 200, 90]),
            'b' => Some([150, 98, 62]),
            'h' => Some([96, 62, 42]),
            'n' => Some([255, 84, 84]),
            _ => None,
        });
    }
    for i in 0..34 {
        let laps = 2 + i % 2;
        let y = 24 + (noise(i, 7) * 37.0 + (t * laps * 37) as f32 / FRAMES as f32) as i32 % 37;
        let sway = (std::f32::consts::TAU * (t * laps) as f32 / FRAMES as f32 + i as f32).sin() * 1.5;
        outside(f, 10 + ((noise(i, 3) * 47.0 + sway) as i32).rem_euclid(47), y, &["W"], |_| Some([244, 248, 255]));
    }
    f.rect(33, 24, 1, 37, [226, 214, 188]);
    f.rect(10, 42, 47, 1, [226, 214, 188]);
    f.rect(6, 63, 55, 2, [240, 230, 206]);
}

/// A PC that burns like a fireplace.
fn fireplace_pc(f: &mut Frame, t: i32, heat: f32) {
    f.rect(9, 67, 30, 31, [40, 42, 52]);
    f.rect(11, 69, 26, 25, [22, 26, 34]);
    for (i, x) in [28, 30, 32, 34].into_iter().enumerate() {
        let c = BULB_COLORS[(i + (t / 5) as usize) % 5];
        for y in 70..74 {
            f.set(x, y, if heat > 0.0 { c } else { [50, 54, 64] }, heat > 0.0);
        }
    }
    if heat > 0.0 {
        for x in 12..36 {
            let edge = 1.0 - ((x - 24) as f32 / 14.0).powi(2);
            let tall = ((2.0 + 8.0 * noise(x / 2, t / 2)) * heat * edge) as i32;
            for k in 0..tall {
                let c = if k * 3 < tall {
                    [255, 236, 140]
                } else if k * 3 < tall * 2 {
                    [255, 160, 48]
                } else {
                    [226, 78, 34]
                };
                f.set(x, 79 - k, c, true);
            }
        }
    }
    f.rect(11, 80, 26, 13, [58, 62, 74]);
    for cx in [18, 30] {
        for dy in -5..=5 {
            for dx in -5i32..=5 {
                let r2 = dx * dx + dy * dy;
                if r2 > 28 {
                    continue;
                }
                let turn = (dy as f32).atan2(dx as f32) / std::f32::consts::TAU
                    + if heat > 0.0 { t as f32 * 0.13 } else { 0.0 };
                let blade = (turn * 5.0).rem_euclid(1.0) < 0.55;
                let c = match (r2 <= 2, heat > 0.0, blade) {
                    (true, ..) => [30, 32, 40],
                    (_, true, true) => [255, 150, 60],
                    (_, true, false) => [150, 58, 28],
                    (_, false, true) => [84, 88, 102],
                    (_, false, false) => [34, 36, 46],
                };
                f.set(cx + dx, 86 + dy, c, heat > 0.0 && r2 > 2);
            }
        }
    }
    f.rect(11, 98, 4, 1, [20, 20, 26]);
    f.rect(33, 98, 4, 1, [20, 20, 26]);
}

fn tree(f: &mut Frame, t: i32) {
    f.rect(94, 92, 5, 7, [96, 60, 40]);
    for y in 27..92 {
        let half = tree_half(y).unwrap_or(0);
        let ragged = if noise(y, 1) > 0.5 { 1 } else { 0 };
        for x in TREE_X - half + ragged..=TREE_X + half - ragged {
            let edge = (x - TREE_X).abs() >= half - 2;
            let c = match noise(x, y) {
                n if n > 0.82 => [86, 176, 96],
                n if n < 0.25 || edge => [28, 96, 66],
                _ => [46, 132, 80],
            };
            f.set(x, y, c, false);
        }
    }
    for (i, &(x, y)) in BULBS.iter().enumerate() {
        let lit = bulb_on(i, t);
        let dim = t > 76 && (t / 4 + i as i32) % 3 == 0;
        let base = BULB_COLORS[i % 5];
        let c = if !lit {
            [70, 74, 84]
        } else if dim {
            base.map(|v| (v as f32 * 0.6) as u8)
        } else {
            base
        };
        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            f.set(x + dx, y + dy, c, lit);
        }
        if lit && !dim {
            f.set(x, y, [255, 250, 236], true);
            for (dx, dy) in [(-1, 0), (2, 1), (0, 2), (1, -1)] {
                f.set(x + dx, y + dy, base.map(|v| (v as f32 * 0.55) as u8), true);
            }
        }
    }
    let star = has_power(t) && t >= 57;
    let flash = (57..61).contains(&t);
    f.sprite(
        92,
        19,
        STAR,
        |c| {
            (c == 'o').then_some(match (star, flash) {
                (_, true) if star => [255, 240, 220],
                (true, _) => [232, 128, 92],
                _ => [96, 74, 70],
            })
        },
        star,
    );
}

fn presents(f: &mut Frame) {
    for (x, y, w, h, paper, ribbon) in [
        (75, 100, 13, 10, [70, 110, 210], [240, 240, 250]),
        (106, 99, 12, 11, [92, 170, 96], [250, 214, 110]),
        (89, 97, 16, 15, [246, 238, 222], [217, 119, 87]),
    ] {
        f.rect(x, y, w, h, paper);
        f.rect(x, y, w, 1, paper.map(|v: u8| v.saturating_add(24)));
        f.rect(x + w / 2 - 1, y, 2, h, ribbon);
        f.rect(x, y + h / 2, w, 2, ribbon);
        for (dx, dy) in [(-3, -2), (-2, -1), (-2, -2), (1, -1), (2, -2), (1, -2)] {
            f.set(x + w / 2 + dx, y + dy, ribbon, false);
        }
    }
}

fn cat(f: &mut Frame, t: i32) {
    let asleep = t % 47 < 30;
    let coat = |c: char| match c {
        'o' => Some([236, 150, 74]),
        'O' => Some([196, 108, 48]),
        'w' => Some([250, 240, 226]),
        'n' => Some([226, 120, 120]),
        'e' if asleep => Some([150, 84, 40]),
        'e' => Some([40, 60, 40]),
        _ => None,
    };
    f.sprite(30, 102, CAT, coat, false);
}

fn text(f: &mut Frame, t: i32) {
    let left = |s: &str| (W + 1 - 6 * s.chars().count() as i32) / 2;
    for (j, ch) in (0..).zip(HEADLINE.chars()) {
        let lit = has_power(t) && t >= 59 + j;
        let c = if lit { [[255, 104, 96], [255, 220, 120], [140, 236, 150]][j as usize % 3] } else { [40, 72, 80] };
        f.text(left(HEADLINE) + 6 * j, 8, &ch.to_string(), c, lit);
    }
    if has_power(t) && t >= 80 {
        let typed: String = TAG.chars().take((t - 79) as usize).collect();
        f.text(left(TAG), 119, &typed, [255, 236, 200], true);
    }
}

fn draw(t: i32) -> Frame {
    let mut f = Frame::new();
    let heat = if has_power(t) { ((t - ON + 1) as f32 / 8.0).min(1.0) } else { 0.0 };
    room(&mut f);
    window(&mut f, t);
    fireplace_pc(&mut f, t, heat);
    tree(&mut f, t);
    presents(&mut f);
    cat(&mut f, t);
    text(&mut f, t);
    let lit = (0..BULBS.len()).filter(|&i| bulb_on(i, t)).count() as f32 / BULBS.len() as f32;
    let star = if has_power(t) && t >= 57 { 0.5 } else { 0.0 };
    f.light(
        [0.20, 0.25, 0.40],
        &[
            Lamp { at: (33.0, 44.0), reach: 54.0, power: 0.22, tint: [0.6, 0.75, 1.2] },
            Lamp {
                at: (24.0, 88.0),
                reach: 62.0,
                power: heat * (0.8 + 0.15 * noise(t / 2, 99)),
                tint: [1.25, 0.72, 0.36],
            },
            Lamp { at: (96.0, 66.0), reach: 76.0, power: 0.95 * lit, tint: [1.1, 0.95, 0.72] },
            Lamp { at: (96.0, 23.0), reach: 34.0, power: star, tint: [1.2, 0.8, 0.6] },
        ],
    );
    f
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let frames: Vec<Frame> = (0..FRAMES).map(draw).collect();
    save_gif("gift.gif", &frames)?;
    save_sheet("sheet.gif", &SHEET.map(|i| &frames[i]))?;
    println!("gift.gif is the present, sheet.gif shows six moments of it");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_bulb_hangs_on_the_tree_and_gets_its_turn() {
        for (i, &(x, y)) in BULBS.iter().enumerate() {
            let half = tree_half(y).expect("bulb above or below the tree");
            assert!((x - TREE_X).abs() < half && (x + 1 - TREE_X).abs() < half, "bulb {i} floats");
            assert!(!bulb_on(i, 0) && bulb_on(i, 56) && !bulb_on(i, FRAMES - 1));
        }
    }

    #[test]
    fn both_lines_fit_and_have_pixel_letters() {
        for line in [HEADLINE, TAG] {
            assert!(line.chars().count() <= 21, "{line:?} is wider than the picture");
            Frame::new().text(0, 8, line, [255; 3], true);
        }
    }
}
