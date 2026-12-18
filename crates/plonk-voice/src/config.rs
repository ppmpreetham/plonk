use std::time::Duration;

use plonk_fetch::Source;

pub const SAMPLE_RATE: u32 = 16_000;
pub const FRAME: usize = 512;
pub const QUEUE: usize = 256;
pub const MAX_SAMPLES: usize = 60 * SAMPLE_RATE as usize;
pub const MIN_SAMPLES: usize = SAMPLE_RATE as usize * 3 / 10;
pub const PREVIEW_EVERY: Duration = Duration::from_millis(500);
pub const PREVIEW_FRESH: usize = MIN_SAMPLES;
pub const PREVIEW_WINDOW: f32 = 6.0;
pub const PREVIEW_BUDGET: Duration = Duration::from_millis(150);
pub const PREVIEW_REST: Duration = Duration::from_secs(3);
pub const OPEN_TIMEOUT: Duration = Duration::from_secs(3);
pub const SPEECH_LEVEL: f32 = 0.012;
pub const SPEECH_OVER_FLOOR: f32 = 2.5;
pub const SPEECH_TICKS: u32 = 3;
pub const SILENCE_TICKS: u32 = 20;
pub const FLOOR_RISE: f32 = 1.01;
pub const LEAD_SAMPLES: usize = SAMPLE_RATE as usize * 2 / 5;

#[derive(Debug, PartialEq, Eq)]
pub struct Pack {
    pub file: &'static str,
    pub source: Source<'static>,
    pub megabytes: u16,
}

pub const NEMO_FAST: Pack = Pack {
    file: "nemo-fast.tstt",
    source: Source {
        url: "https://github.com/spelabs-ai/tstt/releases/latest/download/tiny.q8.tstt",
        sums: Some(TSTT_SUMS),
    },
    megabytes: 14,
};
pub const NEMO_ACCURATE: Pack = Pack {
    file: "nemo-accurate.tstt",
    source: Source {
        url: "https://github.com/spelabs-ai/tstt/releases/latest/download/accurate.q8.tstt",
        sums: Some(TSTT_SUMS),
    },
    megabytes: 117,
};
pub const WHISPER_FAST: Pack = Pack {
    file: "whisper-fast.bin",
    source: Source {
        url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-base.bin",
        sums: None,
    },
    megabytes: 148,
};
pub const WHISPER_ACCURATE: Pack = Pack {
    file: "whisper-accurate.bin",
    source: Source {
        url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small.bin",
        sums: None,
    },
    megabytes: 488,
};
const TSTT_SUMS: &str = "https://github.com/spelabs-ai/tstt/releases/latest/download/SHA256SUMS";
