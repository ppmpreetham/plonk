use std::{path::Path, str::FromStr};

use gpui_kit::{
    AppContext, Context, Entity, SharedString, Subscription, Window,
    component::{
        IndexPath,
        input::{InputEvent, InputState},
        select::SelectState,
        slider::{SliderEvent, SliderState},
        switch::Switch,
    },
};
use plonk_core::Named;
use plonk_prefs::{Flag, Settings};

use super::{
    choice::{Choice, Choices, Chosen, index, named},
    panel::Panel,
    row::Row,
};

pub struct Build<'b, 'w, 'c> {
    pub values: &'b Settings<'static>,
    pub home: &'b Path,
    pub window: &'w mut Window,
    pub cx: &'b mut Context<'c, Panel>,
    pub watch: &'b mut Vec<Subscription>,
}

impl Build<'_, '_, '_> {
    pub fn field(
        &mut self,
        now: &str,
        hint: impl Into<SharedString>,
        typed: impl Fn(&mut Panel, &str, &mut Window, &mut Context<Panel>) + 'static,
    ) -> Entity<InputState> {
        let window = &mut *self.window;
        let field = self.cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(hint)
                .default_value(now.to_owned())
        });
        self.watch.push(self.cx.subscribe_in(
            &field,
            window,
            move |panel, field, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::Change) {
                    let words = field.read(cx).value();
                    typed(panel, words.trim(), window, cx);
                }
            },
        ));
        field
    }

    pub fn list(
        &mut self,
        items: Vec<Choice>,
        now: Option<IndexPath>,
        chosen: impl Fn(&mut Panel, &SharedString, &mut Window, &mut Context<Panel>) + 'static,
    ) -> Entity<Choices> {
        let (window, long) = (&mut *self.window, items.len() > 8);
        let list = self.cx.new(|cx| {
            SelectState::new(Choice::searchable(items), now, window, cx).searchable(long)
        });
        self.watch.push(self.cx.subscribe_in(
            &list,
            window,
            move |panel, _, event: &Chosen, window, cx| {
                if let Chosen::Confirm(Some(word)) = event {
                    chosen(panel, word, window, cx);
                }
            },
        ));
        list
    }

    pub fn pick<T: Named + FromStr>(
        &mut self,
        now: T,
        chosen: impl Fn(&mut Panel, T, &mut Window, &mut Context<Panel>) + 'static,
    ) -> Entity<Choices> {
        self.list(
            named::<T>(),
            Some(index(now)),
            move |panel, word, window, cx| {
                if let Ok(value) = word.parse() {
                    chosen(panel, value, window, cx);
                }
            },
        )
    }

    pub fn slide(
        &mut self,
        now: u16,
        (min, max, step): (u16, u16, u16),
        put: impl Fn(&mut Settings<'static>, u16) + Copy + 'static,
    ) -> Entity<SliderState> {
        let slider = self.cx.new(|_| {
            SliderState::new()
                .min(f32::from(min))
                .max(f32::from(max))
                .step(f32::from(step))
                .default_value(f32::from(now.clamp(min, max)))
        });
        self.watch.push(self.cx.subscribe_in(
            &slider,
            self.window,
            move |panel, _, event: &SliderEvent, _, cx| {
                let (SliderEvent::Change(value) | SliderEvent::Release(value)) = event;
                let value = value.end().round() as u16;
                put(&mut panel.values, value);
                if matches!(event, SliderEvent::Release(_)) {
                    panel.save(cx);
                }
                cx.notify();
            },
        ));
        slider
    }
}

impl Panel {
    pub(super) fn turn(&mut self, flag: Flag, on: bool, cx: &mut Context<Self>) {
        self.write(cx, |settings| settings.turn(flag, on));
        self.dress(cx);
    }

    pub(super) fn flag_row(&self, flag: Flag, cx: &mut Context<Self>) -> Row {
        Row::new(
            flag.title(),
            flag.note(),
            Switch::new(flag.title())
                .checked(self.values.is_on(flag))
                .accessibility_label(flag.title())
                .on_click(cx.listener(move |panel, on: &bool, _, cx| panel.turn(flag, *on, cx))),
        )
    }
}
