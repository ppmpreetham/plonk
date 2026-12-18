use plonk_core::named;

use super::colour::{contrast, is_light, legible, mix};

named! {
    pub enum Finish {
        Flat = "flat", "Flat", "One even colour";
        Glass = "glass", "Glass", "You see through it";
        Gloss = "gloss", "Gloss", "Shiny plastic";
        Metal = "metal", "Metal", "Brushed steel";
        Lcd = "lcd", "Display", "Lines of an old player";
        Neon = "neon", "Neon", "A glowing edge";
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    pub dark: bool,
    pub notch: u32,
    pub ground: u32,
    pub side: u32,
    pub card: u32,
    pub line: u32,
    pub field: u32,
    pub hover: u32,
    pub text: u32,
    pub muted: u32,
    pub menu: u32,
}

impl Palette {
    #[must_use]
    pub fn of(ground: u32, text: u32) -> Self {
        let dark = is_light(text);
        let step = |share| mix(ground, text, share);
        let side = mix(ground, if dark { 0 } else { text }, 0.05);
        let muted = [ground, side, step(0.04), step(0.11)]
            .into_iter()
            .fold(step(0.6), |muted, under| legible(muted, under, 4.5));
        Self {
            dark,
            notch: ground,
            ground,
            side,
            card: step(0.04),
            line: step(0.14),
            field: step(0.08),
            hover: step(0.11),
            text,
            muted,
            menu: step(0.07),
        }
    }

    #[must_use]
    pub fn on(ground: u32) -> Self {
        let text = if contrast(0x0011_1111, ground) > contrast(0x00f5_f5f7, ground) {
            0x0011_1111
        } else {
            0x00f5_f5f7
        };
        Self::of(ground, text)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Skin {
    pub name: &'static str,
    pub title: &'static str,
    pub palette: Palette,
    pub accent: u32,
    pub finish: Finish,
}

const BLUE: u32 = 0x000a_84ff;

pub const SKINS: [Skin; 9] = [
    Skin {
        name: "black",
        title: "Black",
        accent: BLUE,
        finish: Finish::Flat,
        palette: Palette {
            dark: true,
            notch: 0x0000_0000,
            ground: 0x000b_0b0c,
            side: 0x0000_0000,
            card: 0x0015_1517,
            line: 0x0027_272b,
            field: 0x001d_1d20,
            hover: 0x0022_2226,
            text: 0x00f5_f5f7,
            muted: 0x0098_989f,
            menu: 0x001c_1c1e,
        },
    },
    Skin {
        name: "graphite",
        title: "Graphite",
        accent: BLUE,
        finish: Finish::Flat,
        palette: Palette {
            dark: true,
            notch: 0x001c_1c1e,
            ground: 0x001c_1c1e,
            side: 0x0016_1618,
            card: 0x0026_2629,
            line: 0x0037_373b,
            field: 0x002e_2e32,
            hover: 0x0032_3236,
            text: 0x00f5_f5f7,
            muted: 0x009d_9da4,
            menu: 0x002c_2c2e,
        },
    },
    Skin {
        name: "midnight",
        title: "Midnight",
        accent: BLUE,
        finish: Finish::Flat,
        palette: Palette {
            dark: true,
            notch: 0x000b_1020,
            ground: 0x000b_1020,
            side: 0x0007_0b17,
            card: 0x0012_192d,
            line: 0x0023_2c47,
            field: 0x0019_2138,
            hover: 0x001d_2640,
            text: 0x00ee_f1fa,
            muted: 0x008e_97b3,
            menu: 0x001a_2138,
        },
    },
    Skin {
        name: "paper",
        title: "Paper",
        accent: BLUE,
        finish: Finish::Flat,
        palette: Palette {
            dark: false,
            notch: 0x00f5_f5f2,
            ground: 0x00f5_f5f2,
            side: 0x00ec_ece8,
            card: 0x00ff_ffff,
            line: 0x00dc_dcd6,
            field: 0x00ff_ffff,
            hover: 0x00e4_e4df,
            text: 0x0011_1111,
            muted: 0x0066_6661,
            menu: 0x00ff_ffff,
        },
    },
    Skin {
        name: "glass",
        title: "Glass",
        accent: 0x0064_d2ff,
        finish: Finish::Glass,
        palette: Palette {
            dark: true,
            notch: 0x0020_2530,
            ground: 0x0018_1b22,
            side: 0x0013_161c,
            card: 0x0021_252e,
            line: 0x0035_3b47,
            field: 0x0029_2e39,
            hover: 0x002f_3541,
            text: 0x00f7_f9fc,
            muted: 0x00a3_acba,
            menu: 0x0027_2c36,
        },
    },
    Skin {
        name: "amp",
        title: "Amp",
        accent: 0x0000_e676,
        finish: Finish::Lcd,
        palette: Palette {
            dark: true,
            notch: 0x0018_1c22,
            ground: 0x001b_1f27,
            side: 0x0014_171d,
            card: 0x0024_2933,
            line: 0x0039_4150,
            field: 0x000c_0f12,
            hover: 0x002d_3440,
            text: 0x0072_f0a8,
            muted: 0x005a_ab80,
            menu: 0x0020_252e,
        },
    },
    Skin {
        name: "aqua",
        title: "Aqua",
        accent: 0x0064_d2ff,
        finish: Finish::Gloss,
        palette: Palette {
            dark: true,
            notch: 0x0018_5fb4,
            ground: 0x0012_2b4a,
            side: 0x000d_2039,
            card: 0x0019_375d,
            line: 0x002a_4f7f,
            field: 0x0020_4370,
            hover: 0x0026_4c7d,
            text: 0x00f2_f8ff,
            muted: 0x00cb_dcf0,
            menu: 0x0018_3a63,
        },
    },
    Skin {
        name: "steel",
        title: "Steel",
        accent: 0x0000_66cc,
        finish: Finish::Metal,
        palette: Palette {
            dark: false,
            notch: 0x00c3_c7cd,
            ground: 0x00d8_dbdf,
            side: 0x00c8_ccd1,
            card: 0x00e6_e8eb,
            line: 0x00b0_b5bc,
            field: 0x00f0_f1f3,
            hover: 0x00ce_d2d7,
            text: 0x001a_1d21,
            muted: 0x004d_535b,
            menu: 0x00ea_ecee,
        },
    },
    Skin {
        name: "neon",
        title: "Neon",
        accent: 0x00ff_2d95,
        finish: Finish::Neon,
        palette: Palette {
            dark: true,
            notch: 0x0010_0718,
            ground: 0x0012_0a1c,
            side: 0x000d_0615,
            card: 0x001c_1129,
            line: 0x0036_2150,
            field: 0x0024_1636,
            hover: 0x002b_1b41,
            text: 0x00f7_ecff,
            muted: 0x00b2_93cf,
            menu: 0x001f_132e,
        },
    },
];

#[must_use]
pub fn skin(name: &str) -> Option<&'static Skin> {
    SKINS
        .iter()
        .find(|skin| skin.name.eq_ignore_ascii_case(name))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Look {
    pub palette: Palette,
    pub accent: u32,
    pub finish: Finish,
    pub calm: bool,
}

impl Look {
    pub const PLAIN: Self = Self {
        palette: SKINS[0].palette,
        accent: BLUE,
        finish: Finish::Flat,
        calm: false,
    };
}

#[cfg(test)]
mod tests {
    use super::{Palette, SKINS, contrast, skin};

    #[test]
    fn quiet_text_stays_readable_on_every_surface_of_every_skin() {
        for palette in SKINS.map(|skin| skin.palette).into_iter().chain([
            Palette::on(0x002a_3b4c),
            Palette::on(0x00e8_d5b0),
            Palette::on(0x007a_1f3d),
        ]) {
            for under in [
                palette.notch,
                palette.ground,
                palette.side,
                palette.card,
                palette.menu,
                palette.field,
                palette.hover,
            ] {
                assert!(
                    contrast(palette.text, under) >= 4.5,
                    "text {:06x} on {under:06x}",
                    palette.text
                );
                assert!(
                    contrast(palette.muted, under) >= 4.5,
                    "{:06x} on {under:06x}",
                    palette.muted
                );
            }
        }
    }

    #[test]
    fn a_skin_is_found_by_name_and_says_truly_if_it_is_dark() {
        assert_eq!(skin("Paper").map(|skin| skin.title), Some("Paper"));
        assert_eq!(skin("nothing"), None);
        assert!(
            SKINS
                .iter()
                .all(|skin| Palette::on(skin.palette.ground).dark == skin.palette.dark)
        );
    }
}
