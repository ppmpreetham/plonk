use std::{
    path::{Path, PathBuf},
    sync::mpsc::{Receiver, RecvTimeoutError},
};

use futures::channel::mpsc::UnboundedSender;
use plonk_core::{is_goodbye, is_stop};
use plonk_fetch::fetch;
use plonk_voice::{
    Ears, Engine, Gate, Heard, Idle, Mic, Preview, Quality, Voice, VoiceError, after_wake,
    config::{LEAD_SAMPLES, MAX_SAMPLES, MIN_SAMPLES},
    correct, tail, with_ears,
};

use super::{
    config::{GOAL, MAX_TICKS, METER_TICK, NO_SPEECH_MODEL, SETTINGS_FILE},
    settings::{self, Settings, StartError},
    signal::{Chain, Goal, Line, Phase, Signal, VoiceCmd, clip},
};

struct Setup<'a> {
    engine: Engine,
    quality: Quality,
    path: PathBuf,
    preview: bool,
    words: &'a str,
    wake: &'a str,
}

struct Booth<'w> {
    commands: &'w Receiver<VoiceCmd>,
    out: &'w UnboundedSender<Signal>,
    voice: Option<Voice>,
    audio: Vec<f32>,
    text: String,
    preview: Preview,
}

enum After {
    Stay,
    Reload,
}

impl Booth<'_> {
    fn send(&self, signal: Signal) {
        let _ = self.out.unbounded_send(signal);
    }

    fn begin(&mut self) {
        self.audio.clear();
        self.text.clear();
        self.preview.begin();
    }

    fn hearing(&mut self, ears: &mut dyn Ears, setup: &Setup<'_>) {
        if setup.preview
            && let Ok(Some(words)) = self.preview.hear(ears, &self.audio)
            && !words.is_empty()
        {
            let _ = self
                .out
                .unbounded_send(Signal::Hearing(clip(tail(words, GOAL))));
        }
    }

    fn transcribe(&mut self, ears: &mut dyn Ears, words: &str) -> Result<(), VoiceError> {
        self.send(Signal::Phase(Phase::Transcribing));
        self.text.clear();
        ears.hear(&self.audio, &mut self.text)?;
        correct(&mut self.text, words);
        Ok(())
    }

    fn record(&mut self, ears: &mut dyn Ears, setup: &Setup<'_>) -> Result<(), VoiceError> {
        self.begin();
        let mut mic = Mic::<Idle>::default().record()?;
        (0..MAX_TICKS).any(|_| {
            let over = matches!(
                self.commands.recv_timeout(METER_TICK),
                Ok(VoiceCmd::Stop) | Err(RecvTimeoutError::Disconnected)
            );
            let level = mic.drain(&mut self.audio);
            self.send(Signal::Level(level));
            if !over {
                self.hearing(&mut *ears, setup);
            }
            over
        });
        drop(mic.stop(&mut self.audio));
        if self.audio.len() < MIN_SAMPLES {
            self.send(Signal::Heard(Goal::new()));
            return Ok(());
        }
        self.transcribe(ears, setup.words)?;
        self.send(Signal::Heard(clip(self.text.trim())));
        Ok(())
    }

    fn converse(&mut self, ears: &mut dyn Ears, setup: &Setup<'_>) -> Result<After, VoiceError> {
        self.begin();
        let (mut mic, mut gate) = (Mic::<Idle>::default().record()?, Gate::default());
        self.send(Signal::Ears(true));
        loop {
            match self.commands.recv_timeout(METER_TICK) {
                Ok(VoiceCmd::Stop) | Err(RecvTimeoutError::Disconnected) => {
                    return Ok(After::Stay);
                }
                Ok(VoiceCmd::Reload) => return Ok(After::Reload),
                Ok(VoiceCmd::Say(words)) => self.say(Some(&words))?,
                Ok(VoiceCmd::Hush) if self.voice.is_some() => self.say(None)?,
                _ => {}
            }
            let level = mic.drain(&mut self.audio);
            if self.voice.as_ref().is_some_and(Voice::is_speaking) {
                self.begin();
                gate.rest();
                continue;
            }
            self.send(Signal::Level(level));
            match gate.hear(level) {
                Heard::Talking if self.audio.len() < MAX_SAMPLES => {
                    self.hearing(&mut *ears, setup);
                }
                Heard::Quiet => {
                    let old = self.audio.len().saturating_sub(LEAD_SAMPLES);
                    self.audio.drain(..old);
                }
                Heard::Talking | Heard::Over => {
                    self.transcribe(&mut *ears, setup.words)?;
                    let said = self.text.trim();
                    if is_goodbye(said) {
                        return Ok(After::Stay);
                    }
                    let goal = if is_stop(said) {
                        said
                    } else {
                        after_wake(said, setup.wake).unwrap_or_default()
                    };
                    self.send(Signal::Heard(clip(goal)));
                    self.begin();
                    gate.rest();
                }
            }
        }
    }

    fn say(&mut self, words: Option<&str>) -> Result<(), VoiceError> {
        let voice = match &mut self.voice {
            Some(voice) => voice,
            voice @ None => voice.insert(Voice::new()?),
        };
        match words {
            Some(words) => voice.say(words),
            None => voice.hush(),
        }
    }

    fn fetch(&self, setup: &Setup<'_>) -> bool {
        let fetched = fetch(
            setup.engine.pack(setup.quality).source,
            &setup.path,
            &mut |percent| self.send(Signal::Fetched(percent.min(99))),
        );
        self.send(match &fetched {
            Ok(()) => Signal::Fetched(100),
            Err(error) => Signal::Failed(clip(Chain(error))),
        });
        fetched.is_ok()
    }

    fn serve(&mut self, setup: &Setup<'_>, mut ears: Result<&mut dyn Ears, Line>) -> bool {
        self.commands.iter().any(|command| {
            let done = match (command, &mut ears) {
                (VoiceCmd::Start, Ok(ears)) => {
                    if self.voice.is_some() {
                        let _ = self.say(None);
                    }
                    self.record(&mut **ears, setup).map(|()| After::Stay)
                }
                (VoiceCmd::Open, Ok(ears)) => {
                    let after = self.converse(&mut **ears, setup);
                    self.send(Signal::Ears(false));
                    after
                }
                (VoiceCmd::Start | VoiceCmd::Open, Err(why)) => {
                    self.send(Signal::Failed(*why));
                    Ok(After::Stay)
                }
                (VoiceCmd::Say(words), _) => self.say(Some(&words)).map(|()| After::Stay),
                (VoiceCmd::Hush, _) if self.voice.is_some() => self.say(None).map(|()| After::Stay),
                (VoiceCmd::Fetch, _) if self.fetch(setup) => Ok(After::Reload),
                (VoiceCmd::Reload, _) => Ok(After::Reload),
                (VoiceCmd::Stop | VoiceCmd::Hush | VoiceCmd::Fetch, _) => Ok(After::Stay),
            };
            match done {
                Ok(after) => matches!(after, After::Reload),
                Err(error) => {
                    self.send(Signal::Failed(clip(Chain(&error))));
                    false
                }
            }
        })
    }
}

