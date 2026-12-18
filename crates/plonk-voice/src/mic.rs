use std::sync::mpsc::{Receiver, SyncSender, sync_channel};

use arrayvec::ArrayVec;
use cpal::{
    FromSample, Sample, SampleFormat, SizedSample, Stream, SupportedStreamConfig,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};

use super::{
    config::{FRAME, MAX_SAMPLES, OPEN_TIMEOUT, QUEUE, SAMPLE_RATE},
    error::VoiceError,
    resample::Resampler,
};

type Frame = ArrayVec<f32, FRAME>;

#[derive(Debug, Default)]
pub struct Idle;

pub struct Live {
    stream: Stream,
    frames: Receiver<Frame>,
}

#[derive(Debug, Default)]
#[must_use = "a microphone records nothing until it is opened"]
pub struct Mic<S> {
    state: S,
}

fn pump<T>(config: &SupportedStreamConfig, frames: SyncSender<Frame>) -> impl FnMut(&[T]) + use<T>
where
    T: SizedSample,
    f32: FromSample<T>,
{
    let channels = usize::from(config.channels()).max(1);
    let (mut resampler, mut frame) = (
        Resampler::new(config.sample_rate(), SAMPLE_RATE),
        Frame::new(),
    );
    move |input| {
        input.chunks_exact(channels).for_each(|together| {
            let mono = together
                .iter()
                .map(|sample| f32::from_sample(*sample))
                .sum::<f32>()
                / channels as f32;
            resampler.feed(mono, |sample| {
                frame.push(sample);
                if frame.is_full() {
                    let _ = frames.try_send(frame.take());
                }
            });
        });
    }
}

impl Mic<Idle> {
    pub fn record(self) -> Result<Mic<Live>, VoiceError> {
        let device = cpal::default_host()
            .default_input_device()
            .ok_or(VoiceError::NoMic)?;
        let config = device.default_input_config()?;
        let (sender, frames) = sync_channel(QUEUE);
        let failed = |_| ();
        let stream = match config.sample_format() {
            SampleFormat::F32 => {
                let mut pump = pump::<f32>(&config, sender);
                device.build_input_stream(
                    config.config(),
                    move |input: &[f32], _| pump(input),
                    failed,
                    Some(OPEN_TIMEOUT),
                )
            }
            SampleFormat::I16 => {
                let mut pump = pump::<i16>(&config, sender);
                device.build_input_stream(
                    config.config(),
                    move |input: &[i16], _| pump(input),
                    failed,
                    Some(OPEN_TIMEOUT),
                )
            }
            SampleFormat::I32 => {
                let mut pump = pump::<i32>(&config, sender);
                device.build_input_stream(
                    config.config(),
                    move |input: &[i32], _| pump(input),
                    failed,
                    Some(OPEN_TIMEOUT),
                )
            }
            other => return Err(VoiceError::Format(other)),
        }?;
        stream.play()?;
        Ok(Mic {
            state: Live { stream, frames },
        })
    }
}

impl Mic<Live> {
    pub fn drain(&mut self, audio: &mut Vec<f32>) -> f32 {
        let start = audio.len();
        self.state.frames.try_iter().for_each(|frame| {
            audio.extend(frame.iter().take(MAX_SAMPLES.saturating_sub(audio.len())));
        });
        let fresh = &audio[start..];
        (fresh.iter().map(|sample| sample * sample).sum::<f32>() / fresh.len().max(1) as f32)
            .sqrt()
            .min(1.0)
    }

    pub fn stop(mut self, audio: &mut Vec<f32>) -> Mic<Idle> {
        let _ = self.state.stream.pause();
        self.drain(audio);
        Mic { state: Idle }
    }
}
