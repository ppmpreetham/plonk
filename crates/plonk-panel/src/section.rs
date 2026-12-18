use plonk_core::named;

named! {
    pub enum Section {
        Model = "model", "Model", "icons/sparkles.svg";
        Voice = "voice", "Voice", "icons/audio-lines.svg";
        Behaviour = "behaviour", "Behaviour", "icons/mouse-pointer-click.svg";
        Appearance = "appearance", "Appearance", "icons/palette.svg";
        Hotkeys = "hotkeys", "Hotkeys", "icons/keyboard.svg";
        About = "about", "About", "icons/info.svg";
    }
}

impl Section {
    pub const fn icon(self) -> &'static str {
        self.note()
    }
}