fn turn(home: &Path, booth: &mut Booth<'_>) -> Result<bool, StartError> {
    let text = settings::read(home, SETTINGS_FILE)?;
    let settings = Settings::parse(&text, home)?;
    let (engine, quality) = (settings.engine()?, settings.quality()?);
    let setup = Setup {
        engine,
        quality,
        path: settings.voice_model(engine, quality, home),
        preview: engine.previews() && settings.show_speech,
        words: settings.words.as_deref().unwrap_or_default(),
        wake: settings.wake_word.as_deref().unwrap_or_default(),
    };
    if !setup.path.exists() {
        return Ok(booth.serve(&setup, Err(clip(NO_SPEECH_MODEL))));
    }
    let served = with_ears(setup.engine, &setup.path, |ears| {
        booth.serve(&setup, Ok(ears))
    });
    Ok(match served {
        Ok(more) => more,
        Err(error) => booth.serve(&setup, Err(clip(Chain(&error)))),
    })
}

pub fn work(home: &Path, commands: &Receiver<VoiceCmd>, out: &UnboundedSender<Signal>) {
    let mut booth = Booth {
        commands,
        out,
        voice: None,
        audio: Vec::new(),
        text: String::new(),
        preview: Preview::default(),
    };
    while turn(home, &mut booth).unwrap_or_else(|error| {
        booth.send(Signal::Failed(clip(Chain(&error))));
        commands.iter().any(|command| command == VoiceCmd::Reload)
    }) {}
}
