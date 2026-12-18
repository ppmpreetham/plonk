use std::sync::RwLock;

use plonk_prefs::{
    Finish, Look,
    colour::{label, legible, mix, sturdy},
    config,
};

static LOOK: RwLock<Look> = RwLock::new(Look::PLAIN);

const fn solid(colour: u32) -> u32 {
    veil(colour, 0xff)
}

pub const fn veil(colour: u32, alpha: u8) -> u32 {
    (colour << 8) | alpha as u32
}

fn look() -> Look {
    LOOK.read().map_or(Look::PLAIN, |look| *look)
}

pub fn set(look: Look) {
    if let Ok(mut now) = LOOK.write() {
        *now = look;
    }
}

pub fn ground() -> u32 {
    look().palette.notch
}
pub fn finish() -> Finish {
    look().finish
}
pub fn ink() -> u32 {
    solid(look().palette.text)
}
pub fn muted() -> u32 {
    let palette = look().palette;
    tint(palette.muted)
}
pub fn faint() -> u32 {
    let palette = look().palette;
    tint(mix(palette.notch, palette.muted, 0.72))
}
fn tint(colour: u32) -> u32 {
    let palette = look().palette;
    solid(legible(
        legible(colour, palette.notch, 4.5),
        palette.menu,
        4.5,
    ))
}
pub fn good() -> u32 {
    tint(config::GOOD)
}
pub fn warn() -> u32 {
    tint(config::WARN)
}
pub fn bad() -> u32 {
    tint(config::BAD)
}
pub fn accent_ink() -> u32 {
    tint(look().accent)
}
pub fn fill() -> u32 {
    veil(look().palette.text, 0x16)
}
pub fn focus() -> u32 {
    veil(look().palette.text, 0x28)
}
pub fn sheet() -> u32 {
    solid(look().palette.menu)
}
pub fn accent() -> u32 {
    solid(sturdy(look().accent))
}
pub fn ink_on(fill: u32) -> u32 {
    if fill & 0xff == 0xff {
        solid(label(fill >> 8))
    } else {
        ink()
    }
}
pub fn is_light_theme() -> bool {
    !look().palette.dark
}
pub fn is_calm() -> bool {
    look().calm
}

#[cfg(test)]
mod tests {
    use plonk_prefs::{Look, colour::contrast, skin};

    use super::{accent, ground, ink, ink_on, is_calm, set};

    #[test]
    fn the_colours_are_those_of_the_look_that_was_set() {
        let Some(paper) = skin("paper") else {
            return;
        };
        set(Look {
            palette: paper.palette,
            accent: 0x00ff_8800,
            calm: true,
            ..Look::PLAIN
        });
        let seen = (ground(), ink(), accent(), is_calm());
        set(Look::PLAIN);

        assert_eq!((seen.0, seen.1, seen.3), (0x00f5_f5f2, 0x1111_11ff, true));
        assert!(contrast(seen.2 >> 8, 0x0011_1111) >= 4.5);
        assert_eq!((ground(), is_calm()), (0, false));
        assert_eq!(ink_on(0xffff_ffff), 0x1111_11ff);
        assert_eq!(ink_on(0x0a84_ffff), 0xffff_ffff);
    }
}
