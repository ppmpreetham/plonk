use std::{error::Error, thread::sleep, time::Duration};

use plonk_voice::{Idle, Mic};

fn main() -> Result<(), Box<dyn Error>> {
    let (mut audio, mut mic) = (Vec::new(), Mic::<Idle>::default().record()?);
    let loudest = (0..10)
        .map(|_| {
            sleep(Duration::from_millis(100));
            mic.drain(&mut audio)
        })
        .fold(0.0, f32::max);
    drop(mic.stop(&mut audio));
    println!(
        "{} samples at 16 kHz, loudest reading {loudest:.4}",
        audio.len()
    );
    Ok(())
}
