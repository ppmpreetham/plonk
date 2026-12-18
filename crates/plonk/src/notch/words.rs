use gpui::{
    Animation, AnimationExt, Context, Div, IntoElement, ParentElement, SharedString, Styled,
    Window, div, ease_out_quint, prelude::FluentBuilder, px, rgba,
};

use super::{Notch, text};
use crate::{
    config::{FRESH_TIME, GHOST, TYPE_STEP, TYPE_TICK},
    signal::{Goal, Phase},
    theme::{ink, is_calm},
};

fn byte_of(text: &str, count: usize) -> usize {
    text.char_indices()
        .nth(count)
        .map_or(text.len(), |(at, _)| at)
}

fn shared_start(old: &str, new: &str) -> usize {
    old.char_indices()
        .zip(new.chars())
        .take_while(|((_, was), is)| was == is)
        .last()
        .map_or(0, |((at, was), _)| at + was.len_utf8())
}

impl Notch {
    pub(super) fn is_hearing(&self) -> bool {
        !self.open
            && self.live.is_some()
            && matches!(self.phase, Phase::Listening | Phase::Transcribing)
    }

    pub(super) fn hearing(&mut self, words: &Goal, window: &Window, cx: &mut Context<Self>) {
        let old = self.live.take().unwrap_or_default();
        let (kept, was_done) = (shared_start(&old, words), self.shown >= old.chars().count());
        self.fresh = kept;
        self.shown = self.shown.min(words[..kept].chars().count());
        self.live = Some(text(words));
        if !self.prefs.looks.typing || is_calm() {
            self.shown = usize::MAX;
        } else if was_done {
            Self::type_on(window, cx);
        }
    }

    fn type_on(window: &Window, cx: &mut Context<Self>) {
        cx.spawn_in(window, async move |this, cx| {
            while this
                .update(cx, |notch, cx| {
                    let all = notch.live.as_deref().map_or(0, |live| live.chars().count());
                    notch.shown = notch.shown.saturating_add(TYPE_STEP).min(all);
                    cx.notify();
                    notch.shown < all
                })
                .unwrap_or(false)
            {
                cx.background_executor().timer(TYPE_TICK).await;
            }
        })
        .detach();
    }

    pub(super) fn words(&self) -> Div {
        let said = self.live.as_deref().unwrap_or_default();
        let said = &said[..byte_of(said, self.shown)];
        let (settled, newest) = said.split_at(self.fresh.min(said.len()));
        let blurs = self.prefs.looks.blur && !is_calm() && !newest.is_empty();
        let piece = |words: &str| div().flex_none().whitespace_nowrap().child(text(words));
        let line = div()
            .flex_grow_1()
            .flex_shrink_0()
            .flex()
            .justify_center()
            .child(piece(settled))
            .when(!blurs, |line| line.child(piece(newest)))
            .when(blurs, |line| line.child(self.focusing(text(newest))));
        div()
            .size_full()
            .px(px(18.0))
            .pb(px(8.0))
            .flex()
            .items_center()
            .justify_end()
            .overflow_hidden()
            .text_size(px(13.0))
            .text_color(rgba(ink()))
            .child(line)
    }

    fn focusing(&self, words: SharedString) -> impl IntoElement + use<> {
        let key = self.fresh;
        let come = || Animation::new(FRESH_TIME).with_easing(ease_out_quint());
        let ghost = |name: &'static str, side: f32, words: &SharedString| {
            div()
                .absolute()
                .top_0()
                .whitespace_nowrap()
                .child(super::shared(words))
                .with_animation((name, key), come(), move |ghost, at| {
                    ghost
                        .left(px(side * GHOST * (1.0 - at)))
                        .opacity(0.4 * (1.0 - at))
                })
        };
        div()
            .relative()
            .flex_none()
            .child(ghost("ghost-left", -1.0, &words))
            .child(ghost("ghost-right", 1.0, &words))
            .child(div().whitespace_nowrap().child(words).with_animation(
                ("fresh", key),
                come(),
                |fresh, at| fresh.opacity(0.25 + 0.75 * at),
            ))
    }
}

#[cfg(test)]
mod tests {
    use super::{byte_of, shared_start};

    #[test]
    fn new_words_start_where_the_old_ones_stop_matching() {
        assert_eq!(shared_start("open the", "open the door"), 8);
        assert_eq!(shared_start("open tha", "open the door"), 7);
        assert_eq!(shared_start("", "open"), 0);
        assert_eq!(shared_start("añb", "añc"), 3);
    }

    #[test]
    fn a_count_of_characters_is_a_byte_on_a_boundary() {
        assert_eq!(byte_of("añb", 2), 3);
        assert_eq!(byte_of("añb", 99), 4);
    }
}
