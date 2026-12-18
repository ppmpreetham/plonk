use std::{env, error::Error, fs, path::Path};

use plonk_voice::{Gate, Heard, after_wake, config::LEAD_SAMPLES, with_ears};

const TICK: usize = 640;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    let [engine, model, wake, wavs @ ..] = args.as_slice() else {
        return Err("give the engine, the model file, the wake word and wav files".into());
    };
    let mut audio = vec![0.001_f32; TICK * 30];
    for wav in wavs {
        let bytes = fs::read(wav)?;
        let pairs = bytes.get(44..).unwrap_or_default().as_chunks::<2>().0;
        audio.extend(
            pairs
                .iter()
                .map(|pair| f32::from(i16::from_le_bytes(*pair)) / 32768.0),
        );
        audio.resize(audio.len() + TICK * 40, 0.001);
    }
    with_ears(engine.parse()?, Path::new(model), |ears| {
        let (mut gate, mut kept, mut text) = (Gate::default(), Vec::new(), String::new());
        audio.chunks(TICK).try_for_each(|tick| {
            kept.extend_from_slice(tick);
            let power = tick.iter().map(|sample| sample * sample).sum::<f32>();
            match gate.hear((power / tick.len() as f32).sqrt()) {
                Heard::Talking => {}
                Heard::Quiet => {
                    let old = kept.len().saturating_sub(LEAD_SAMPLES);
                    kept.drain(..old);
                }
                Heard::Over => {
                    text.clear();
                    ears.hear(&kept, &mut text)?;
                    println!("{text:?} -> {:?}", after_wake(&text, wake));
                    kept.clear();
                }
            }
            Ok(())
        })
    })?
    .map_err(|error: plonk_voice::VoiceError| error.into())
}
