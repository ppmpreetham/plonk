use std::{
    env,
    error::Error,
    fs,
    path::Path,
    thread::sleep,
    time::{Duration, Instant},
};

use plonk_voice::{Ears, Preview, VoiceError, config::SAMPLE_RATE, with_ears};

const TICK: Duration = Duration::from_millis(40);
const CHUNK: usize = SAMPLE_RATE as usize / 25;
const LENGTHS: [usize; 4] = [2, 5, 10, 20];

fn play(ears: &mut dyn Ears, audio: &[f32]) -> Result<(), VoiceError> {
    let (mut preview, start) = (Preview::default(), Instant::now());
    let (mut slowest, mut last) = (Duration::ZERO, Instant::now());
    (1..=audio.len().div_ceil(CHUNK)).try_for_each(|tick| {
        sleep((TICK * tick as u32).saturating_sub(start.elapsed()));
        slowest = slowest.max(last.elapsed());
        last = Instant::now();
        let so_far = &audio[..audio.len().min(tick * CHUNK)];
        if let Some(words) = preview.hear(ears, so_far)? {
            let at = so_far.len() as f32 / SAMPLE_RATE as f32;
            println!("{at:5.2} s  {:3} ms  {words}", last.elapsed().as_millis());
        }
        Ok::<_, VoiceError>(())
    })?;
    println!("the longest wait between two ticks was {slowest:?}");
    Ok(())
}

fn time(ears: &mut dyn Ears, audio: &[f32]) -> Result<(), VoiceError> {
    let mut text = String::new();
    LENGTHS
        .iter()
        .filter_map(|&seconds| Some((seconds, audio.get(..seconds * SAMPLE_RATE as usize)?)))
        .try_for_each(|(seconds, part)| {
            text.clear();
            let start = Instant::now();
            ears.hear(part, &mut text)?;
            println!("{seconds:2} s in one pass: {:?}", start.elapsed());
            Ok(())
        })
}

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
    with_ears(engine.parse()?, Path::new(model), |ears| {
        play(ears, &audio)?;
        time(ears, &audio)?;
        time(ears, &audio)
    })??;
    Ok(())
}
