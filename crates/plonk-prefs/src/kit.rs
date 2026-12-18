use std::{
    borrow::Cow,
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

use plonk_fetch::{FetchError, Source, fetch};
use serde::Deserialize;
use serde_json::Value;

use super::{
    colour,
    config::{KIT_URL, THEMES_FOLDER},
    theme::Palette,
};

#[derive(Debug, Deserialize)]
struct Family<'a> {
    #[serde(borrow)]
    themes: Vec<Member<'a>>,
}

#[derive(Debug, Deserialize)]
struct Member<'a> {
    #[serde(borrow)]
    name: Cow<'a, str>,
    #[serde(borrow, default)]
    colors: BTreeMap<Cow<'a, str>, Value>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct KitTheme {
    pub id: String,
    pub palette: Palette,
    pub accent: Option<u32>,
}

impl Member<'_> {
    fn colour(&self, names: &[&str]) -> Option<u32> {
        names
            .iter()
            .filter_map(|name| self.colors.get(*name)?.as_str()?.get(..7))
            .find_map(colour::parse)
    }

    fn read(&self, family: &str) -> Option<KitTheme> {
        let ground = self.colour(&["background"])?;
        let plain = self
            .colour(&["foreground"])
            .map_or_else(|| Palette::on(ground), |text| Palette::of(ground, text));
        let or = |names: &[&str], usual| self.colour(names).unwrap_or(usual);
        Some(KitTheme {
            id: format!("{family}/{}", self.name),
            palette: Palette {
                side: or(&["sidebar.background", "title_bar.background"], plain.side),
                line: or(&["border"], plain.line),
                field: or(&["secondary.background"], plain.field),
                muted: or(&["muted.foreground"], plain.muted),
                menu: or(&["popover.background"], plain.menu),
                ..plain
            },
            accent: self.colour(&["primary.background", "ring", "link"]),
        })
    }
}

fn file(home: &Path, family: &str) -> PathBuf {
    home.join(THEMES_FOLDER).join(family).with_extension("json")
}

pub fn download(home: &Path, family: &str) -> Result<(), FetchError> {
    let to = file(home, family);
    if to.is_file() {
        return Ok(());
    }
    let url = format!("{KIT_URL}/{family}.json");
    let source = Source {
        url: &url,
        sums: None,
    };
    fetch(source, &to, &mut |_| ())
}

#[must_use]
pub fn themes(home: &Path, family: &str) -> Vec<KitTheme> {
    let text = fs::read_to_string(file(home, family)).unwrap_or_default();
    serde_json::from_str::<Family<'_>>(&text)
        .map(|all| {
            all.themes
                .iter()
                .filter_map(|member| member.read(family))
                .collect()
        })
        .unwrap_or_default()
}

#[must_use]
pub fn palette(home: &Path, theme: &str) -> Option<Palette> {
    themes(home, theme.split_once('/')?.0)
        .iter()
        .find(|known| known.id == theme)
        .map(|known| known.palette)
}

#[cfg(test)]
mod tests {
    use std::{env, fs, process};

    use super::{THEMES_FOLDER, palette, themes};

    #[test]
    fn a_kit_theme_gives_its_palette_and_fills_what_it_leaves_out() {
        let home = env::temp_dir().join(format!("plonk-kit-{}", process::id()));
        let _ = fs::create_dir_all(home.join(THEMES_FOLDER));
        let _ = fs::write(
            home.join(THEMES_FOLDER).join("ink.json"),
            r##"{"name":"Ink","themes":[{"name":"Ink Dark","mode":"dark","colors":{"background":"#101010","foreground":"#eeeeeeff","border":"#333333","primary.background":"#ff8800"}}]}"##,
        );

        let all = themes(&home, "ink");
        let one = palette(&home, "ink/Ink Dark");
        let none = palette(&home, "ink/Other");
        let _ = fs::remove_dir_all(&home);

        assert_eq!(
            all.first().map(|theme| (theme.id.as_str(), theme.accent)),
            Some(("ink/Ink Dark", Some(0x00ff_8800)))
        );
        assert_eq!(
            one.map(|palette| (palette.dark, palette.text, palette.line)),
            Some((true, 0x00ee_eeee, 0x0033_3333))
        );
        assert_eq!(none, None);
    }
}
