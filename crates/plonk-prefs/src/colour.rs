#[must_use]
pub fn parse(written: &str) -> Option<u32> {
    written
        .trim()
        .strip_prefix('#')
        .filter(|hex| hex.len() == 6 && hex.bytes().all(|digit| digit.is_ascii_hexdigit()))
        .and_then(|hex| u32::from_str_radix(hex, 16).ok())
}

const fn part(colour: u32, shift: u32) -> f32 {
    ((colour >> shift) & 0xff) as f32
}

#[must_use]
pub fn mix(from: u32, to: u32, share: f32) -> u32 {
    [16, 8, 0].into_iter().fold(0, |colour, shift| {
        let (a, b) = (part(from, shift), part(to, shift));
        colour | (((a + (b - a) * share).round() as u32) << shift)
    })
}

#[must_use]
pub fn is_light(colour: u32) -> bool {
    part(colour, 16) * 0.299 + part(colour, 8) * 0.587 + part(colour, 0) * 0.114 > 140.0
}

fn linear(colour: u32, shift: u32) -> f32 {
    let value = part(colour, shift) / 255.0;
    if value <= 0.040_45 {
        value / 12.92
    } else {
        ((value + 0.055) / 1.055).powf(2.4)
    }
}

fn luminance(colour: u32) -> f32 {
    0.0722f32.mul_add(
        linear(colour, 0),
        0.2126f32.mul_add(linear(colour, 16), 0.7152 * linear(colour, 8)),
    )
}

#[must_use]
pub fn contrast(one: u32, other: u32) -> f32 {
    let (a, b) = (luminance(one), luminance(other));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[must_use]
pub fn legible(colour: u32, ground: u32, need: f32) -> u32 {
    let away = if contrast(0, ground) > contrast(0x00ff_ffff, ground) {
        0
    } else {
        0x00ff_ffff
    };
    (0..=50u8)
        .map(|step| mix(colour, away, f32::from(step) / 50.0))
        .find(|tried| contrast(*tried, ground) >= need)
        .unwrap_or(away)
}

#[must_use]
pub fn label(fill: u32) -> u32 {
    if is_light(fill) {
        0x0011_1111
    } else {
        0x00ff_ffff
    }
}

#[must_use]
pub fn sturdy(fill: u32) -> u32 {
    legible(fill, label(fill), 4.5)
}

#[must_use]
pub fn to_hsv(colour: u32) -> [f32; 3] {
    let [red, green, blue] = [16, 8, 0].map(|shift| part(colour, shift) / 255.0);
    let (top, low) = (red.max(green).max(blue), red.min(green).min(blue));
    let span = top - low;
    let turn = if span <= 0.0 {
        0.0
    } else if top <= red {
        ((green - blue) / span).rem_euclid(6.0)
    } else if top <= green {
        (blue - red) / span + 2.0
    } else {
        (red - green) / span + 4.0
    };
    let full = if top > 0.0 { span / top } else { 0.0 };
    [turn / 6.0, full, top]
}

#[must_use]
pub fn from_hsv([turn, full, bright]: [f32; 3]) -> u32 {
    [(16, 5.0), (8, 3.0), (0, 1.0)]
        .into_iter()
        .fold(0, |colour, (shift, offset)| {
            let at = (offset + turn * 6.0) % 6.0;
            let share = bright - bright * full * at.min(4.0 - at).clamp(0.0, 1.0);
            colour | (((share * 255.0).round() as u32) << shift)
        })
}

#[cfg(test)]
mod tests {
    use super::{contrast, from_hsv, is_light, label, legible, mix, parse, sturdy, to_hsv};

    #[test]
    fn a_legible_colour_reaches_the_contrast_asked_for() {
        for (colour, ground) in [
            (0x00ff_d60a, 0x00f5_f5f2),
            (0x000a_84ff, 0x0000_0000),
            (0x00ff_453a, 0x0018_5fb4),
        ] {
            assert!(contrast(legible(colour, ground, 4.5), ground) >= 4.5);
        }
        assert_eq!(legible(0x00f5_f5f7, 0, 4.5), 0x00f5_f5f7);
        for fill in [0x000a_84ff, 0x00ff_2d95, 0x0064_d2ff, 0x0030_d158] {
            assert!(contrast(label(sturdy(fill)), sturdy(fill)) >= 4.5);
        }
    }

    #[test]
    fn only_six_hex_digits_after_a_hash_are_a_colour() {
        assert_eq!(parse(" #0A84ff "), Some(0x000a_84ff));
        for written in ["ff8800", "#ff88", "#+f8800", ""] {
            assert_eq!(parse(written), None);
        }
    }

    #[test]
    fn a_colour_comes_back_from_hue_fullness_and_brightness() {
        for colour in [
            0x000a_84ff,
            0x00ff_0000,
            0x0000_ff00,
            0x0012_3456,
            0x0000_0000,
            0x00ff_ffff,
        ] {
            assert_eq!(from_hsv(to_hsv(colour)), colour);
        }
    }

    #[test]
    fn a_mix_lies_between_its_two_colours() {
        assert_eq!(mix(0x0000_0000, 0x00ff_8000, 0.5), 0x0080_4000);
        assert!(is_light(0x00f5_f5f2) && !is_light(0x000b_1020));
    }
}
