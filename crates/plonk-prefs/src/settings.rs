use std::{
    collections::BTreeMap,
    fs,
    io::{self, ErrorKind},
    path::{Path, PathBuf},
    str::FromStr,
};

use arrayvec::ArrayVec;
use global_hotkey::hotkey::HotKey;
use miette::Diagnostic;
use plonk_core::{Caution, Fault, Memory, Mode, named};
use plonk_model::{ModelError, Route, detect};
use plonk_voice::{Engine, Quality};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use super::{
    colour,
    config::{
        ACCENT, ASK_KEY, KEYS_FILE, LINGER_SECS, MEMORY_BYTES, MEMORY_FILE, MODELS_FOLDER,
        SETTINGS_FILE, TALK_KEY,
    },
    fields::{FIELDS, Settings},
    kit,
    platform::create,
    theme::{Finish, Look, Palette, SKINS, skin},
};

named! {
    pub enum Talk {
        Hold = "hold", "Hold to talk", "Let go to send";
        Open = "open", "Keep listening", "Press once, then say \"stop listening\" when done";
    }
}

named! {
    pub enum Cursor {
        Off = "off", "Off", "";
        Comet = "comet", "Comet", "A tail that follows";
        Ripple = "ripple", "Ripple", "Rings around it";
        Glow = "glow", "Glow", "A soft light";
        Sparks = "sparks", "Sparks", "Bits that fall";
    }
}

