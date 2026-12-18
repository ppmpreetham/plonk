use std::{
    fs::{self, File},
    io::BufWriter,
    path::{Path, PathBuf},
    sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel},
    thread::{self, JoinHandle},
    time::{Instant, SystemTime, UNIX_EPOCH},
};

use enigo::{Enigo, Mouse, Settings};
use image::RgbaImage;
use muxide::api::{Muxer, MuxerBuilder, VideoCodec};
use openh264::{
    encoder::{Encoder, FrameType},
    formats::{RgbaSliceU8, YUVBuffer},
};
use xcap::Monitor;

use super::{
    config::{FILM_RATE, FILM_TICK, MAX_FILM, POINTER_RADIUS},
    error::DeskError,
};

fn primary() -> Result<Monitor, DeskError> {
    Monitor::all()?
        .into_iter()
        .find(|monitor| monitor.is_primary().unwrap_or(false))
        .ok_or(DeskError::NoDisplay)
}

fn place(folder: &Path, kind: &str) -> Result<PathBuf, DeskError> {
    fs::create_dir_all(folder)?;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    Ok(folder.join(format!("plonk-{}.{kind}", now.as_millis())))
}

pub fn photo(folder: &Path) -> Result<RgbaImage, DeskError> {
    let picture = primary()?.capture_image()?;
    picture.save(place(folder, "png")?)?;
    Ok(picture)
}

pub struct Recording {
    stop: Sender<()>,
    crew: JoinHandle<Result<PathBuf, DeskError>>,
}

impl Recording {
    pub fn start(folder: &Path) -> Result<Self, DeskError> {
        let file = place(folder, "mp4")?;
        let ((stop, stopped), (say, ready)) = (channel(), channel());
        let crew = thread::spawn(move || {
            let studio = Studio::open(&file);
            let _ = say.send(studio.is_ok());
            studio?.shoot(&stopped)?;
            Ok(file)
        });
        match ready.recv() {
            Ok(true) => Ok(Self { stop, crew }),
            _ => crew
                .join()
                .map_err(|_| DeskError::Film)?
                .and(Err(DeskError::Film)),
        }
    }

    pub fn finish(self) -> Result<PathBuf, DeskError> {
        let Self { stop, crew } = self;
        drop(stop);
        crew.join().map_err(|_| DeskError::Film)?
    }
}

struct Studio {
    monitor: Monitor,
    pointer: Option<Enigo>,
    encoder: Encoder,
    muxer: Muxer<BufWriter<File>>,
    picture: YUVBuffer,
    size: (usize, usize),
    start: Instant,
    last: f64,
    packet: Vec<u8>,
}

impl Studio {
    fn open(file: &Path) -> Result<Self, DeskError> {
        let monitor = primary()?;
        let first = monitor.capture_image()?;
        let size = (first.width() & !1, first.height() & !1);
        let room = (size.0 as usize, size.1 as usize);
        Ok(Self {
            monitor,
            pointer: Enigo::new(&Settings::default()).ok(),
            encoder: Encoder::new()?,
            muxer: MuxerBuilder::new(BufWriter::new(File::create(file)?))
                .video(VideoCodec::H264, size.0, size.1, FILM_RATE)
                .with_fast_start(true)
                .build()?,
            picture: YUVBuffer::new(room.0, room.1),
            size: room,
            start: Instant::now(),
            last: -1.0,
            packet: Vec::new(),
        })
    }

    fn look(&mut self) -> Result<(), DeskError> {
        let mut frame = self.monitor.capture_image()?;
        if let Some(at) = self
            .pointer
            .as_ref()
            .and_then(|pointer| pointer.location().ok())
        {
            stamp(&mut frame, at);
        }
        let whole = (frame.width() as usize, frame.height() as usize);
        if whole == self.size {
            self.picture
                .read_rgba8(RgbaSliceU8::new(frame.as_raw(), self.size));
        } else {
            let even =
                image::imageops::crop_imm(&frame, 0, 0, self.size.0 as u32, self.size.1 as u32)
                    .to_image();
            self.picture
                .read_rgba8(RgbaSliceU8::new(even.as_raw(), self.size));
        }
        Ok(())
    }

    fn keep(&mut self) -> Result<(), DeskError> {
        let at = self.start.elapsed().as_secs_f64().max(self.last + 0.001);
        let at = if self.last < 0.0 { 0.0 } else { at };
        let coded = self.encoder.encode(&self.picture)?;
        self.packet.clear();
        coded.write_vec(&mut self.packet);
        if !self.packet.is_empty() {
            let whole = matches!(coded.frame_type(), FrameType::IDR | FrameType::I);
            self.muxer.write_video(at, &self.packet, whole)?;
            self.last = at;
        }
        Ok(())
    }

    fn shoot(mut self, stopped: &Receiver<()>) -> Result<(), DeskError> {
        loop {
            let began = Instant::now();
            self.look()?;
            self.keep()?;
            let rest = FILM_TICK.saturating_sub(began.elapsed());
            let over = stopped.recv_timeout(rest) != Err(RecvTimeoutError::Timeout);
            if over || self.start.elapsed() > MAX_FILM {
                self.keep()?;
                return Ok(self.muxer.finish()?);
            }
        }
    }
}

fn stamp(frame: &mut RgbaImage, (x, y): (i32, i32)) {
    let reach = || -POINTER_RADIUS..=POINTER_RADIUS;
    reach()
        .flat_map(|down| reach().map(move |right| (right, down)))
        .for_each(|(right, down)| {
            let far = right * right + down * down;
            let (column, line) = (u32::try_from(x + right), u32::try_from(y + down));
            if far <= POINTER_RADIUS * POINTER_RADIUS
                && let (Ok(column), Ok(line)) = (column, line)
                && let Some(pixel) = frame.get_pixel_mut_checked(column, line)
            {
                let inner = POINTER_RADIUS - 2;
                let shade = if far > inner * inner { 0 } else { 255 };
                pixel.0 = [shade, shade, shade, 255];
            }
        });
}

#[cfg(test)]
mod tests {
    use image::{Rgba, RgbaImage};

    use super::stamp;

    #[test]
    fn the_pointer_is_drawn_and_is_cut_at_the_edge() {
        let mut frame = RgbaImage::from_pixel(40, 40, Rgba([9, 9, 9, 255]));

        stamp(&mut frame, (20, 20));
        stamp(&mut frame, (0, 39));

        assert_eq!(frame.get_pixel(20, 20).0, [255, 255, 255, 255]);
        assert_eq!(frame.get_pixel(0, 39).0, [255, 255, 255, 255]);
        assert_eq!(frame.get_pixel(38, 2).0, [9, 9, 9, 255]);
    }
}
