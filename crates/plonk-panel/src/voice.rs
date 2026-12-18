use std::{
    path::PathBuf,
    sync::mpsc::{Receiver, TryRecvError, channel},
};

use gpui_kit::{
    AnyElement, AppContext, Context, Entity, IntoElement, ParentElement, SharedString, Styled,
    component::{
        ActiveTheme, Icon, Sizable,
        button::{Button, ButtonVariants},
        h_flex,
        input::{Input, InputState},
        progress::Progress,
        select::Select,
    },
    div, px,
};
use plonk_fetch::fetch;
use plonk_prefs::{Flag, Settings, Talk};
use plonk_voice::{Engine, Quality};

use super::{
    choice::{Choice, Choices, index},
    config::{CONTROL_WIDTH, POLL, SHORT_WIDTH, SMALL_TEXT},
    fields::Build,
    panel::Panel,
    row::{Group, Row},
};

pub enum Download {
    Idle,
    Running(u8),
    Failed(SharedString),
}

enum Step {
    Percent(u8),
    Done(Result<(), String>),
}

pub struct VoicePart {
    engine: Entity<Choices>,
    quality: Entity<Choices>,
    talk: Entity<Choices>,
    wake: Entity<InputState>,
    words: Entity<InputState>,
    pub download: Download,
}

fn chosen(settings: &Settings<'_>) -> (Engine, Quality) {
    (
        settings.engine().unwrap_or_default(),
        settings.quality().unwrap_or_default(),
    )
}

fn sized(engine: Engine) -> Vec<Choice> {
    Quality::ALL
        .iter()
        .map(|quality| {
            let size = format!("{} MB", engine.pack(*quality).megabytes);
            Choice::new(quality.name(), quality.title(), size)
        })
        .collect()
}

fn written(words: &str) -> Option<std::borrow::Cow<'static, str>> {
    (!words.is_empty()).then(|| words.to_owned().into())
}

impl VoicePart {
    pub fn new(build: &mut Build<'_, '_, '_>) -> Self {
        let (engine, quality) = chosen(build.values);
        let (wake, words) = (
            build.values.wake_word.as_deref().unwrap_or_default(),
            build.values.words.as_deref().unwrap_or_default(),
        );
        Self {
            engine: build.pick(engine, |panel, engine: Engine, window, cx| {
                panel.voice.download = Download::Idle;
                panel.write(cx, |settings| settings.voice = Some(engine.name().into()));
                let quality = index(chosen(&panel.values).1);
                panel.voice.quality.update(cx, |list, cx| {
                    list.set_items(Choice::searchable(sized(engine)), window, cx);
                    list.set_selected_index(Some(quality), window, cx);
                });
            }),
            quality: build.list(sized(engine), Some(index(quality)), |panel, word, _, cx| {
                let word = word.to_string();
                panel.voice.download = Download::Idle;
                panel.write(cx, |settings| settings.voice_quality = Some(word.into()));
            }),
            talk: build.pick(
                build.values.talk().unwrap_or_default(),
                |panel, talk: Talk, _, cx| {
                    panel.write(cx, |settings| settings.talk = Some(talk.name().into()));
                },
            ),
            wake: build.field(wake, "None", |panel, words, _, cx| {
                panel.write(cx, |settings| settings.wake_word = written(words));
            }),
            words: build.field(
                words,
                "Saoirse, gee pee you eye = GPUI",
                |panel, words, _, cx| {
                    panel.write(cx, |settings| settings.words = written(words));
                },
            ),
            download: Download::Idle,
        }
    }
}

impl Panel {
    fn voice_path(&self) -> PathBuf {
        let (engine, quality) = chosen(&self.values);
        self.values.voice_model(engine, quality, &self.home)
    }

