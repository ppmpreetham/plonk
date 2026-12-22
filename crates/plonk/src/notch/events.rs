use std::{mem, sync::atomic::Ordering};

use gpui::{Context, SharedString, Window};
use plonk_core::{Mode, is_stop};
use plonk_panel::Note;
use plonk_prefs::Talk;

use super::{Notch, Page, hearing_area, prefs::VoiceFile, text};
use crate::{
    config::{
        BARS, CHECKING, LATEST, NO_AGENT, NO_MODEL, NO_UPDATER, NO_VOICE, REDRAW_WAIT, WELCOME,
    },
    platform::{Front, fit, wake_frames},
    signal::{Ask, Goal, Item, Job, Key, Line, Phase, STOP, Signal, VoiceCmd, clip},
    update::{self, Wake},
};

impl Notch {
    pub(super) fn submit(&mut self, goal: Goal, typed: bool, mode: Mode, cx: &mut Context<Self>) {
        self.feed.clear();
        self.answer = None;
        (self.live, self.shown, self.fresh) = (None, 0, 0);
        self.phase = Phase::Looking;
        let sent = self.jobs.send(Job::Ask(Ask {
            goal,
            typed,
            mode,
            caution: self.caution,
        }));
        if sent.is_err() {
            self.fail(NO_AGENT);
        }
        self.follow_pointer(cx);
        cx.notify();
    }

    const fn at_rest(&self) -> Phase {
        if self.listening {
            Phase::Listening
        } else {
            Phase::Idle
        }
    }

    pub(super) fn fail(&mut self, why: &str) {
        self.phase = self.at_rest();
        self.live = None;
        self.answer = Some((text(why), true));
    }

    fn hear(&mut self, said: &Line) {
        self.answer = Some((text(said), false));
        self.feed_scroll.scroll_to_bottom();
        if self.prefs.speak {
            let _ = self.voice.send(VoiceCmd::Say(*said));
        }
    }

    pub(super) fn decide(&mut self, allow: bool, cx: &mut Context<Self>) {
        self.confirm = None;
        if self.answers.send(allow).is_err() {
            self.fail(NO_AGENT);
        }
        cx.notify();
    }

    pub(super) fn stop(&mut self, cx: &mut Context<Self>) {
        STOP.store(true, Ordering::Relaxed);
        let _ = self.voice.send(VoiceCmd::Hush);
        if self.confirm.is_some() {
            self.decide(false, cx);
        }
    }

    fn on_hotkey(&mut self, key: Key, down: bool, window: &mut Window, cx: &mut Context<Self>) {
        let holds = self.prefs.talk == Talk::Hold && !self.listening;
        match (key, down) {
            (Key::Talk, true) if self.is_busy() => self.stop(cx),
            (Key::Talk, true) if !holds => self.toggle_ears(),
            (Key::Talk, true) if self.phase == Phase::Idle => {
                self.listen(VoiceCmd::Start, Phase::Listening);
            }
            (Key::Talk, false) if holds && self.phase == Phase::Listening => {
                self.listen(VoiceCmd::Stop, Phase::Transcribing);
            }
            (Key::Ask, true) if self.open => self.set_open(false, window, cx),
            (Key::Ask, true) => self.ask(window, cx),
            _ => {}
        }
    }

    fn listen(&mut self, command: VoiceCmd, phase: Phase) {
        self.phase = phase;
        self.levels = [0.0; BARS];
        if self.voice.send(command).is_err() {
            self.fail(NO_VOICE);
        }
    }

    pub(super) fn toggle_ears(&mut self) {
        if self.listening {
            self.listen(VoiceCmd::Stop, Phase::Idle);
        } else {
            self.listen(VoiceCmd::Open, Phase::Listening);
        }
    }

    fn on_ears(&mut self, open: bool) {
        self.listening = open;
        self.show_flags();
        if !self.is_busy() {
            self.phase = self.at_rest();
            self.live = None;
        }
    }

    fn on_heard(&mut self, said: Goal, cx: &mut Context<Self>) {
        let busy = self.is_busy();
        if is_stop(&said) {
            self.stop(cx);
        } else if !said.is_empty() && !busy {
            return self.submit(said, false, self.mode, cx);
        }
        if !busy {
            self.phase = self.at_rest();
            self.live = None;
        }
    }

    fn greet(&mut self, why: &Line, window: &mut Window, cx: &mut Context<Self>) {
        if !mem::replace(&mut self.model, SharedString::new_static(NO_MODEL)).is_empty() {
            return self.fail(why);
        }
        self.answer = Some((SharedString::new_static(WELCOME), false));
        self.load(window, cx);
        self.page = Page::Settings;
        self.set_open(true, window, cx);
    }

    pub(super) fn more(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.front = Front::default();
        if self.open {
            self.set_open(false, window, cx);
        }
        let (notch, own) = (cx.weak_entity(), window.window_handle());
        plonk_panel::open(&self.home, cx, move |note, cx| {
            let _ = own.update(cx, |_, window, cx| {
                notch.update(cx, |notch, cx| {
                    match note {
                        Note::Changed => notch.reload(window, cx),
                        Note::CheckUpdates => notch.check_updates(window, cx),
                    }
                    cx.notify();
                })
            });
        });
    }

    pub(super) fn capture(&mut self, goal: &str, cx: &mut Context<Self>) {
        if !self.is_busy() {
            self.submit(clip(goal), false, Mode::Act, cx);
        }
    }

