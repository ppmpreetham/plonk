use std::{error::Error, time::Instant};

use plonk_desktop::Screen;

fn main() -> Result<(), Box<dyn Error>> {
    let mut screen = Screen::primary()?;
    let started = Instant::now();
    let outline = screen.outline();
    let took = started.elapsed();
    print!("{outline}");
    println!(
        "{} controls, {} bytes, read in {took:?}",
        outline.lines().count(),
        outline.len()
    );
    Ok(())
}