    fn download(&mut self, cx: &mut Context<Self>) {
        let (engine, quality) = chosen(&self.values);
        let (source, path) = (engine.pack(quality).source, self.voice_path());
        let (say, steps) = channel();
        self.voice.download = Download::Running(0);
        cx.notify();
        cx.background_spawn(async move {
            let done = fetch(source, &path, &mut |percent| {
                let _ = say.send(Step::Percent(percent));
            });
            let _ = say.send(Step::Done(done.map_err(|error| error.to_string())));
        })
        .detach();
        cx.spawn(async move |panel, cx| {
            let mut running = true;
            while running {
                cx.background_executor().timer(POLL).await;
                let shown = panel.update(cx, |panel, cx| panel.downloaded(&steps, cx));
                running = shown.unwrap_or(false);
            }
        })
        .detach();
    }

    fn downloaded(&mut self, steps: &Receiver<Step>, cx: &mut Context<Self>) -> bool {
        cx.notify();
        loop {
            match steps.try_recv() {
                Ok(Step::Percent(percent)) => self.voice.download = Download::Running(percent),
                Ok(Step::Done(Ok(()))) => {
                    self.voice.download = Download::Idle;
                    self.tell(cx);
                    return false;
                }
                Ok(Step::Done(Err(why))) => {
                    self.voice.download = Download::Failed(why.into());
                    return false;
                }
                Err(TryRecvError::Empty) => return true,
                Err(TryRecvError::Disconnected) => {
                    self.voice.download = Download::Failed("The download stopped".into());
                    return false;
                }
            }
        }
    }

    fn pack(&self, cx: &mut Context<Self>) -> (AnyElement, Option<&SharedString>) {
        let (engine, quality) = chosen(&self.values);
        let size = engine.pack(quality).megabytes;
        if let Download::Running(percent) = self.voice.download {
            let bar = h_flex()
                .w(px(CONTROL_WIDTH))
                .gap_3()
                .child(
                    Progress::new("pack-progress")
                        .value(f32::from(percent))
                        .flex_1(),
                )
                .child(
                    div()
                        .w(px(36.))
                        .text_right()
                        .text_size(px(SMALL_TEXT))
                        .child(format!("{percent}%")),
                );
            return (bar.into_any_element(), None);
        }
        if self.voice_path().is_file() {
            let ready = Icon::empty()
                .path("icons/circle-check.svg")
                .text_color(cx.theme().success);
            return (ready.into_any_element(), None);
        }
        let get = Button::new("get-pack")
            .primary()
            .icon(Icon::empty().path("icons/download.svg").small())
            .label(format!("{size} MB"))
            .on_click(cx.listener(|panel, _, _, cx| panel.download(cx)));
        let fault = match &self.voice.download {
            Download::Failed(why) => Some(why),
            _ => None,
        };
        (get.into_any_element(), fault)
    }

    pub(super) fn voice_groups(&self, cx: &mut Context<Self>) -> Vec<Group> {
        let (pack, fault) = self.pack(cx);
        let own = self.values.voice_model.as_deref().unwrap_or_default();
        vec![
            Group::new(vec![
                Row::new(
                    "Engine",
                    "",
                    Select::new(&self.voice.engine).w(px(CONTROL_WIDTH)),
                ),
                Row::new(
                    "Quality",
                    "",
                    Select::new(&self.voice.quality).w(px(SHORT_WIDTH)),
                ),
                Row::new("Speech model", own.to_owned(), pack).fault(fault),
            ])
            .title("Ears"),
            Group::new(vec![
                Row::new(
                    "Talk key",
                    self.values.talk().unwrap_or_default().note(),
                    Select::new(&self.voice.talk).w(px(SHORT_WIDTH)),
                ),
                Row::new(
                    "Wake word",
                    "Say it first while plonk keeps listening",
                    Input::new(&self.voice.wake).w(px(SHORT_WIDTH)),
                ),
                Row::new(
                    "Your words",
                    "Names it should spell right, or heard = written",
                    Input::new(&self.voice.words).w(px(CONTROL_WIDTH)),
                ),
                self.flag_row(Flag::ShowSpeech, cx),
                self.flag_row(Flag::Speak, cx),
            ])
            .title("Talking"),
        ]
    }
}