    pub(super) fn stop_film(&mut self, cx: &mut Context<Self>) {
        self.capture("record off", cx);
    }

    pub(super) fn flip_mode(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.mode = match self.mode {
            Mode::Act => Mode::DryRun,
            Mode::DryRun => Mode::Act,
        };
        self.apply(window, cx);
    }

    pub(super) fn install(&mut self, cx: &mut Context<Self>) {
        let Some(version) = self.update.take() else {
            return;
        };
        match update::install(&self.home, &version) {
            Ok(()) => cx.quit(),
            Err(error) => self.fail(&error.to_string()),
        }
    }

    pub(super) fn check_updates(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (said, failed) = if self.updates.send(Wake::Check).is_err() {
            (NO_UPDATER, true)
        } else {
            (CHECKING, false)
        };
        self.tell_update(SharedString::new_static(said), failed, window, cx);
    }

    fn is_checking(&self) -> bool {
        self.answer
            .as_ref()
            .is_some_and(|(said, _)| said == CHECKING)
    }

    fn tell_update(
        &mut self,
        said: SharedString,
        failed: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.answer = Some((said, failed));
        if self.page == Page::Settings {
            self.go(Page::Ask, window, cx);
        }
        if self.open {
            self.rearm(window, cx);
        } else {
            self.show(window, cx);
        }
        cx.notify();
    }

    fn on_tray(&mut self, item: Item, window: &mut Window, cx: &mut Context<Self>) {
        match item {
            Item::Open => self.ask(window, cx),
            Item::Listen => self.toggle_ears(),
            Item::Check => self.check_updates(window, cx),
            Item::More => self.more(window, cx),
            Item::Autostart => self.set_autostart(!self.prefs.autostart),
            Item::Speak => {
                self.prefs.speak = !self.prefs.speak;
                self.apply(window, cx);
            }
            Item::DryRun => self.flip_mode(window, cx),
            Item::Quit => cx.quit(),
        }
    }

    fn on_step(&mut self, line: &Line) {
        self.phase = Phase::Acting;
        self.live = None;
        if self.feed.is_full() {
            self.feed.remove(0);
        }
        self.feed.push(text(line));
        self.feed_scroll.scroll_to_bottom();
    }

    fn on_phase(&mut self, phase: Phase) {
        match phase {
            Phase::Idle => self.phase = self.at_rest(),
            Phase::Transcribing if self.is_busy() => {}
            phase => self.phase = phase,
        }
    }

    pub(super) fn on_signal(
        &mut self,
        signal: Signal,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let was_hearing = self.is_hearing();
        match signal {
            Signal::Phase(phase) => self.on_phase(phase),
            Signal::Level(level) => {
                self.levels.rotate_left(1);
                self.levels[BARS - 1] = level;
            }
            Signal::Draft(line) if line.trim().is_empty() => {}
            Signal::Draft(line) => self.live = Some(text(&line)),
            Signal::Step(line) => self.on_step(&line),
            Signal::Said(line) => self.hear(&line),
            Signal::Confirm(what, why) => {
                self.phase = Phase::Confirming;
                self.confirm = Some([text(&what), text(&why)]);
                self.show(window, cx);
            }
            Signal::Finished(line) => {
                self.phase = self.at_rest();
                self.live = None;
                if !line.is_empty() {
                    self.hear(&line);
                    self.show(window, cx);
                }
            }
            Signal::Failed(line) => {
                if matches!(self.prefs.voice, VoiceFile::Fetching(_)) {
                    self.fetched(None);
                }
                self.fail(&line);
                self.show(window, cx);
            }
            Signal::Hearing(_) if self.is_busy() => {}
            Signal::Hearing(words) => self.hearing(&words, window, cx),
            Signal::Heard(said) => self.on_heard(said, cx),
            Signal::Ears(open) => self.on_ears(open),
            Signal::Recording(on) => {
                self.recording = on;
                self.show_flags();
            }
            Signal::Update(version) => {
                self.update = Some(text(&version));
                if self.is_checking() {
                    let said = text(&clip::<80>(format_args!(
                        "plonk {version} is ready to install."
                    )));
                    self.tell_update(said, false, window, cx);
                }
            }
            Signal::Latest if self.is_checking() => {
                self.tell_update(SharedString::new_static(LATEST), false, window, cx);
            }
            Signal::UpdateFailed(why) if self.is_checking() => {
                self.tell_update(text(&why), true, window, cx);
            }
            Signal::Latest | Signal::UpdateFailed(_) => {}
            Signal::Hotkey(key, down) => self.on_hotkey(key, down, window, cx),
            Signal::Model(line) => {
                self.model = text(&line);
                self.answer = None;
            }
            Signal::NoModel(why) => self.greet(&why, window, cx),
            Signal::Fetched(percent) => self.fetched(Some(percent)),
            Signal::Listed(piece) => self.listed(piece),
            Signal::Tray(item) => self.on_tray(item, window, cx),
        }
        match (was_hearing, self.is_hearing()) {
            (false, true) => fit(window, hearing_area()),
            (true, false) => self.settle(window, cx),
            _ => {}
        }
        cx.notify();
        self.watch(window, cx);
    }

    fn watch(&self, window: &Window, cx: &mut Context<Self>) {
        let seen = self.drawn;
        cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(REDRAW_WAIT).await;
            let _ = this.update(cx, |notch, cx| {
                if notch.drawn == seen {
                    wake_frames(cx);
                    cx.notify();
                }
            });
        })
        .detach();
    }
}
