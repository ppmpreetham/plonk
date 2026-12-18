use std::{path::Path, sync::mpsc::Sender};

use futures::channel::mpsc::{UnboundedReceiver, UnboundedSender};
use gpui::{
    App, AppContext, WindowBackgroundAppearance, WindowBounds, WindowKind, WindowOptions, bounds,
    point, px,
};
use plonk_core::{Caution, Mode};

use super::{Notch, Page, area};
use crate::{
    config::SECOND_WAKE,
    platform::{RESIZES, wake_frames},
    signal::{Job, Line, Signal, VoiceCmd},
    update::Wake,
};

pub struct Wires {
    pub jobs: Sender<Job>,
    pub voice: Sender<VoiceCmd>,
    pub answers: Sender<bool>,
    pub updates: Sender<Wake>,
    pub keys: UnboundedSender<Signal>,
    pub tray: UnboundedSender<Signal>,
    pub signals: [UnboundedReceiver<Signal>; 5],
}

pub struct Start {
    pub home: Box<Path>,
    pub triggers: [Line; 2],
    pub mode: Mode,
    pub caution: Caution,
    pub trouble: Option<Line>,
}

pub fn run(wires: Wires, start: Start) {
    let app = gpui_platform::application().with_assets(plonk_panel::assets());
    app.run(move |cx: &mut App| {
        plonk_panel::init(cx);
        let size = if RESIZES {
            area(false, Page::Ask)
        } else {
            area(true, Page::Settings)
        };
        let origin = cx.primary_display().map_or_else(
            || point(px(0.0), px(0.0)),
            |display| {
                let screen = display.bounds();
                point(screen.center().x - size.width / 2.0, screen.top())
            },
        );
        let opened = cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds(origin, size))),
                titlebar: None,
                focus: false,
                show: true,
                kind: WindowKind::PopUp,
                is_movable: false,
                is_resizable: false,
                is_minimizable: false,
                inactive_frame_interval: None,
                window_background: WindowBackgroundAppearance::Transparent,
                ..WindowOptions::default()
            },
            move |window, cx| cx.new(|cx| Notch::new(wires, start, window, cx)),
        );
        cx.spawn(async move |cx| {
            let opened = opened.await;
            cx.update(|cx| match opened {
                Ok(_) => wake_frames(cx),
                Err(_) => cx.quit(),
            });
            cx.background_executor().timer(SECOND_WAKE).await;
            cx.update(wake_frames);
        })
        .detach();
    });
}