#[derive(Debug, Error, Diagnostic)]
pub enum StartError {
    #[error("cannot read {}", .0.display())]
    #[diagnostic(help("check the permissions of the file"))]
    Read(PathBuf, #[source] io::Error),
    #[error("cannot write {}", .0.display())]
    #[diagnostic(help("check the permissions of the folder"))]
    Write(PathBuf, #[source] io::Error),
    #[error("{} is not valid", .0.display())]
    #[diagnostic(help("{}", FIELDS))]
    Parse(PathBuf, #[source] serde_json::Error),
    #[error("the setting `{0}` is not valid")]
    Value(&'static str, #[source] Fault),
    #[error("the setting `{0}` is not a hotkey; write it like ctrl+space or alt+shift+d")]
    Hotkey(&'static str),
    #[error("no home folder was found")]
    #[diagnostic(help("set HOME or USERPROFILE"))]
    NoHome,
}

#[derive(Debug, Default, Deserialize, Serialize)]
#[serde(transparent)]
pub struct Keys<'a>(#[serde(borrow)] BTreeMap<&'a str, &'a str>);

pub fn read(home: &Path, file: &str) -> Result<String, StartError> {
    let path = home.join(file);
    match fs::read_to_string(&path) {
        Ok(text) => Ok(text),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(String::new()),
        Err(error) => Err(StartError::Read(path, error)),
    }
}

fn parse<'a, T: Deserialize<'a> + Default>(
    text: &'a str,
    home: &Path,
    file: &str,
) -> Result<T, StartError> {
    if text.trim().is_empty() {
        Ok(T::default())
    } else {
        serde_json::from_str(text).map_err(|error| StartError::Parse(home.join(file), error))
    }
}

fn write(home: &Path, file: &str, value: &impl Serialize, private: bool) -> Result<(), StartError> {
    let path = home.join(file);
    fs::create_dir_all(home)
        .and_then(|()| create(&path, private))
        .and_then(|out| serde_json::to_writer_pretty(out, value).map_err(io::Error::from))
        .map_err(|error| StartError::Write(path, error))
}

pub fn keep_memory(home: &Path, memory: &Memory) -> Result<(), StartError> {
    let path = home.join(MEMORY_FILE);
    fs::create_dir_all(home)
        .and_then(|()| create(&path, true))
        .and_then(|mut out| io::Write::write_all(&mut out, memory.as_str().as_bytes()))
        .map_err(|error| StartError::Write(path, error))
}

fn choice<T: FromStr<Err = Fault> + Default>(
    written: Option<&str>,
    name: &'static str,
) -> Result<T, StartError> {
    written.map_or(Ok(T::default()), |word| {
        word.parse().map_err(|why| StartError::Value(name, why))
    })
}

impl<'a> Keys<'a> {
    pub fn parse(text: &'a str, home: &Path) -> Result<Self, StartError> {
        parse(text, home, KEYS_FILE)
    }

    #[must_use]
    pub fn get(&self, name: &str) -> Option<&'a str> {
        self.0.get(name).copied()
    }

    pub fn set(&mut self, name: &'a str, key: &'a str) {
        self.0.insert(name, key);
    }

    pub fn save(&self, home: &Path) -> Result<(), StartError> {
        write(home, KEYS_FILE, self, true)
    }
}

impl<'a> Settings<'a> {
    pub fn parse(text: &'a str, home: &Path) -> Result<Self, StartError> {
        parse(text, home, SETTINGS_FILE)
    }

    pub fn save(&self, home: &Path) -> Result<(), StartError> {
        write(home, SETTINGS_FILE, self, false)
    }

    pub fn engine(&self) -> Result<Engine, StartError> {
        choice(self.voice.as_deref(), "voice")
    }

    pub fn quality(&self) -> Result<Quality, StartError> {
        choice(self.voice_quality.as_deref(), "voice_quality")
    }

    pub fn caution(&self) -> Result<Caution, StartError> {
        choice(self.caution.as_deref(), "caution")
    }

    pub fn talk(&self) -> Result<Talk, StartError> {
        choice(self.talk.as_deref(), "talk")
    }

    pub fn cursor(&self) -> Result<Cursor, StartError> {
        choice(self.cursor.as_deref(), "cursor")
    }

    #[must_use]
    pub const fn mode(&self) -> Mode {
        if self.dry_run {
            Mode::DryRun
        } else {
            Mode::Act
        }
    }

    #[must_use]
    pub fn theme(&self) -> &str {
        self.theme.as_deref().unwrap_or(SKINS[0].name)
    }

    #[must_use]
    pub fn accent(&self) -> &str {
        self.accent.as_deref().unwrap_or(ACCENT)
    }

    #[must_use]
    pub fn look(&self, home: &Path) -> Look {
        let skin = skin(self.theme());
        let usual = skin.map_or(Look::PLAIN, |skin| Look {
            palette: skin.palette,
            accent: skin.accent,
            finish: skin.finish,
            calm: false,
        });
        let colour = |written: Option<&str>| written.and_then(colour::parse);
        Look {
            palette: colour(self.ground.as_deref())
                .map(Palette::on)
                .or_else(|| skin.map(|skin| skin.palette))
                .or_else(|| kit::palette(home, self.theme()))
                .unwrap_or(usual.palette),
            accent: colour(self.accent.as_deref()).unwrap_or(usual.accent),
            finish: self
                .finish
                .as_deref()
                .and_then(|name| name.parse::<Finish>().ok())
                .unwrap_or(usual.finish),
            calm: self.reduce_motion,
        }
    }

    #[must_use]
    pub fn linger(&self) -> u16 {
        self.linger.unwrap_or(LINGER_SECS)
    }

    #[must_use]
    pub fn memory_limit(&self) -> u16 {
        self.memory.unwrap_or(MEMORY_BYTES)
    }

    pub fn memory(&self, home: &Path) -> Result<Memory, StartError> {
        read(home, MEMORY_FILE).map(|text| Memory::new(text, self.memory_limit().into()))
    }

    #[must_use]
    pub fn talk_key(&self) -> &str {
        self.talk_key.as_deref().unwrap_or(TALK_KEY)
    }

    #[must_use]
    pub fn ask_key(&self) -> &str {
        self.ask_key.as_deref().unwrap_or(ASK_KEY)
    }

    pub fn triggers(&self) -> Result<[&str; 2], StartError> {
        let [talk, ask] =
            [(self.talk_key(), "talk_key"), (self.ask_key(), "ask_key")].map(|(trigger, name)| {
                trigger
                    .parse::<HotKey>()
                    .map(|_| trigger)
                    .map_err(|_| StartError::Hotkey(name))
            });
        Ok([talk?, ask?])
    }

    #[must_use]
    pub fn voice_model(&self, engine: Engine, quality: Quality, home: &Path) -> PathBuf {
        self.voice_model.as_deref().map_or_else(
            || home.join(MODELS_FOLDER).join(engine.pack(quality).file),
            PathBuf::from,
        )
    }

    pub fn routes(
        &'a self,
        env: impl Fn(&str) -> Option<&'a str> + Copy,
    ) -> Result<ArrayVec<Route<'a>, 2>, ModelError> {
        let main = self
            .model
            .as_deref()
            .map_or_else(|| detect(env), |spec| Route::parse(spec, env))?;
        self.fallback
            .as_deref()
            .map(|spec| Route::parse(spec, env))
            .transpose()
            .map(|fallback| [Some(main), fallback].into_iter().flatten().collect())
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use plonk_core::{Caution, Mode};
    use plonk_voice::{Engine, Quality};

    use super::{Cursor, Finish, Keys, Look, Settings, StartError, Talk};

    fn parse(text: &str) -> Result<Settings<'_>, StartError> {
        Settings::parse(text, Path::new("home"))
    }

    #[test]
    fn an_empty_file_gives_the_defaults() {
        let settings = parse("").unwrap_or_default();

        assert_eq!(settings.engine().ok(), Some(Engine::Nemo));
        assert_eq!(settings.quality().ok(), Some(Quality::Fast));
        assert_eq!(settings.caution().ok(), Some(Caution::Risky));
        assert_eq!(settings.talk().ok(), Some(Talk::Hold));
        assert_eq!(settings.cursor().ok(), Some(Cursor::Off));
        assert_eq!(settings.mode(), Mode::Act);
        assert_eq!(
            settings.triggers().ok(),
            Some(["ctrl+space", "ctrl+shift+space"])
        );
        assert!(
            settings
                .voice_model(Engine::Whisper, Quality::Accurate, Path::new("h"))
                .ends_with("models/whisper-accurate.bin")
        );
    }

    #[test]
    fn written_values_replace_the_defaults() {
        let settings = parse(
            r#"{"model":"ollama/llava","fallback":"lmstudio","voice":"whisper","voice_quality":"accurate","voice_model":"C:\\m\\w.bin","caution":"always","dry_run":true,"speak":true}"#,
        )
        .unwrap_or_default();
        let routes = settings.routes(|_| None).unwrap_or_default();

        assert_eq!(settings.engine().ok(), Some(Engine::Whisper));
        assert_eq!(settings.quality().ok(), Some(Quality::Accurate));
        assert_eq!(settings.caution().ok(), Some(Caution::Always));
        assert_eq!((settings.mode(), settings.speak), (Mode::DryRun, true));
        assert_eq!(
            settings.voice_model(Engine::Whisper, Quality::Fast, Path::new("h")),
            Path::new("C:\\m\\w.bin")
        );
        assert_eq!(
            routes.iter().map(|route| route.model).collect::<Vec<_>>(),
            ["llava", "local-model"]
        );
    }

    #[test]
    fn a_misspelled_key_or_value_is_refused() {
        assert!(matches!(
            parse(r#"{"modle":"x"}"#),
            Err(StartError::Parse(..))
        ));
        assert!(parse(r#"{"voice":"siri"}"#).is_ok_and(|settings| settings.engine().is_err()));
        assert!(
            parse(r#"{"talk_key":"ctrl+"}"#).is_ok_and(|settings| settings.triggers().is_err())
        );
    }

    #[test]
    fn only_what_differs_from_the_default_is_written() {
        let mut settings = parse(r#"{"fallback":"ollama"}"#).unwrap_or_default();
        assert!(settings.paste && settings.show_speech && settings.update);
        settings.model = Some("openai/gpt".into());
        settings.speak = true;
        settings.paste = false;

        assert_eq!(
            serde_json::to_string(&settings).unwrap_or_default(),
            r#"{"model":"openai/gpt","fallback":"ollama","speak":true,"paste":false}"#
        );
    }

    #[test]
    fn the_look_is_that_of_the_skin_until_something_else_is_written() {
        let look = |text| {
            parse(text)
                .unwrap_or_default()
                .look(Path::new("no such home"))
        };
        let amp = look(r#"{"theme":"amp"}"#);
        let own = look(
            r##"{"theme":"amp","ground":"#ffffff","accent":"#ff8800","finish":"glass","reduce_motion":true}"##,
        );

        assert_eq!(look(""), Look::PLAIN);
        assert_eq!(
            look(r#"{"theme":"ink/Gone","accent":"orange"}"#),
            Look::PLAIN
        );
        assert_eq!((amp.accent, amp.finish), (0x0000_e676, Finish::Lcd));
        assert_eq!((own.accent, own.finish), (0x00ff_8800, Finish::Glass));
        assert!(!own.palette.dark && own.calm);
    }

    #[test]
    fn a_typed_key_comes_back_under_its_variable() {
        let mut keys = Keys::parse(r#"{"A_API_KEY":"one"}"#, Path::new("home")).unwrap_or_default();
        keys.set("B_API_KEY", "two");

        assert_eq!(
            (keys.get("A_API_KEY"), keys.get("B_API_KEY")),
            (Some("one"), Some("two"))
        );
        assert_eq!(keys.get("C_API_KEY"), None);
    }
}
