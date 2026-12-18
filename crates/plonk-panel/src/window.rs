use std::{borrow::Cow, path::Path};

use gpui_kit::{
    AnyWindowHandle, App, AppContext, AssetSource, Bounds, Global, Result, SharedString,
    TitlebarOptions, WindowBounds, WindowOptions,
    assets::{Assets, icon_assets},
    component::TitleBar,
    px, size,
};

use super::{
    config::{HEIGHT, LOGO, LOGO_FILE, MIN_HEIGHT, MIN_WIDTH, TITLE, WIDTH},
    panel::{Note, Notify, Panel},
    section::Section,
};

#[derive(Default)]
struct Shown {
    window: Option<AnyWindowHandle>,
    opening: bool,
}

impl Global for Shown {}

icon_assets!(
    Icons,
    [
        AudioLines,
        BookOpen,
        Camera,
        Check,
        CircleAlert,
        CircleCheck,
        CircleStop,
        Download,
        Eye,
        FolderOpen,
        Hand,
        Info,
        KeyRound,
        Keyboard,
        List,
        LogIn,
        Mic,
        MousePointer2,
        MousePointerClick,
        NotebookPen,
        Palette,
        Pipette,
        Power,
        Settings,
        Shield,
        ShieldCheck,
        ShieldOff,
        SlidersHorizontal,
        Sparkles,
        Square,
        Trash,
        Video,
        Volume2,
        X
    ]
);

struct Shelf;

impl AssetSource for Shelf {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if path == LOGO {
            Ok(Some(LOGO_FILE.into()))
        } else {
            Icons
                .load(path)
                .transpose()
                .or_else(|| Assets.load(path).transpose())
                .transpose()
        }
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        Assets.list(path)
    }
}

#[must_use]
pub fn assets() -> impl AssetSource {
    Shelf
}

pub fn init(cx: &mut App) {
    gpui_kit::init(cx);
    gpui_kit::base::set_popups_beyond_window(false, cx);
    cx.set_global(Shown::default());
}

pub fn open(home: &Path, cx: &mut App, changed: impl Fn(Note, &mut App) + 'static) {
    show(home, cx, Box::new(changed), (Section::ALL[0], ""), WIDTH);
}

#[doc(hidden)]
pub fn preview(
    home: &Path,
    (section, demo, width): (&str, &'static str, f32),
    cx: &mut App,
    changed: impl Fn(Note, &mut App) + 'static,
) {
    let state = (section.parse().unwrap_or_default(), demo);
    show(home, cx, Box::new(changed), state, width);
}

fn raise(cx: &mut App) -> bool {
    let shown = cx.default_global::<Shown>();
    if shown.opening {
        return true;
    }
    shown.window.is_some_and(|window| {
        window
            .update(cx, |_, window, _| window.activate_window())
            .is_ok()
    })
}

fn show(
    home: &Path,
    cx: &mut App,
    changed: Notify,
    (section, demo): (Section, &'static str),
    width: f32,
) {
    if raise(cx) {
        return;
    }
    let home = home.to_path_buf();
    let bounds = Bounds::centered(None, size(px(width), px(HEIGHT)), cx);
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(px(MIN_WIDTH), px(MIN_HEIGHT))),
        titlebar: Some(TitlebarOptions {
            title: Some(TITLE.into()),
            ..TitleBar::title_bar_options()
        }),
        ..TitleBar::window_options()
    };
    cx.default_global::<Shown>().opening = true;
    let opened = gpui_kit::open_window(options, cx, move |window, cx| {
        cx.set_global(Shown {
            window: Some(window.window_handle()),
            opening: false,
        });
        cx.new(|cx| {
            let mut panel = Panel::new(home, changed, section, window, cx);
            panel.demo(demo, window, cx);
            panel
        })
    });
    cx.spawn(async move |cx| {
        if opened.await.is_err() {
            cx.update(|cx| cx.set_global(Shown::default()));
        }
    })
    .detach();
}
