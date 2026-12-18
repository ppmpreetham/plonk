use std::{env, path::PathBuf};

use plonk_panel::{assets, config::WIDTH, init, preview};

fn main() {
    let Some(home) = env::var_os("PLONK_HOME").map(PathBuf::from) else {
        eprintln!("set PLONK_HOME to a folder for the settings");
        return;
    };
    let section = env::var("PANEL_SECTION").unwrap_or_default();
    let demo: &'static str = env::var("PANEL_DEMO").unwrap_or_default().leak();
    let width = env::var("PANEL_WIDTH")
        .ok()
        .and_then(|width| width.parse().ok())
        .unwrap_or(WIDTH);
    gpui_kit::application()
        .with_assets(assets())
        .run(move |cx| {
            init(cx);
            preview(&home, (&section, demo, width), cx, |_, _| {
                eprintln!("written");
            });
        });
}
