use std::time::Duration;

use gpui_kit::{Context, Keystroke, Window};

use plonk_prefs::Flag;

use super::{
    error::PanelError,
    hotkeys::Which,
    model::Listing,
    panel::Panel,
    picker::{Picker, Tone},
    voice::Download,
};

const SETTLE: Duration = Duration::from_millis(400);

impl Panel {
    pub(super) fn demo(&mut self, demo: &str, window: &mut Window, cx: &mut Context<Self>) {
        match demo {
            "" => {}
            "faults" => {
                self.fault = Some("cannot write the settings file".into());
                self.hotkeys.faults = [PanelError::Hotkey, PanelError::SameHotkey]
                    .map(|error| Some(error.to_string().into()));
                self.model.key_fault = Some(PanelError::EmptyKey.to_string().into());
                self.model.fallback_fault = Some(PanelError::Provider.to_string().into());
                self.model.listing = Listing::Failed("anthropic answered 401".into());
                self.appearance.fault = Some(PanelError::Colour.to_string().into());
                self.voice.download = Download::Failed("the download stopped".into());
            }
            "download" => self.voice.download = Download::Running(42),
            "writes" => {
                self.turn(Flag::Speak, true, cx);
                self.turn(Flag::ShowSpeech, false, cx);
                self.theme_chosen("paper", None, window, cx);
                self.keep_tint(Tone::Accent, 0x00ff_9f0a, window, cx);
            }
            "picker" => {
                self.appearance.picker = Some(Picker::new(Tone::Accent, 0x000a_84ff));
                self.search
                    .update(cx, |search, cx| search.set_value("accent", window, cx));
            }
            "catch" => {
                self.catch(Which::Talk, window, cx);
                cx.spawn_in(window, async move |_, cx| {
                    for keys in ["k", "ctrl-shift-k"] {
                        cx.background_executor().timer(SETTLE).await;
                        let _ = cx.update(|window, cx| {
                            if let Ok(stroke) = Keystroke::parse(keys) {
                                window.dispatch_keystroke(stroke, cx);
                            }
                        });
                    }
                })
                .detach();
            }
            "library" => {
                self.family_chosen("tokyonight".into(), window, cx);
                self.search
                    .update(cx, |search, cx| search.set_value("library", window, cx));
            }
            "menu" => cx
                .spawn_in(window, async move |panel, cx| {
                    cx.background_executor().timer(SETTLE).await;
                    let _ = panel.update_in(cx, |panel, window, cx| {
                        panel
                            .model
                            .provider
                            .update(cx, |list, cx| list.focus(window, cx));
                    });
                    cx.background_executor().timer(SETTLE).await;
                    let _ = cx.update(|window, cx| {
                        if let Ok(down) = Keystroke::parse("down") {
                            window.dispatch_keystroke(down, cx);
                        }
                    });
                })
                .detach(),
            words => self
                .search
                .update(cx, |search, cx| search.set_value(words, window, cx)),
        }
    }
}
