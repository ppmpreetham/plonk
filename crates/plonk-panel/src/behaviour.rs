use std::fs;

use gpui_kit::{
    AnyElement, Context, Entity, IntoElement, ParentElement, SharedString, Styled,
    component::{
        Icon, Sizable,
        button::Button,
        h_flex,
        select::Select,
        slider::{Slider, SliderState},
        switch::Switch,
    },
    div, px,
};
use plonk_core::Caution;
use plonk_prefs::{
    Flag,
    config::{CAPTURES_FOLDER, MEMORY_FILE},
    startup,
};

use super::{
    choice::Choices,
    config::{CONTROL_WIDTH, LINGER, MEMORY, SHORT_WIDTH},
    fields::Build,
    panel::Panel,
    row::{Group, Row},
};

pub struct BehaviourPart {
    caution: Entity<Choices>,
    linger: Entity<SliderState>,
    memory: Entity<SliderState>,
    startup: bool,
    startup_fault: Option<SharedString>,
}

impl BehaviourPart {
    pub fn new(build: &mut Build<'_, '_, '_>) -> Self {
        Self {
            caution: build.pick(
                build.values.caution().unwrap_or_default(),
                |panel, caution: Caution, _, cx| {
                    panel.write(cx, |settings| {
                        settings.caution = Some(caution.name().into());
                    });
                },
            ),
            linger: build.slide(build.values.linger(), LINGER, |settings, seconds| {
                settings.linger = Some(seconds);
            }),
            memory: build.slide(build.values.memory_limit(), MEMORY, |settings, bytes| {
                settings.memory = Some(bytes);
            }),
            startup: startup::is_on(),
            startup_fault: None,
        }
    }
}

fn slider(state: &Entity<SliderState>, shown: String) -> AnyElement {
    h_flex()
        .w(px(CONTROL_WIDTH))
        .gap_3()
        .child(div().flex_1().child(Slider::new(state)))
        .child(div().w(px(56.)).text_right().child(shown))
        .into_any_element()
}

impl Panel {
    fn start_at_login(&mut self, on: bool, cx: &mut Context<Self>) {
        let done = startup::set(on);
        self.behaviour.startup = startup::is_on();
        self.behaviour.startup_fault = (!done).then(|| "The system did not allow it".into());
        self.tell(cx);
        cx.notify();
    }

    fn forget(&mut self, cx: &mut Context<Self>) {
        let _ = fs::remove_file(self.home.join(MEMORY_FILE));
        cx.notify();
    }

    fn memory_row(&self, cx: &mut Context<Self>) -> Row {
        let kept = fs::read_to_string(self.home.join(MEMORY_FILE)).unwrap_or_default();
        let count = kept.lines().count();
        let note = match count {
            0 => "Nothing yet. Say \"remember\u{2026}\"".into(),
            1 => "1 fact".into(),
            count => format!("{count} facts"),
        };
        let limit = self.values.memory_limit();
        let shown = if limit == 0 {
            "Off".into()
        } else {
            format!("{}.{} kB", limit / 1000, limit % 1000 / 100)
        };
        let row = Row::new("Memory", note, slider(&self.behaviour.memory, shown));
        if count == 0 {
            return row;
        }
        row.below(
            h_flex()
                .gap_2()
                .child(
                    Button::new("see-memory")
                        .small()
                        .icon(Icon::empty().path("icons/notebook-pen.svg"))
                        .label("Edit")
                        .on_click(cx.listener(|panel, _, _, cx| panel.show_file(MEMORY_FILE, cx))),
                )
                .child(
                    Button::new("clear-memory")
                        .small()
                        .icon(Icon::empty().path("icons/trash.svg"))
                        .label("Forget all")
                        .on_click(cx.listener(|panel, _, _, cx| panel.forget(cx))),
                ),
        )
    }

    pub(super) fn behaviour_groups(&self, cx: &mut Context<Self>) -> Vec<Group> {
        let captures = Button::new("captures")
            .icon(Icon::empty().path("icons/folder-open.svg").small())
            .label("Open")
            .on_click(cx.listener(|panel, _, _, cx| panel.show_file(CAPTURES_FOLDER, cx)));
        let login = Switch::new("login")
            .checked(self.behaviour.startup)
            .accessibility_label("Start at login")
            .on_click(cx.listener(|panel, on: &bool, _, cx| panel.start_at_login(*on, cx)));
        vec![
            Group::new(vec![
                Row::new(
                    "Ask first",
                    self.values.caution().unwrap_or_default().note(),
                    Select::new(&self.behaviour.caution).w(px(SHORT_WIDTH)),
                ),
                self.flag_row(Flag::DryRun, cx),
                self.flag_row(Flag::Paste, cx),
                self.memory_row(cx),
                Row::new("Screenshots and videos", "", captures),
            ])
            .title("Acting"),
            Group::new(vec![
                Row::new("Start at login", "", login).fault(self.behaviour.startup_fault.as_ref()),
                self.flag_row(Flag::Update, cx),
                Row::new(
                    "Keep answers open",
                    "",
                    slider(
                        &self.behaviour.linger,
                        format!("{} s", self.values.linger()),
                    ),
                ),
            ])
            .title("Running"),
        ]
    }
}
