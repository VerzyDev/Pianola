use serde::Serialize;

pub const LOW: i32 = 48;
pub const HIGH: i32 = LOW + 36;

pub const KEYS: [(&str, u16); 37] = [
    (",", 0x33),
    ("L", 0x26),
    (".", 0x34),
    (";", 0x27),
    ("/", 0x35),
    ("O", 0x18),
    ("0", 0x0B),
    ("P", 0x19),
    ("-", 0x0C),
    ("[", 0x1A),
    ("=", 0x0D),
    ("]", 0x1B),
    ("Z", 0x2C),
    ("S", 0x1F),
    ("X", 0x2D),
    ("D", 0x20),
    ("C", 0x2E),
    ("V", 0x2F),
    ("G", 0x22),
    ("B", 0x30),
    ("H", 0x23),
    ("N", 0x31),
    ("J", 0x24),
    ("M", 0x32),
    ("Q", 0x10),
    ("2", 0x03),
    ("W", 0x11),
    ("3", 0x04),
    ("E", 0x12),
    ("R", 0x13),
    ("5", 0x06),
    ("T", 0x14),
    ("6", 0x07),
    ("Y", 0x15),
    ("7", 0x08),
    ("U", 0x16),
    ("I", 0x17),
];

#[derive(Serialize)]
pub struct KeyInfo {
    pub label: &'static str,
    pub black: bool,
}

pub fn is_black(pitch: i32) -> bool {
    matches!(pitch.rem_euclid(12), 1 | 3 | 6 | 8 | 10)
}

pub fn key_for(pitch: i32, semitone: bool) -> usize {
    let mut p = pitch;
    while p < LOW {
        p += 12;
    }
    while p > HIGH {
        p -= 12;
    }
    if !semitone && is_black(p) {
        p -= 1;
    }
    (p - LOW) as usize
}

pub fn fits(pitch: i32, semitone: bool) -> bool {
    (LOW..=HIGH).contains(&pitch) && (semitone || !is_black(pitch))
}

pub fn info() -> Vec<KeyInfo> {
    KEYS.iter()
        .enumerate()
        .map(|(i, (label, _))| KeyInfo {
            label,
            black: is_black(LOW + i as i32),
        })
        .collect()
}
