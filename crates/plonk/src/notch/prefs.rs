use std::{
    borrow::Cow,
    env,
    hash::{DefaultHasher, Hash, Hasher},
    mem,
    time::Duration,
};

use gpui::{App, Context, SharedString, Window};
use gpui_kit::component::theme::{Theme, ThemeMode};
use plonk_core::Mode;
use plonk_model::{PROVIDERS, Provider};
use plonk_prefs::{Talk, startup};
use plonk_voice::{Engine, Quality};

use super::{Notch, Which, text};
use crate::{
    config::{KEYS_FILE, LINE, NO_AUTOSTART, NO_VOICE, SETTINGS_FILE},
    settings::{self, Keys, Settings, StartError},
    signal::{Chain, Flags, Job, Line, VoiceCmd, clip},
    theme,
};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(super) enum KeyState {
    #[default]
    Missing,
    Kept,
    Unneeded,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub(super) enum VoiceFile {
    #[default]
    Missing,
    Fetching(SharedString),
    Ready,
}

impl VoiceFile {
    fn seen(self, on_disk: bool) -> Self {
        match (self, on_disk) {
            (fetching @ Self::Fetching(_), _) => fetching,
            (_, true) => Self::Ready,
            (_, false) => Self::Missing,
        }
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
pub(super) enum Offer {
    #[default]
    Idle,
    Asking,
    Failed(SharedString),
}

#[derive(Debug, Default)]
pub(super) struct Edits {
    pub model: bool,
    pub voice: bool,
}

#[derive(Debug, Default, Clone, Copy)]
pub(super) struct Looks {
    pub blur: bool,
    pub typing: bool,
}

#[derive(Debug, Default)]
pub(super) struct Prefs {
    pub provider: usize,
    pub keys: [KeyState; PROVIDERS.len()],
    pub key: KeyState,
    pub engine: Engine,
    pub quality: Quality,
    pub voice: VoiceFile,
    pub get: SharedString,
    pub speak: bool,
    pub autostart: bool,
    pub looks: Looks,
    pub linger: Duration,
    pub talk: Talk,
    pub edits: Edits,
}

impl Prefs {
    pub const fn provider(&self) -> &'static Provider<'static> {
        &PROVIDERS[self.provider]
    }
}

fn key_state(provider: &Provider<'_>, keys: &Keys<'_>) -> KeyState {
    let kept = keys.get(provider.key_env).is_some()
        || env::var_os(provider.key_env).is_some_and(|key| !key.is_empty());
    match (kept, provider.is_local()) {
        (true, _) => KeyState::Kept,
        (false, true) => KeyState::Unneeded,
        (false, false) => KeyState::Missing,
    }
}

fn get_label(engine: Engine, quality: Quality) -> SharedString {
    format!("Get {} MB", engine.pack(quality).megabytes).into()
}

fn talk_hint(talk: Talk, trigger: &str) -> SharedString {
    match talk {
        Talk::Hold => format!("Hold {trigger}"),
        Talk::Open => format!("Press {trigger}"),
    }
    .into()
}

impl Notch {
    pub(super) fn load(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Err(error) = self.read(window, cx) {
            self.fail(&clip::<LINE>(Chain(&error)));
        }
    }

    fn read(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Result<(), StartError> {
        let home = &self.home;
        let (config, keys) = (
            settings::read(home, SETTINGS_FILE)?,
            settings::read(home, KEYS_FILE)?,
        );
        let (settings, kept) = (Settings::parse(&config, home)?, Keys::parse(&keys, home)?);
        let keys = PROVIDERS
            .each_ref()
            .map(|provider| key_state(provider, &kept));
        let spec = settings.model.as_deref().unwrap_or_default();
        let (id, model) = spec.split_once('/').unwrap_or((spec, ""));
        let (provider, model) = PROVIDERS
            .iter()
            .position(|provider| provider.id.eq_ignore_ascii_case(id))
            .map(|provider| (provider, model))
            .or_else(|| {
                keys.iter()
                    .position(|key| *key == KeyState::Kept)
                    .map(|provider| (provider, ""))
            })
            .unwrap_or_default();
        let (engine, quality) = (settings.engine()?, settings.quality()?);
        self.prefs = Prefs {
            provider,
            keys,
            key: keys[provider],
            engine,
            quality,
            voice: mem::take(&mut self.prefs.voice)
                .seen(settings.voice_model(engine, quality, home).exists()),
            get: get_label(engine, quality),
            speak: settings.speak,
            autostart: startup::is_on(),
            looks: Looks {
                blur: settings.text_blur,
                typing: settings.text_typing,
            },
            linger: Duration::from_secs(u64::from(settings.linger())),
            talk: settings.talk()?,
            edits: Edits::default(),
        };
        let triggers = settings.triggers()?;
        self.talk = talk_hint(self.prefs.talk, triggers[0]);
        theme::set(settings.look(home));
        self.companion.kind = settings.cursor()?;
        let mode = if theme::is_light_theme() {
            ThemeMode::Light
        } else {
            ThemeMode::Dark
        };
        Theme::change(mode, Some(window), cx);
        self.loaded = text(model);
        self.put(Which::Model, model, window, cx);
        self.put(Which::Key, "", window, cx);
        Ok(())
    }

    fn write(&self, cx: &App) -> Result<(), StartError> {
        let (home, prefs) = (&self.home, &self.prefs);
        let (model, key) = (self.typed(Which::Model, cx), self.typed(Which::Key, cx));
        let (model, key) = (model.trim(), key.trim());
        let config = settings::read(home, SETTINGS_FILE)?;
        let mut settings = Settings::parse(&config, home)?;
        let spec: Line = match model {
            "" => clip(prefs.provider().id),
            model => clip(format_args!("{}/{model}", prefs.provider().id)),
        };
        if prefs.edits.model || model != self.loaded.trim() || !key.is_empty() {
            settings.model = Some(Cow::Borrowed(&spec));
        }
        settings.voice = Some(prefs.engine.name().into());
        settings.voice_quality = Some(prefs.quality.name().into());
        settings.speak = prefs.speak;
        settings.caution = Some(self.caution.name().into());
        settings.dry_run = self.mode == Mode::DryRun;
        settings.save(home)?;
        if key.is_empty() {
            return Ok(());
        }
        let kept = settings::read(home, KEYS_FILE)?;
        let mut keys = Keys::parse(&kept, home)?;
        keys.set(prefs.provider().key_env, key);
        keys.save(home)
    }

    pub(super) fn apply(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Err(error) = self.write(cx) {
            return self.fail(&clip::<LINE>(Chain(&error)));
        }
        let _ = self.jobs.send(Job::Reload);
        if mem::take(&mut self.prefs.edits.voice) {
            let _ = self.voice.send(VoiceCmd::Reload);
        }
        self.load(window, cx);
        self.show_flags();
    }

    pub(super) fn reload(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let home = &self.home;
        let was = self.companion.kind;
        let read = settings::read(home, SETTINGS_FILE).and_then(|text| {
            let settings = Settings::parse(&text, home)?;
            let (engine, quality) = (settings.engine()?, settings.quality()?);
            let mut ears = DefaultHasher::new();
            (
                (engine.name(), quality.name(), settings.show_speech),
                (settings.words.as_deref(), settings.wake_word.as_deref()),
                settings.voice_model(engine, quality, home).exists(),
            )
                .hash(&mut ears);
            let held = self.shortcuts.hold(settings.triggers()?);
            Ok((settings.mode(), settings.caution()?, ears.finish(), held))
        });
        let _ = self.jobs.send(Job::Reload);
        let mut taken = None;
        if let Ok((mode, caution, ears, held)) = read {
            (self.mode, self.caution, taken) = (mode, caution, held.err());
            if mem::replace(&mut self.ears, ears) != ears {
                let _ = self.voice.send(VoiceCmd::Reload);
            }
        }
        self.load(window, cx);
        if let Some(why) = taken {
            self.fail(why);
        }
        if self.companion.kind != was {
            self.parade(cx);
        }
        self.show_flags();
    }

    pub(super) const fn flags(&self) -> Flags {
        Flags {
            listen: self.listening,
            autostart: self.prefs.autostart,
            speak: self.prefs.speak,
            dry_run: matches!(self.mode, Mode::DryRun),
        }
    }

    pub(super) fn show_flags(&mut self) {
        let flags = self.flags();
        if let Some(tray) = &mut self.tray {
            tray.set(flags);
        }
    }

    pub(super) fn set_autostart(&mut self, on: bool) {
        if startup::set(on) {
            self.prefs.autostart = on;
        } else {
            self.fail(NO_AUTOSTART);
        }
        self.show_flags();
    }

    pub(super) fn refresh(&mut self) {
        let (home, prefs) = (&self.home, &mut self.prefs);
        let config = settings::read(home, SETTINGS_FILE).unwrap_or_default();
        let settings = Settings::parse(&config, home).unwrap_or_default();
        let on_disk = settings
            .voice_model(prefs.engine, prefs.quality, home)
            .exists();
        prefs.key = prefs.keys[prefs.provider];
        prefs.voice = mem::take(&mut prefs.voice).seen(on_disk);
        prefs.get = get_label(prefs.engine, prefs.quality);
    }

    pub(super) fn fetch(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.prefs.voice != VoiceFile::Missing {
            return;
        }
        self.prefs.edits.voice = true;
        self.apply(window, cx);
        self.prefs.voice = VoiceFile::Fetching("0%".into());
        if self.voice.send(VoiceCmd::Fetch).is_err() {
            self.fail(NO_VOICE);
        }
    }

    pub(super) fn fetched(&mut self, percent: Option<u8>) {
        self.prefs.voice = match percent {
            Some(100) => VoiceFile::Ready,
            Some(percent) => VoiceFile::Fetching(format!("{percent}%").into()),
            None => VoiceFile::Missing,
        };
    }
}
