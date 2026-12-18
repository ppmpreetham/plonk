use gpui_kit::{
    AppContext, Context, Entity, InteractiveElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, Window,
    component::{
        ActiveTheme, Icon, Sizable, h_flex,
        input::{Input, InputState},
        select::Select,
    },
    div,
    prelude::FluentBuilder,
    px,
};
use plonk_prefs::{
    Cursor, Finish, Flag, SKINS, colour::parse, config::KIT_FAMILIES, kit::download,
};

use super::{
    choice::{Choices, copy, index, names, place},
    config::{ACCENTS, SHORT_WIDTH},
    error::PanelError,
    fields::Build,
    look::{hue, ink_on},
    panel::Panel,
    picker::{Picker, Tone},
    row::{Group, Row},
    swatch::{Swatch, family},
};

pub struct AppearancePart {
    tints: [Entity<InputState>; 2],
    pub fault: Option<SharedString>,
    pub picker: Option<Picker>,
    finish: Entity<Choices>,
    cursor: Entity<Choices>,
    family: Entity<Choices>,
    kit: Vec<Swatch>,
}

pub fn hex(colour: u32) -> String {
    format!("#{colour:06x}")
}

impl AppearancePart {
    pub fn new(build: &mut Build<'_, '_, '_>) -> Self {
        let look = build.values.look(build.home);
        let known = build.values.theme().split_once('/').map(|(name, _)| name);
        let kit = known
            .map(|name| family(build.home, name))
            .unwrap_or_default();
        let tint = |tone| {
            move |panel: &mut Panel, words: &str, window: &mut Window, cx: &mut Context<Panel>| {
                panel.tint_typed(tone, words, window, cx);
            }
        };
        Self {
            tints: [
                build.field(&hex(look.accent), "#rrggbb", tint(Tone::Accent)),
                build.field(&hex(look.palette.notch), "#rrggbb", tint(Tone::Ground)),
            ],
            fault: None,
            picker: None,
            finish: build.pick(look.finish, |panel, finish: Finish, _, cx| {
                panel.write(cx, |settings| settings.finish = Some(finish.name().into()));
                panel.dress(cx);
            }),
            cursor: build.pick(
                build.values.cursor().unwrap_or_default(),
                |panel, cursor: Cursor, _, cx| {
                    panel.write(cx, |settings| settings.cursor = Some(cursor.name().into()));
                },
            ),
            family: build.list(
                names(&KIT_FAMILIES),
                known.and_then(|known| place(&KIT_FAMILIES, known)),
                |panel, name, window, cx| panel.family_chosen(copy(name), window, cx),
            ),
            kit,
        }
    }
}

impl Panel {
    pub(super) fn theme_chosen(
        &mut self,
        id: &str,
        accent: Option<u32>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.write(cx, |settings| {
            settings.theme = Some(id.to_owned().into());
            settings.accent = accent.map(|accent| hex(accent).into());
            (settings.ground, settings.finish) = (None, None);
        });
        self.appearance.picker = None;
        self.show_look(window, cx);
    }

    fn show_look(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.dress(cx);
        let look = self.values.look(&self.home);
        let shown = [look.accent, look.palette.notch];
        self.appearance
            .tints
            .iter()
            .zip(shown)
            .for_each(|(field, colour)| {
                let words = hex(colour);
                field.update(cx, |field, cx| {
                    if parse(&field.value()) != Some(colour) {
                        field.set_value(words, window, cx);
                    }
                });
            });
        let finish = index(look.finish);
        self.appearance.finish.update(cx, |list, cx| {
            list.set_selected_index(Some(finish), window, cx);
        });
    }

    pub(super) fn tint(&mut self, tone: Tone, colour: u32) {
        let written = Some(hex(colour).into());
        match tone {
            Tone::Accent => self.values.accent = written,
            Tone::Ground => self.values.ground = written,
        }
    }

    pub(super) fn keep_tint(
        &mut self,
        tone: Tone,
        colour: u32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.appearance.fault = None;
        self.write(cx, |settings| {
            let written = Some(hex(colour).into());
            match tone {
                Tone::Accent => settings.accent = written,
                Tone::Ground => settings.ground = written,
            }
        });
        if let Some(picker) = &mut self.appearance.picker
            && picker.tone == tone
            && picker.colour() != colour
        {
            *picker = Picker::new(tone, colour);
        }
        self.show_look(window, cx);
    }

