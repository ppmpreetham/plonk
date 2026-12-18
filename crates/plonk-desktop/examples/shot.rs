use std::{env, error::Error, fs};

use plonk_core::Eyes;
use plonk_desktop::Screen;

fn main() -> Result<(), Box<dyn Error>> {
    let path = env::args()
        .nth(1)
        .ok_or("give the path of the jpeg to write")?;
    let mut screen = Screen::primary()?;
    let shot = screen.look()?;
    fs::write(&path, shot.jpeg)?;
    println!(
        "{}x{} px, {} bytes, {path}",
        shot.width,
        shot.height,
        shot.jpeg.len()
    );
    Ok(())
}
