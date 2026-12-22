mod companion;
mod events;
mod input;
mod launch;
mod list;
mod menu;
mod pages;
mod parts;
mod prefs;
mod setup;
mod shape;
mod view;
mod words;

use std::{mem, path::Path, sync::mpsc::Sender, time::Duration};

use arrayvec::ArrayVec;
use futures::{StreamExt, stream::select_all};
use gpui::{
    AppContext, Context, Entity, Pixels, ScrollHandle, SharedString, Size, Subscription, Window,
    px, size,
};
use gpui_kit::component::input::{InputEvent, InputState};
use plonk_core::{Caution, Mode};

pub use launch::{Start, Wires, run};

use super::{
    config::{ACTIVE, BARS, CLOSE_SETTLE, EDGE, FEED, HEARING, OPEN, SETUP, WINDOW_SLACK},
    keys::Shortcuts,
    platform::{Front, RESIZES, fit},
    signal::{Job, Phase, VoiceCmd},
    tray::Tray,
    update::Wake,
};
use companion::Companion;
use menu::Menu;
use prefs::{KeyState, Offer, Prefs, VoiceFile};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Page {
    Ask,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Which {
    Ask,
    Model,
    Key,
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "each is one independent fact about the notch"
)]
pub struct Notch {
    jobs: Sender<Job>,
    voice: Sender<VoiceCmd>,
    answers: Sender<bool>,
    updates: Sender<Wake>,
    shortcuts: Shortcuts,
    _active: Subscription,
    home: Box<Path>,
    talk: SharedString,
    fields: [Entity<InputState>; 3],
    _inputs: [Subscription; 3],
    loaded: SharedString,
    page: Page,
    open: bool,
    hovered: bool,
    phase: Phase,
    feed: ArrayVec<SharedString, FEED>,
    live: Option<SharedString>,
    shown: usize,
    fresh: usize,
    feed_scroll: ScrollHandle,
    answer: Option<(SharedString, bool)>,
    confirm: Option<[SharedString; 2]>,
    levels: [f32; BARS],
    mode: Mode,
    caution: Caution,
    model: SharedString,
    prefs: Prefs,
    menu: Option<Menu>,
    over: Option<usize>,
    help: Option<&'static str>,
    models: Vec<SharedString>,
    offer: Offer,
    tray: Option<Tray>,
    active: bool,
    front: Front,
    ears: u64,
    listening: bool,
    recording: bool,
    update: Option<SharedString>,
    companion: Companion,
    visit: u32,
    drawn: u32,
}

#[expect(
    clippy::disallowed_methods,
    reason = "gpui elements own their text; this is a count bump, not a copy"
)]
fn shared(text: &SharedString) -> SharedString {
    text.clone()
}

fn text(line: &str) -> SharedString {
    SharedString::new(line)
}

fn area(open: bool, page: Page) -> Size<Pixels> {
    let wide = px(OPEN.0 + 2.0 * WINDOW_SLACK);
    match (open, page) {
        (true, Page::Settings) => size(wide, px(SETUP.1.max(menu::DEEPEST) + WINDOW_SLACK)),
        (true, Page::Ask) => size(wide, px(OPEN.1 + WINDOW_SLACK)),
        (false, _) if RESIZES => size(wide, px(ACTIVE.1 + EDGE)),
        (false, _) => size(px(ACTIVE.0 + 2.0 * EDGE), px(ACTIVE.1 + EDGE)),
    }
}

fn hearing_area() -> Size<Pixels> {
    let wide = if RESIZES {
        OPEN.0 + 2.0 * WINDOW_SLACK
    } else {
        HEARING.0 + 2.0 * EDGE
    };
    size(px(wide), px(HEARING.1 + EDGE))
}

