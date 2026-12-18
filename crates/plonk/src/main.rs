#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]

mod agent;
mod config;
mod keys;
mod notch;
mod platform;
mod settings;
mod signal;
mod theme;
mod tray;
mod update;
mod voice;

use std::{env, path::Path, sync::mpsc::channel, thread};

use futures::channel::mpsc::unbounded;
use miette::Result;
use plonk_core::{Caution, Mode};
use plonk_model::PROVIDERS;

use config::{ASK_KEY, SETTINGS_FILE, TALK_KEY};
use notch::{Start, Wires};
use settings::{Settings, StartError};
use signal::{Chain, clip};

fn is_ours(name: &str) -> bool {
    name.starts_with("PLONK_") || PROVIDERS.iter().any(|known| known.key_env == name)
}

fn start(home: &Path) -> Result<Start, StartError> {
    let text = settings::read(home, SETTINGS_FILE)?;
    let settings = Settings::parse(&text, home)?;
    Ok(Start {
        home: home.into(),
        triggers: settings.triggers()?.map(clip),
        mode: settings.mode(),
        caution: settings.caution()?,
        trouble: None,
    })
}

fn main() -> Result<()> {
    let home = settings::home()?;
    let start = start(&home).unwrap_or_else(|error| Start {
        home: home.as_path().into(),
        triggers: [TALK_KEY, ASK_KEY].map(clip),
        mode: Mode::default(),
        caution: Caution::default(),
        trouble: Some(clip(Chain(&error))),
    });
    let vars: Vec<(String, String)> = env::vars().filter(|(name, _)| is_ours(name)).collect();
    let ((jobs, jobs_in), (answers, answers_in), (voice, voice_in)) =
        (channel(), channel(), channel());
    let ((from_agent, agent_signals), (from_voice, voice_signals)) = (unbounded(), unbounded());
    let ((from_updater, update_signals), (quit, quitting)) = (unbounded(), channel::<()>());
    let ((keys, key_signals), (tray, tray_signals)) = (unbounded(), unbounded());
    let (home, vars) = (home.as_path(), vars.as_slice());
    thread::scope(|scope| {
        scope.spawn(move || agent::work(home, vars, &jobs_in, &answers_in, &from_agent));
        scope.spawn(move || voice::work(home, &voice_in, &from_voice));
        scope.spawn(move || update::work(home, &quitting, &from_updater));
        notch::run(
            Wires {
                jobs,
                voice,
                answers,
                keys,
                tray,
                signals: [
                    agent_signals,
                    voice_signals,
                    update_signals,
                    key_signals,
                    tray_signals,
                ],
            },
            start,
        );
        drop(quit);
    });
    Ok(())
}
