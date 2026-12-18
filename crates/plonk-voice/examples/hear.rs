use std::{env, error::Error, fs, path::Path, time::Instant};

use plonk_voice::with_ears;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    let [engine, model, wav] = args.as_slice() else {
        return Err("give the engine, the model file and the wav file".into());
    };
    let bytes = fs::read(wav)?;
    let audio: Vec<f32> = bytes
        .get(44..)
        .unwrap_or_default()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| f32::from(i16::from_le_bytes(*pair)) / 32768.0)
        .collect();
    let (mut text, start) = (String::new(), Instant::now());
    with_ears(engine.parse()?, Path::new(model), |ears| {
        ears.hear(&audio, &mut text)
    })??;
    println!(
        "{:.1} s of audio in {:?}: {text}",
        audio.len() as f32 / 16000.0,
        start.elapsed()
    );
    Ok(())
}
