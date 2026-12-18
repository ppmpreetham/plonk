use std::path::Path;

use gpui_kit::{
    AppContext, Context, Entity, SharedString, Window,
    component::{
        IndexPath,
        input::{InputEvent, InputState},
    },
};
use plonk_model::{PROVIDERS, Provider, t3_origin, t3_sign_in};
use plonk_prefs::{config::KEYS_FILE, read};

use super::{
    check::fallback,
    choice::{Choice, Choices},
    config::AUTOMATIC,
    fields::Build,
    panel::Panel,
    store::{KeySource, join, keep_key, key_source, split},
};

pub enum Listing {
    Idle,
    Asking,
    Known,
    Failed(SharedString),
}

pub struct ModelPart {
    pub provider: Entity<Choices>,
    pub model: Entity<InputState>,
    pub key: Entity<InputState>,
    pub fallback: Entity<InputState>,
    pub list: Entity<Choices>,
    pub listing: Listing,
    pub sources: Vec<KeySource>,
    pub key_fault: Option<SharedString>,
    pub signing: bool,
    pub fallback_fault: Option<SharedString>,
}

fn sources(home: &Path) -> Vec<KeySource> {
    let keys = read(home, KEYS_FILE).unwrap_or_default();
    PROVIDERS
        .iter()
        .map(|provider| key_source(&keys, home, provider.key_env, provider.is_local()))
        .collect()
}

fn providers(sources: &[KeySource]) -> Vec<Choice> {
    let known = PROVIDERS.iter().zip(sources).map(|(provider, source)| {
        let note = match source {
            KeySource::File | KeySource::Environment => "\u{2713}",
            KeySource::Local => "local",
            KeySource::Missing => "",
        };
        Choice::new(provider.id, provider.id, note)
    });
    let first = Choice::new("", AUTOMATIC, "");
    [first].into_iter().chain(known).collect()
}

fn position(id: &str) -> Option<usize> {
    PROVIDERS
        .iter()
        .position(|provider| provider.id.eq_ignore_ascii_case(id))
}

fn place(id: &str) -> IndexPath {
    IndexPath::new(position(id).map_or(0, |at| at + 1))
}

fn hint(provider: Option<&Provider<'static>>) -> &'static str {
    provider.map_or("", |known| known.model)
}

impl ModelPart {
    pub fn new(build: &mut Build<'_, '_, '_>) -> Self {
        let sources = sources(build.home);
        let (id, model) = split(build.values.model.as_deref().unwrap_or_default());
        let known = position(id).map(|at| &PROVIDERS[at]);
        let second = build.values.fallback.as_deref().unwrap_or_default();
        let window = &mut *build.window;
        let secret = build.cx.new(|cx| InputState::new(window, cx).masked(true));
        build
            .watch
            .push(build.cx.subscribe_in(&secret, window, Panel::key_typed));
        Self {
            provider: build.list(
                providers(&sources),
                Some(place(id)),
                |panel, id, window, cx| panel.provider_chosen(id, window, cx),
            ),
            model: build.field(model, hint(known), |panel, model, _, cx| {
                panel.save_model(&panel.provider_id(), model, cx);
            }),
            key: secret,
            fallback: build.field(second, "provider/model", |panel, words, _, cx| {
                panel.fallback_typed(words, cx);
            }),
            list: build.list(Vec::new(), None, |panel, id, window, cx| {
                let id = super::choice::copy(id);
                panel
                    .model
                    .model
                    .update(cx, |model, cx| model.set_value(id, window, cx));
            }),
            listing: Listing::Idle,
            sources,
            key_fault: None,
            fallback_fault: None,
            signing: false,
        }
    }
}

impl Panel {
    pub(super) fn provider_id(&self) -> String {
        split(self.values.model.as_deref().unwrap_or_default())
            .0
            .into()
    }

    fn position(&self) -> Option<usize> {
        position(split(self.values.model.as_deref().unwrap_or_default()).0)
    }

    pub(super) fn provider(&self) -> Option<&'static Provider<'static>> {
        self.position().map(|at| &PROVIDERS[at])
    }

    pub(super) fn key_source(&self) -> Option<KeySource> {
        self.position()
            .and_then(|at| self.model.sources.get(at).copied())
    }

    fn save_model(&mut self, provider: &str, model: &str, cx: &mut Context<Self>) {
        let spec = join(provider, model);
        if spec.as_deref() != self.values.model.as_deref() {
            self.write(cx, |settings| settings.model = spec.map(Into::into));
        }
    }

    fn provider_chosen(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.save_model(id, "", cx);
        let hint = hint(self.provider());
        self.model.model.update(cx, |model, cx| {
            model.set_value("", window, cx);
            model.set_placeholder(hint, window, cx);
        });
        self.model
            .key
            .update(cx, |secret, cx| secret.set_value("", window, cx));
        self.model.listing = Listing::Idle;
        self.model.key_fault = None;
        if !matches!(self.key_source(), None | Some(KeySource::Missing)) {
            self.list_models(window, cx);
        }
        cx.notify();
    }

    fn key_typed(
        &mut self,
        _: &Entity<InputState>,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            InputEvent::PressEnter { .. } => self.keep_key(window, cx),
            InputEvent::Change => {
                self.model.key_fault = None;
                cx.notify();
            }
            _ => {}
        }
    }

    pub(super) fn keep_key(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(provider) = self.provider() else {
            return;
        };
        let secret = self.model.key.read(cx).value();
        match keep_key(&self.home, provider.key_env, &secret) {
            Ok(()) => {
                self.model.key_fault = None;
                self.model
                    .key
                    .update(cx, |secret, cx| secret.set_value("", window, cx));
                self.model.sources = sources(&self.home);
                let items = Choice::searchable(providers(&self.model.sources));
                self.model.provider.update(cx, |list, cx| {
                    list.set_items(items, window, cx);
                    list.set_selected_index(Some(place(provider.id)), window, cx);
                });
                self.tell(cx);
                self.list_models(window, cx);
            }
            Err(error) => self.model.key_fault = Some(error.to_string().into()),
        }
        cx.notify();
    }

    pub(super) fn sign_in(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(provider) = self.provider() else {
            return;
        };
        self.model.signing = true;
        self.model.key_fault = None;
        cx.notify();
        let signed = cx.background_spawn(async move {
            let base = t3_origin().ok_or_else(|| "Open T3 Code first".to_owned())?;
            t3_sign_in(&base, &mut |url| {
                let _ = open::that_detached(url);
            })
            .map_err(|error| error.to_string())
        });
        cx.spawn_in(window, async move |panel, cx| {
            let signed = signed.await;
            let _ = panel.update_in(cx, |panel, window, cx| {
                panel.model.signing = false;
                let kept = signed.and_then(|token| {
                    keep_key(&panel.home, provider.key_env, &token)
                        .map_err(|error| error.to_string())
                });
                match kept {
                    Ok(()) => {
                        panel.model.sources = sources(&panel.home);
                        panel.tell(cx);
                        panel.list_models(window, cx);
                    }
                    Err(why) => panel.model.key_fault = Some(why.into()),
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn fallback_typed(&mut self, words: &str, cx: &mut Context<Self>) {
        match fallback(words) {
            Ok(()) => {
                self.model.fallback_fault = None;
                let spec = (!words.is_empty()).then(|| words.to_owned().into());
                self.write(cx, |settings| settings.fallback = spec);
            }
            Err(error) => {
                self.model.fallback_fault = Some(error.to_string().into());
                cx.notify();
            }
        }
    }
}
