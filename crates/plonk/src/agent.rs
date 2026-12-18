use std::{
    path::Path,
    sync::{atomic::Ordering, mpsc::Receiver},
    thread::sleep,
};

use futures::channel::mpsc::UnboundedSender;
use plonk_core::{Action, Event, Fault, Host, Rig, run};
use plonk_desktop::{Desk, DeskError, Manners, OS, Screen};
use plonk_model::{Model, ModelError, PROVIDERS, models};
use plonk_prefs::Cursor;
use thiserror::Error;

use super::{
    config::{CAPTURES_FOLDER, CLOSE_SETTLE, CONFIRM_TIMEOUT, KEYS_FILE, SETTINGS_FILE},
    settings::{self, Keys, Settings, StartError},
    signal::{Ask, Chain, Job, Listing, Phase, STOP, Signal, clip},
};

#[derive(Debug, Error)]
enum Trouble {
    #[error(transparent)]
    Desk(#[from] DeskError),
    #[error(transparent)]
    Turn(#[from] Fault),
    #[error(transparent)]
    Settings(#[from] StartError),
    #[error(transparent)]
    Model(#[from] ModelError),
}

struct Reporter<'w> {
    out: &'w UnboundedSender<Signal>,
    answers: &'w Receiver<bool>,
}

impl Reporter<'_> {
    fn send(&self, signal: Signal) {
        let _ = self.out.unbounded_send(signal);
    }
}

impl Host for Reporter<'_> {
    fn tell(&mut self, event: Event<'_>) {
        self.send(match event {
            Event::Looking(_) => Signal::Phase(Phase::Looking),
            Event::Thinking => Signal::Phase(Phase::Thinking),
            Event::Draft(so_far) => Signal::Draft(clip(so_far.lines().last().unwrap_or_default())),
            Event::Acting(action) => Signal::Step(clip(action)),
            Event::Would(action) => Signal::Step(clip(format_args!("would {action}"))),
            Event::Refused(line, why) => Signal::Step(clip(format_args!("skipped {line}: {why}"))),
            Event::Said(text) => Signal::Said(clip(text)),
            Event::Asked(text) | Event::Done(text) => Signal::Finished(clip(text)),
        });
    }

    fn allows(&mut self, action: &Action<'_>, why: &str) -> bool {
        self.answers.try_iter().for_each(drop);
        self.send(Signal::Confirm(clip(action), clip(why)));
        let allowed = self.answers.recv_timeout(CONFIRM_TIMEOUT).unwrap_or(false);
        self.send(Signal::Phase(Phase::Acting));
        allowed
    }

    fn stopped(&self) -> bool {
        STOP.load(Ordering::Relaxed)
    }
}

#[derive(Default)]
struct Bench {
    tools: Option<(Screen, Desk)>,
    reply: String,
}

fn attempt(
    ask: &Ask,
    bench: &mut Bench,
    model: &mut Model<'_>,
    host: &mut Reporter<'_>,
    (home, settings): (&Path, &Settings<'_>),
) -> Result<(), Trouble> {
    if ask.typed {
        sleep(CLOSE_SETTLE);
    }
    let (screen, desk) = match &mut bench.tools {
        Some(tools) => tools,
        tools @ None => tools.insert((Screen::primary()?, Desk::connect()?)),
    };
    desk.release(Manners {
        pastes: settings.paste,
        glides: settings.cursor()? != Cursor::Off,
        captures: home.join(CAPTURES_FOLDER),
    });
    let mut memory = settings.memory(home)?;
    let ran = run(
        &ask.goal,
        &mut Rig {
            eyes: screen,
            brain: model,
            hands: desk,
            host,
            memory: &mut memory,
            os: OS,
            mode: ask.mode,
            caution: ask.caution,
        },
        &mut bench.reply,
    );
    host.send(Signal::Recording(desk.is_recording()));
    if memory.is_changed() {
        settings::keep_memory(home, &memory)?;
    }
    Ok(ran?)
}

struct Post<'w> {
    home: &'w Path,
    vars: &'w [(String, String)],
    jobs: &'w Receiver<Job>,
}

impl Post<'_> {
    fn var(&self, name: &str) -> Option<&str> {
        self.vars
            .iter()
            .find(|(known, _)| known == name)
            .map(|(_, value)| value.as_str())
    }

    fn list(&self, place: u8, typed: &str, host: &Reporter<'_>) -> Result<(), Trouble> {
        let provider = PROVIDERS
            .get(usize::from(place))
            .ok_or(ModelError::NoModel)?;
        let kept = settings::read(self.home, KEYS_FILE)?;
        let keys = Keys::parse(&kept, self.home)?;
        let key = Some(typed)
            .filter(|typed| !typed.is_empty())
            .or_else(|| keys.get(provider.key_env))
            .or_else(|| self.var(provider.key_env));
        Ok(models(provider, key, &mut |id| {
            host.send(Signal::Listed(Listing::Model(clip(id))));
        })?)
    }

    fn until_reload(
        &self,
        host: &mut Reporter<'_>,
        mut run: impl FnMut(&Ask, &mut Reporter<'_>),
    ) -> bool {
        self.jobs.iter().any(|job| match job {
            Job::Reload => true,
            Job::Ask(ask) => {
                STOP.store(false, Ordering::Relaxed);
                run(&ask, host);
                false
            }
            Job::Models(place, typed) => {
                host.send(Signal::Listed(match self.list(place, typed.trim(), host) {
                    Ok(()) => Listing::End,
                    Err(trouble) => Listing::Failed(clip(Chain(&trouble))),
                }));
                false
            }
        })
    }

    fn serve(&self, host: &mut Reporter<'_>, bench: &mut Bench) -> Result<bool, Trouble> {
        let home = self.home;
        let (config, keys) = (
            settings::read(home, SETTINGS_FILE)?,
            settings::read(home, KEYS_FILE)?,
        );
        let (settings, keys) = (Settings::parse(&config, home)?, Keys::parse(&keys, home)?);
        let routes = settings.routes(|name| keys.get(name).or_else(|| self.var(name)))?;
        if let Some(main) = routes.first() {
            host.send(Signal::Model(clip(format_args!(
                "{}/{}",
                main.provider.id, main.model
            ))));
        }
        let mut model = Model::new(routes);
        Ok(self.until_reload(host, |ask, host| {
            let outcome = attempt(ask, bench, &mut model, host, (home, &settings));
            host.send(match outcome {
                Ok(()) => Signal::Phase(Phase::Idle),
                Err(trouble) => Signal::Failed(clip(Chain(&trouble))),
            });
        }))
    }
}

pub fn work(
    home: &Path,
    vars: &[(String, String)],
    jobs: &Receiver<Job>,
    answers: &Receiver<bool>,
    out: &UnboundedSender<Signal>,
) {
    let (post, mut host, mut bench) = (
        Post { home, vars, jobs },
        Reporter { out, answers },
        Bench::default(),
    );
    while post.serve(&mut host, &mut bench).unwrap_or_else(|trouble| {
        let why = clip(Chain(&trouble));
        host.send(Signal::NoModel(why));
        post.until_reload(&mut host, |_, host| host.send(Signal::Failed(why)))
    }) {}
}
