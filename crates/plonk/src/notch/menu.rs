use gpui::{App, Context, SharedString, Window};
use plonk_model::PROVIDERS;
use plonk_voice::{Engine, Quality};

use super::{
    Notch, Which,
    prefs::{KeyState, Offer},
    setup::ROW,
    shared, text,
};
use crate::{
    config::{CHOICE, CLOSED, MENU_ROWS, MODELS, PADDING},
    signal::{Job, Listing, clip},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Menu {
    Provider,
    Model,
    Engine,
    Quality,
}

impl Menu {
    pub const ALL: [Self; 4] = [Self::Provider, Self::Model, Self::Engine, Self::Quality];

    pub(super) const fn top(self) -> f32 {
        let row = match self {
            Self::Provider | Self::Model => 0.0,
            Self::Engine | Self::Quality => 2.0,
        };
        row * (ROW.0 + ROW.1) + ROW.0 + 4.0
    }
}

pub(super) const INSET: f32 = 4.0;

pub(super) const DEEPEST: f32 =
    CLOSED.1 + Menu::Provider.top() + MENU_ROWS as f32 * CHOICE + 2.0 * INSET + PADDING;

impl Notch {
    pub(super) fn drop_down(&mut self, menu: Menu, cx: &App) {
        self.menu = (self.menu != Some(menu)).then_some(menu);
        self.over = None;
        if self.menu != Some(Menu::Model) {
            return;
        }
        self.models.clear();
        self.offer = Offer::Asking;
        let key = clip(self.typed(Which::Key, cx).trim());
        let place = u8::try_from(self.prefs.provider).unwrap_or(u8::MAX);
        if self.jobs.send(Job::Models(place, key)).is_err() {
            self.offer = Offer::Failed("the agent is not running".into());
        }
    }

    pub(super) fn listed(&mut self, piece: Listing) {
        match (piece, &self.offer) {
            (Listing::Model(id), Offer::Asking) if self.models.len() < MODELS => {
                self.models.push(text(&id));
            }
            (Listing::End, Offer::Asking) => self.offer = Offer::Idle,
            (Listing::Failed(why), Offer::Asking) => self.offer = Offer::Failed(text(&why)),
            _ => {}
        }
    }

    pub(super) fn pick(
        &mut self,
        menu: Menu,
        line: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match menu {
            Menu::Provider => {
                self.prefs.provider = line.min(PROVIDERS.len() - 1);
                self.prefs.edits.model = true;
                self.offer = Offer::Idle;
                self.models.clear();
                self.put(Which::Model, "", window, cx);
                self.put(Which::Key, "", window, cx);
            }
            Menu::Model => {
                let id = line
                    .checked_sub(1)
                    .and_then(|at| self.shown_models(cx).nth(at))
                    .map(shared)
                    .unwrap_or_default();
                self.put(Which::Model, &id, window, cx);
                self.prefs.edits.model = true;
            }
            Menu::Engine => {
                self.prefs.engine = Engine::ALL[line.min(Engine::ALL.len() - 1)];
                self.prefs.edits.voice = true;
            }
            Menu::Quality => {
                self.prefs.quality = Quality::ALL[line.min(Quality::ALL.len() - 1)];
                self.prefs.edits.voice = true;
            }
        }
        self.refresh();
        self.menu = None;
    }

    fn shown_models(&self, cx: &App) -> impl Iterator<Item = &SharedString> {
        let typed = self.typed(Which::Model, cx);
        let wanted = typed.trim().to_ascii_lowercase();
        let all = wanted.is_empty() || self.models.iter().any(|id| id.as_ref() == typed.trim());
        self.models
            .iter()
            .filter(move |id| all || id.to_ascii_lowercase().contains(&wanted))
    }

    pub(super) fn lines(&self, menu: Menu, cx: &App) -> Vec<(SharedString, SharedString, bool)> {
        let prefs = &self.prefs;
        match menu {
            Menu::Provider => PROVIDERS
                .iter()
                .zip(&prefs.keys)
                .enumerate()
                .map(|(at, (provider, key))| {
                    let remark = match key {
                        KeyState::Missing => "",
                        KeyState::Kept => "key saved",
                        KeyState::Unneeded => "on this computer",
                    };
                    (provider.id.into(), remark.into(), at == prefs.provider)
                })
                .collect(),
            Menu::Model => {
                let typed = self.typed(Which::Model, cx);
                let typed = typed.trim();
                let usual = (
                    prefs.provider().model.into(),
                    "default".into(),
                    typed.is_empty(),
                );
                [usual]
                    .into_iter()
                    .chain(
                        self.shown_models(cx)
                            .map(|id| (shared(id), "".into(), id.as_ref() == typed)),
                    )
                    .collect()
            }
            Menu::Engine => Engine::ALL
                .iter()
                .map(|engine| {
                    (
                        engine.title().into(),
                        engine.note().into(),
                        *engine == prefs.engine,
                    )
                })
                .collect(),
            Menu::Quality => Quality::ALL
                .iter()
                .map(|quality| {
                    let megabytes = prefs.engine.pack(*quality).megabytes;
                    (
                        quality.title().into(),
                        format!("{megabytes} MB").into(),
                        *quality == prefs.quality,
                    )
                })
                .collect(),
        }
    }

    pub(super) fn menu_height(&self, menu: Menu, cx: &App) -> f32 {
        let lines = match menu {
            Menu::Provider => PROVIDERS.len(),
            Menu::Model => {
                1 + self.shown_models(cx).count() + usize::from(self.offer != Offer::Idle)
            }
            Menu::Engine | Menu::Quality => 2,
        };
        lines.min(MENU_ROWS) as f32 * CHOICE + 2.0 * INSET
    }

    pub(super) fn menu_reach(&self, cx: &App) -> f32 {
        self.menu.map_or(0.0, |menu| {
            menu.top() + self.menu_height(menu, cx) + PADDING
        })
    }
}