    fn tint_typed(&mut self, tone: Tone, words: &str, window: &mut Window, cx: &mut Context<Self>) {
        let look = self.values.look(&self.home);
        let now = match tone {
            Tone::Accent => look.accent,
            Tone::Ground => look.palette.notch,
        };
        match parse(words) {
            Some(colour) if colour == now => self.appearance.fault = None,
            Some(colour) => self.keep_tint(tone, colour, window, cx),
            None => self.appearance.fault = Some(PanelError::Colour.to_string().into()),
        }
        cx.notify();
    }

    pub(super) fn family_chosen(
        &mut self,
        name: SharedString,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let home = self.home.as_path().to_owned();
        self.appearance.fault = None;
        let got = cx.background_spawn(async move {
            download(&home, &name)
                .map(|()| family(&home, &name))
                .map_err(|error| error.to_string())
        });
        cx.spawn_in(window, async move |panel, cx| {
            let got = got.await;
            let _ = panel.update(cx, |panel, cx| {
                match got {
                    Ok(kit) => panel.appearance.kit = kit,
                    Err(why) => panel.appearance.fault = Some(why.into()),
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn tint_row(&self, tone: Tone, title: &'static str, cx: &mut Context<Self>) -> Row {
        let look = self.values.look(&self.home);
        let colour = match tone {
            Tone::Accent => look.accent,
            Tone::Ground => look.palette.notch,
        };
        let open = self.appearance.picker.filter(|picker| picker.tone == tone);
        let line = cx.theme().border;
        let well = div()
            .id(title)
            .size(px(30.))
            .rounded(px(8.))
            .border_1()
            .border_color(line)
            .bg(hue(colour))
            .cursor_pointer()
            .hover(|well| well.opacity(0.85))
            .on_click(cx.listener(move |panel, _, _, cx| {
                panel.appearance.picker = match panel.appearance.picker {
                    Some(picker) if picker.tone == tone => None,
                    _ => Some(Picker::new(tone, colour)),
                };
                cx.notify();
            }))
            .flex()
            .items_center()
            .justify_center()
            .child(
                Icon::empty()
                    .path("icons/pipette.svg")
                    .small()
                    .text_color(ink_on(colour)),
            );
        let control = h_flex()
            .gap_2()
            .child(well)
            .child(Input::new(&self.appearance.tints[tone as usize]).w(px(SHORT_WIDTH - 38.)));
        let row = Row::new(title, "", control);
        match open {
            Some(picker) => row.below(h_flex().justify_center().child(Self::ring(picker, cx))),
            None => row,
        }
    }

    pub(super) fn appearance_groups(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<Group> {
        let skins = SKINS
            .iter()
            .map(|skin| Swatch {
                id: skin.name.into(),
                title: skin.title.into(),
                palette: skin.palette,
                accent: skin.accent,
                own: true,
            })
            .map(|swatch| self.swatch(&swatch, window, cx))
            .collect::<Vec<_>>();
        let kit = self
            .appearance
            .kit
            .iter()
            .map(|swatch| self.swatch(swatch, window, cx))
            .collect::<Vec<_>>();
        let dots = ACCENTS
            .into_iter()
            .map(|colour| self.dot(colour, window, cx))
            .collect::<Vec<_>>();
        let cards = |cards| h_flex().flex_wrap().gap_1().children(cards);
        let library = Row::new(
            "Library",
            "",
            Select::new(&self.appearance.family)
                .w(px(SHORT_WIDTH))
                .placeholder("Get a theme")
                .search_placeholder("Search"),
        )
        .fault(self.appearance.fault.as_ref());
        let library = if kit.is_empty() {
            library
        } else {
            library.below(cards(kit))
        };
        vec![
            Group::new(vec![
                Row::new("Theme", "", div()).below(cards(skins)),
                library,
            ]),
            Group::new(vec![
                self.tint_row(Tone::Accent, "Accent", cx)
                    .when(self.appearance.picker.is_none(), |row| {
                        row.below(h_flex().flex_wrap().gap_1().children(dots))
                    }),
                self.tint_row(Tone::Ground, "Notch", cx),
                Row::new(
                    "Finish",
                    self.values.look(&self.home).finish.note(),
                    Select::new(&self.appearance.finish).w(px(SHORT_WIDTH)),
                ),
            ])
            .title("Colour"),
            Group::new(vec![
                Row::new(
                    "Cursor effect",
                    self.values.cursor().unwrap_or_default().note(),
                    Select::new(&self.appearance.cursor).w(px(SHORT_WIDTH)),
                ),
                self.flag_row(Flag::TextBlur, cx),
                self.flag_row(Flag::TextTyping, cx),
                self.flag_row(Flag::ReduceMotion, cx),
            ])
            .title("Motion"),
        ]
    }
}