impl Notch {
    fn new(wires: Wires, start: Start, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let Wires {
            jobs,
            voice,
            answers,
            updates,
            keys,
            tray,
            signals,
        } = wires;
        let mut signals = select_all(signals);
        cx.spawn_in(window, async move |this, cx| {
            while let Some(signal) = signals.next().await
                && this
                    .update_in(cx, |notch, window, cx| notch.on_signal(signal, window, cx))
                    .is_ok()
            {}
        })
        .detach();
        let [talk, ask] = &start.triggers;
        let (shortcuts, held) = Shortcuts::listen([talk, ask], keys);
        fit(window, area(false, Page::Ask));
        let fields = [false, false, true]
            .map(|masked| cx.new(|cx| InputState::new(window, cx).masked(masked)));
        let trouble = start.trouble.as_deref().or(held.err());
        let mut notch = Self {
            jobs,
            voice,
            answers,
            updates,
            answer: trouble.map(|why| (text(why), true)),
            shortcuts,
            _active: cx.observe_window_activation(window, Self::on_activation),
            home: start.home,
            talk: SharedString::default(),
            _inputs: [Which::Ask, Which::Model, Which::Key].map(|which| {
                cx.subscribe_in(
                    &fields[which as usize],
                    window,
                    move |notch, _, event: &InputEvent, window, cx| {
                        notch.on_input(which, event, window, cx);
                    },
                )
            }),
            fields,
            loaded: SharedString::default(),
            page: Page::Ask,
            open: false,
            hovered: false,
            phase: Phase::Idle,
            feed: ArrayVec::new(),
            live: None,
            shown: 0,
            fresh: 0,
            feed_scroll: ScrollHandle::new(),
            confirm: None,
            levels: [0.0; BARS],
            mode: start.mode,
            caution: start.caution,
            model: SharedString::default(),
            prefs: Prefs::default(),
            menu: None,
            over: None,
            help: None,
            models: Vec::new(),
            offer: Offer::default(),
            tray: None,
            active: false,
            front: Front::default(),
            ears: 0,
            listening: false,
            recording: false,
            update: None,
            companion: Companion::default(),
            visit: 0,
            drawn: 0,
        };
        notch.load(window, cx);
        notch.tray = Tray::new(notch.flags(), tray);
        notch
    }

    const fn is_busy(&self) -> bool {
        matches!(
            self.phase,
            Phase::Looking | Phase::Thinking | Phase::Acting | Phase::Confirming
        )
    }

    fn set_open(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.open && !open && self.page == Page::Settings {
            self.apply(window, cx);
        }
        self.open = open;
        self.visit = self.visit.wrapping_add(1);
        (self.menu, self.help) = (None, None);
        if open {
            fit(window, area(true, self.page));
        } else {
            if window.is_window_active() {
                self.front.restore();
            }
            self.page = Page::Ask;
            self.settle(window, cx);
        }
        cx.notify();
    }

    pub(super) fn settle(&self, window: &Window, cx: &mut Context<Self>) {
        self.after(CLOSE_SETTLE, window, cx, |notch, window, _| {
            if !notch.is_hearing() {
                fit(window, area(notch.open, notch.page));
            }
        });
    }

    fn go(&mut self, page: Page, window: &mut Window, cx: &mut Context<Self>) {
        (self.menu, self.help) = (None, None);
        match (self.page, page) {
            (Page::Ask, Page::Settings) => {
                self.load(window, cx);
                fit(window, area(self.open, page));
            }
            (Page::Settings, Page::Ask) => {
                self.apply(window, cx);
                self.settle(window, cx);
            }
            _ => {}
        }
        self.page = page;
        let first = match page {
            Page::Ask => Which::Ask,
            Page::Settings if self.prefs.key == KeyState::Missing => Which::Key,
            Page::Settings => Which::Model,
        };
        self.focus(first, window, cx);
        cx.notify();
    }

    fn ask(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.front.note();
        self.set_open(true, window, cx);
        window.activate_window();
        self.go(Page::Ask, window, cx);
    }

    fn show(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.open {
            self.set_open(true, window, cx);
            self.linger(window, cx);
        }
    }

    fn rearm(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.visit = self.visit.wrapping_add(1);
        self.linger(window, cx);
    }

    fn linger(&self, window: &Window, cx: &mut Context<Self>) {
        self.after(self.prefs.linger, window, cx, |notch, window, cx| {
            if !notch.hovered && notch.confirm.is_none() && !window.is_window_active() {
                notch.set_open(false, window, cx);
            }
        });
    }

    fn after(
        &self,
        delay: Duration,
        window: &Window,
        cx: &mut Context<Self>,
        then: impl FnOnce(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) {
        let visit = self.visit;
        cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(delay).await;
            let _ = this.update_in(cx, |notch, window, cx| {
                if notch.visit == visit {
                    then(notch, window, cx);
                }
            });
        })
        .detach();
    }

    fn on_activation(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (was_active, busy) = (
            mem::replace(&mut self.active, window.is_window_active()),
            self.confirm.is_some() || matches!(self.prefs.voice, VoiceFile::Fetching(_)),
        );
        if self.open && was_active && !self.active && !busy {
            self.set_open(false, window, cx);
        }
    }
}
