use image::{ExtendedColorType, codecs::jpeg::JpegEncoder};
use plonk_core::{
    Eyes, Fault, Shot,
    config::{JPEG_QUALITY, SHOT_EDGE},
};
use xcap::Monitor;

use super::{error::DeskError, outline};

#[derive(Debug)]
pub struct Screen {
    monitor: Monitor,
    rgb: Vec<u8>,
    jpeg: Vec<u8>,
    outline: String,
}

impl Screen {
    pub fn primary() -> Result<Self, DeskError> {
        Monitor::all()?
            .into_iter()
            .find(|monitor| monitor.is_primary().unwrap_or(false))
            .map(|monitor| Self {
                monitor,
                rgb: Vec::new(),
                jpeg: Vec::new(),
                outline: String::new(),
            })
            .ok_or(DeskError::NoDisplay)
    }

    pub fn outline(&mut self) -> &str {
        let place = |monitor: &Monitor| {
            Some((
                (monitor.x().ok()?, monitor.y().ok()?),
                (monitor.width().ok()?, monitor.height().ok()?),
            ))
        };
        self.outline.clear();
        if let Some((origin, size)) = place(&self.monitor) {
            outline::write(&mut self.outline, origin, size);
        }
        &self.outline
    }

    fn capture(&mut self) -> Result<Shot<'_>, DeskError> {
        let frame = self.monitor.capture_image()?;
        let long = frame.width().max(frame.height()).max(1);
        let fit = |side: u32| (side * SHOT_EDGE.min(long) / long).max(1);
        let (width, height) = (fit(frame.width()), fit(frame.height()));
        shrink(
            frame.as_raw(),
            (frame.width() as usize, frame.height() as usize),
            (width as usize, height as usize),
            &mut self.rgb,
        );
        self.jpeg.clear();
        JpegEncoder::new_with_quality(&mut self.jpeg, JPEG_QUALITY).encode(
            &self.rgb,
            width,
            height,
            ExtendedColorType::Rgb8,
        )?;
        self.outline();
        Ok(Shot {
            jpeg: &self.jpeg,
            width,
            height,
            outline: &self.outline,
        })
    }
}

fn shrink(rgba: &[u8], from: (usize, usize), to: (usize, usize), rgb: &mut Vec<u8>) {
    let covers =
        |at: usize, from: usize, to: usize| (at * from / to, ((at + 1) * from).div_ceil(to));
    rgb.clear();
    rgb.extend((0..to.1).flat_map(|row| {
        let (top, bottom) = covers(row, from.1, to.1);
        (0..to.0).flat_map(move |column| {
            let (left, right) = covers(column, from.0, to.0);
            let area = u32::try_from((bottom - top) * (right - left)).unwrap_or(u32::MAX);
            (top..bottom)
                .flat_map(|line| {
                    rgba[(line * from.0 + left) * 4..(line * from.0 + right) * 4]
                        .as_chunks::<4>()
                        .0
                })
                .fold([0_u32; 3], |sum, pixel| {
                    [0, 1, 2].map(|channel| sum[channel] + u32::from(pixel[channel]))
                })
                .map(|sum| u8::try_from(sum / area.max(1)).unwrap_or(u8::MAX))
        })
    }));
}

impl Eyes for Screen {
    fn look(&mut self) -> Result<Shot<'_>, Fault> {
        self.capture().map_err(|error| Fault::Eyes(error.into()))
    }
}

#[cfg(test)]
mod tests {
    use super::shrink;

    #[test]
    fn shrinking_averages_the_block_each_output_pixel_covers() {
        let rgba: Vec<u8> = (0..10_u8).flat_map(|n| [n * 10, 0, 255, 255]).collect();
        let mut rgb = Vec::new();

        shrink(&rgba, (5, 2), (2, 1), &mut rgb);

        assert_eq!(rgb, [35, 0, 255, 55, 0, 255]);
    }

    #[test]
    fn the_same_size_copies_the_colours() {
        let mut rgb = Vec::new();

        shrink(&[1, 2, 3, 255, 4, 5, 6, 255], (2, 1), (2, 1), &mut rgb);

        assert_eq!(rgb, [1, 2, 3, 4, 5, 6]);
    }
}
