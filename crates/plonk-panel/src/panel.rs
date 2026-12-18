use std::{fs, path::PathBuf};

use gpui_kit::{
    Animation, AnimationExt, AnyElement, App, AppContext, Context, Entity, FontWeight,
    InteractiveElement, IntoElement, ParentElement, Render, SharedString, Styled, Subscription,
    Window,
    component::{
        ActiveTheme, TitleBar,
        input::{InputEvent, InputState},
        scroll::ScrollableElement,
        v_flex,
    },
    div,
    prelude::FluentBuilder,
    px,
};
use plonk_prefs::Settings;

use super::{
    appearance::AppearancePart,
    behaviour::BehaviourPart,
    choice::copy,
    config::{GROUP_RADIUS, HEADING, PAGE_ENTER, PAGE_RISE, PAGE_WIDTH, SMALL_TEXT, TEXT, TITLE},
    fields::Build,
    hotkeys::HotkeysPart,
    look::{apply, glide},
    model::ModelPart,
    row::Group,
    section::Section,
    store::{change, load},
    voice::VoicePart,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Note {
    Changed,
    CheckUpdates,
}

pub type Notify = Box<dyn Fn(Note, &mut App)>;

pub struct Panel {
    pub(super) home: PathBuf,
    changed: Notify,
    pub(super) section: Section,
    pub(super) values: Settings<'static>,
    pub(super) fault: Option<SharedString>,
    pub(super) search: Entity<InputState>,
    pub(super) model: ModelPart,
    pub(super) voice: VoicePart,
    pub(super) behaviour: BehaviourPart,
    pub(super) appearance: AppearancePart,
    pub(super) hotkeys: HotkeysPart,
    _watch: Vec<Subscription>,
}

impl Panel {
    pub fn new(
        home: PathBuf,
        changed: Notify,
        section: Section,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let (values, fault) = match load(&home) {
            Ok(values) => (values, None),
            Err(error) => (Settings::default(), Some(error.to_string().into())),
        };
        let mut watch = Vec::new();
        let search = cx.new(|cx| InputState::new(window, cx).placeholder("Search"));
        watch.push(cx.subscribe_in(&search, window, |_, _, event, _, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        }));
        let mut build = Build {
            values: &values,
            home: &home,
            window,
            cx,
            watch: &mut watch,
        };
        let panel = Self {
            model: ModelPart::new(&mut build),
            voice: VoicePart::new(&mut build),
            behaviour: BehaviourPart::new(&mut build),
            appearance: AppearancePart::new(&mut build),
            hotkeys: HotkeysPart::new(build.cx),
            home,
            changed,
            section,
            values,
            fault,
            search,
            _watch: watch,
        };
        panel.dress(cx);
        panel
    }

    pub(super) fn dress(&self, cx: &mut App) {
        apply(&self.values.look(&self.home), cx);
    }

    pub(super) fn write(
        &mut self,
        cx: &mut Context<Self>,
        edit: impl FnOnce(&mut Settings<'static>),
    ) {
        match change(&self.home, edit) {
            Ok(values) => {
                (self.values, self.fault) = (values, None);
                self.tell(cx);
            }
            Err(error) => self.fault = Some(error.to_string().into()),
        }
        cx.notify();
    }

    pub(super) fn save(&mut self, cx: &mut Context<Self>) {
        let (linger, memory) = (self.values.linger, self.values.memory);
        self.write(cx, |settings| {
            (settings.linger, settings.memory) = (linger, memory);
        });
    }

    pub(super) fn show_file(&mut self, name: &str, cx: &mut Context<Self>) {
        let path = self.home.join(name);
        let opened = if path.extension().is_none() {
            fs::create_dir_all(&path)
        } else {
            Ok(())
        }
        .and_then(|()| open::that_detached(&path));
        self.fault = opened.err().map(|error| error.to_string().into());
        cx.notify();
    }

    pub(super) fn tell(&self, cx: &mut App) {
        (self.changed)(Note::Changed, cx);
    }

    pub(super) fn check_updates(&self, cx: &mut App) {
        (self.changed)(Note::CheckUpdates, cx);
    }

    pub(super) fn go(&mut self, section: Section, window: &mut Window, cx: &mut Context<Self>) {
        self.section = section;
        self.search
            .update(cx, |search, cx| search.set_value("", window, cx));
        cx.notify();
    }

    fn groups(&self, section: Section, window: &mut Window, cx: &mut Context<Self>) -> Vec<Group> {
        match section {
            Section::Model => self.model_groups(cx),
            Section::Voice => self.voice_groups(cx),
            Section::Behaviour => self.behaviour_groups(cx),
            Section::Appearance => self.appearance_groups(window, cx),
            Section::Hotkeys => self.hotkey_groups(cx),
            Section::About => Self::about_groups(cx),
        }
    }

    fn warning(fault: &SharedString, cx: &App) -> impl IntoElement + use<> {
        let danger = cx.theme().danger;
        div()
            .px_4()
            .py_3()
            .rounded(px(GROUP_RADIUS))
            .border_1()
            .border_color(danger.opacity(0.4))
            .bg(danger.opacity(0.1))
            .text_size(px(SMALL_TEXT))
            .child(copy(fault))
    }

    fn pane(&self, query: &str, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let (id, heading, groups) = if query.is_empty() {
            let section = self.section;
            (
                section.name(),
                section.title(),
                self.groups(section, window, cx),
            )
        } else {
            let found = Section::ALL
                .iter()
                .flat_map(|section| self.groups(*section, window, cx))
                .filter_map(|group| group.only(query))
                .collect();
            ("search", "Search", found)
        };
        let nothing = groups.is_empty();
        let page = v_flex()
            .relative()
            .w_full()
            .max_w(px(PAGE_WIDTH))
            .mx_auto()
            .px_8()
            .pt_6()
            .pb_10()
            .gap_5()
            .child(
                div()
                    .text_size(px(HEADING))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(heading),
            )
            .when_some(self.fault.as_ref(), |page, fault| {
                page.child(Self::warning(fault, cx))
            })
            .children(groups.into_iter().map(|group| group.render(cx)))
            .when(nothing, |page| {
                page.child(
                    div()
                        .text_color(cx.theme().muted_foreground)
                        .child("Nothing found"),
                )
            });
        let page = if cx.reduce_motion() {
            page.into_any_element()
        } else {
            page.with_animation(
                id,
                Animation::new(PAGE_ENTER).with_easing(glide()),
                |page, shown| page.opacity(shown).top(px((1. - shown) * PAGE_RISE)),
            )
            .into_any_element()
        };
        div()
            .id(id)
            .flex_1()
            .min_w_0()
            .h_full()
            .overflow_y_scrollbar()
            .child(page)
            .into_any_element()
    }
}

impl Render for Panel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let query = self.search.read(cx).value().trim().to_lowercase();
        let side = self.side(&query, window, cx).into_any_element();
        let pane = self.pane(&query, window, cx);
        v_flex()
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .text_size(px(TEXT))
            .child(
                TitleBar::new().child(
                    div()
                        .text_size(px(SMALL_TEXT))
                        .text_color(cx.theme().muted_foreground)
                        .child(TITLE),
                ),
            )
            .child(div().flex().flex_1().min_h_0().child(side).child(pane))
    }
}
