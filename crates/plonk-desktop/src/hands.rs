use std::{
    path::PathBuf,
    thread::sleep,
    time::{Duration, Instant},
};

use enigo::{Axis, Button, Coordinate, Direction, Enigo, Key, Keyboard, Mouse, Settings};
use plonk_core::{
    Action, Button as Press, Chord, Fault, Hands, Key as Named, Mod, Mods, Point,
    config::{GRID, TAKEOVER_PX},
};

use super::{
    apps::Apps,
    capture::{Recording, photo},
    clip::Clip,
    config::{GESTURE_PAUSE, GLIDE, GLIDE_TICK, KEY_REPEAT},
    error::DeskError,
    platform::PRIMARY,
    windows,
};

const FUNCTION_KEYS: [Key; 12] = [
    Key::F1,
    Key::F2,
    Key::F3,
    Key::F4,
    Key::F5,
    Key::F6,
    Key::F7,
    Key::F8,
    Key::F9,
    Key::F10,
    Key::F11,
    Key::F12,
];

const CLOSE: Chord = if cfg!(target_os = "macos") {
    Chord::new(Mod::Meta, Named::Char('w'))
} else {
    Chord::new(Mod::Alt, Named::F(4))
};

#[derive(Debug, Default)]
pub struct Manners {
    pub pastes: bool,
    pub glides: bool,
    pub captures: PathBuf,
}

pub struct Desk {
    enigo: Enigo,
    size: (i32, i32),
    left_at: Option<(i32, i32)>,
    clip: Option<Clip>,
    apps: Apps,
    recording: Option<Recording>,
    manners: Manners,
}

const fn modifier(m: Mod) -> Key {
    match m {
        Mod::Primary => PRIMARY,
        Mod::Ctrl => Key::Control,
        Mod::Alt => Key::Alt,
        Mod::Shift => Key::Shift,
        Mod::Meta => Key::Meta,
    }
}

fn key(named: Named) -> Key {
    match named {
        Named::Enter => Key::Return,
        Named::Tab => Key::Tab,
        Named::Escape => Key::Escape,
        Named::Space => Key::Space,
        Named::Backspace => Key::Backspace,
        Named::Delete => Key::Delete,
        Named::Up => Key::UpArrow,
        Named::Down => Key::DownArrow,
        Named::Left => Key::LeftArrow,
        Named::Right => Key::RightArrow,
        Named::Home => Key::Home,
        Named::End => Key::End,
        Named::PageUp => Key::PageUp,
        Named::PageDown => Key::PageDown,
        Named::F(n) => FUNCTION_KEYS[usize::from(n.clamp(1, 12)) - 1],
        Named::Char(c) => Key::Unicode(c),
    }
}

const fn pause(ms: u16) -> Duration {
    Duration::from_millis(ms as u64)
}

impl Desk {
    pub fn connect() -> Result<Self, DeskError> {
        let enigo = Enigo::new(&Settings::default())?;
        Ok(Self {
            size: enigo.main_display()?,
            enigo,
            left_at: None,
            clip: None,
            apps: Apps::default(),
            recording: None,
            manners: Manners::default(),
        })
    }

    #[must_use]
    pub const fn is_recording(&self) -> bool {
        self.recording.is_some()
    }

    pub fn release(&mut self, manners: Manners) {
        self.left_at = None;
        self.manners = manners;
    }

    fn clip(&mut self) -> Result<&mut Clip, DeskError> {
        match &mut self.clip {
            Some(clip) => Ok(clip),
            clip @ None => Ok(clip.insert(Clip::open()?)),
        }
    }

    fn go(&mut self, at: Point) -> Result<(), DeskError> {
        let scale = |unit: u16, span: i32| i32::from(unit) * (span - 1) / i32::from(GRID);
        let to = (scale(at.x, self.size.0), scale(at.y, self.size.1));
        if self.manners.glides {
            self.glide(self.enigo.location()?, to)?;
        }
        Ok(self.enigo.move_mouse(to.0, to.1, Coordinate::Abs)?)
    }

    fn glide(&mut self, from: (i32, i32), to: (i32, i32)) -> Result<(), DeskError> {
        let start = Instant::now();
        loop {
            let at = start.elapsed().as_secs_f32() / GLIDE.as_secs_f32();
            if at >= 1.0 {
                return Ok(());
            }
            let eased = 1.0 - (1.0 - at).powi(3);
            let part = |from: i32, to: i32| from + ((to - from) as f32 * eased).round() as i32;
            self.enigo
                .move_mouse(part(from.0, to.0), part(from.1, to.1), Coordinate::Abs)?;
            sleep(GLIDE_TICK);
        }
    }

    fn holding(
        &mut self,
        mods: Mods,
        then: impl FnOnce(&mut Enigo) -> Result<(), DeskError>,
    ) -> Result<(), DeskError> {
        let pressed = mods
            .iter()
            .try_for_each(|m| self.enigo.key(modifier(m), Direction::Press));
        let done = match pressed {
            Ok(()) => then(&mut self.enigo),
            Err(error) => Err(error.into()),
        };
        mods.iter()
            .rev()
            .map(|m| self.enigo.key(modifier(m), Direction::Release))
            .fold(Ok(()), Result::and)?;
        done
    }

    fn click(&mut self, at: Point, button: Press, mods: Mods) -> Result<(), DeskError> {
        let (button, times) = match button {
            Press::Left => (Button::Left, 1),
            Press::Double => (Button::Left, 2),
            Press::Triple => (Button::Left, 3),
            Press::Right => (Button::Right, 1),
            Press::Middle => (Button::Middle, 1),
        };
        self.go(at)?;
        self.holding(mods, |enigo| {
            (0..times).try_for_each(|_| {
                sleep(GESTURE_PAUSE);
                Ok(enigo.button(button, Direction::Click)?)
            })
        })
    }

    fn pressing(
        &mut self,
        then: impl FnOnce(&mut Self) -> Result<(), DeskError>,
    ) -> Result<(), DeskError> {
        self.enigo.button(Button::Left, Direction::Press)?;
        sleep(GESTURE_PAUSE);
        let done = then(self);
        sleep(GESTURE_PAUSE);
        self.enigo.button(Button::Left, Direction::Release)?;
        done
    }

    fn press(&mut self, chord: Chord, times: u8) -> Result<(), DeskError> {
        self.holding(chord.mods, |enigo| {
            (0..times).try_for_each(|at| {
                if at > 0 {
                    sleep(KEY_REPEAT);
                }
                Ok(enigo.key(key(chord.key), Direction::Click)?)
            })
        })
    }

    fn hold(&mut self, chord: Chord, ms: u16) -> Result<(), DeskError> {
        self.holding(chord.mods, |enigo| {
            let start = Instant::now();
            let mut held = Ok(());
            while held.is_ok() && start.elapsed() < pause(ms) {
                held = enigo.key(key(chord.key), Direction::Press);
                sleep(KEY_REPEAT);
            }
            Ok(held.and(enigo.key(key(chord.key), Direction::Release))?)
        })
    }

    fn zoom(&mut self, notches: i16) -> Result<(), DeskError> {
        if cfg!(target_os = "macos") {
            let sign = if notches > 0 { '=' } else { '-' };
            let times = u8::try_from(notches.unsigned_abs()).unwrap_or(u8::MAX);
            return self.press(Chord::new(Mod::Primary, Named::Char(sign)), times);
        }
        self.holding(Mods::default().with(Mod::Primary), |enigo| {
            Ok(enigo.scroll(-i32::from(notches), Axis::Vertical)?)
        })
    }

    fn write(&mut self, text: &str) -> Result<(), DeskError> {
        let Some(kept) = self
            .manners
            .pastes
            .then(|| self.clip().and_then(|clip| clip.lend(text)))
            .and_then(Result::ok)
        else {
            return Ok(self.enigo.text(text)?);
        };
        let pasted = self.press(Chord::new(Mod::Primary, Named::Char('v')), 1);
        self.clip()?.give_back(kept);
        pasted
    }

    fn close(&mut self, title: &str) -> Result<(), DeskError> {
        windows::focus(title, &mut self.enigo)?;
        sleep(GESTURE_PAUSE);
        self.press(CLOSE, 1)
    }

    fn screenshot(&mut self) -> Result<(), DeskError> {
        let picture = photo(&self.manners.captures)?;
        self.clip()?.keep_picture(&picture)
    }

    fn record(&mut self, on: bool) -> Result<(), DeskError> {
        match (on, self.recording.take()) {
            (true, None) => self.recording = Some(Recording::start(&self.manners.captures)?),
            (true, running) => self.recording = running,
            (false, None) => return Err(DeskError::NotRecording),
            (false, Some(recording)) => {
                let file = recording.finish()?;
                self.clip()?.keep_file(&file)?;
            }
        }
        Ok(())
    }

    fn perform(&mut self, action: &Action<'_>) -> Result<(), DeskError> {
        match *action {
            Action::Move(at) => self.go(at),
            Action::Click(button, at, mods) => self.click(at, button, mods),
            Action::Hold(at, ms) => {
                self.go(at)?;
                self.pressing(|_| {
                    sleep(pause(ms));
                    Ok(())
                })
            }
            Action::Drag(from, to) => {
                self.go(from)?;
                self.pressing(|desk| desk.go(to))
            }
            Action::Scroll(at, notches) => {
                self.go(at)?;
                Ok(self.enigo.scroll(i32::from(notches), Axis::Vertical)?)
            }
            Action::Sideways(at, notches) => {
                self.go(at)?;
                Ok(self.enigo.scroll(i32::from(notches), Axis::Horizontal)?)
            }
            Action::Zoom(at, notches) => {
                self.go(at)?;
                self.zoom(notches)
            }
            Action::Type(text) => self.write(text),
            Action::Key(chord) => self.press(chord, 1),
            Action::Repeat(chord, times) => self.press(chord, times),
            Action::Press(chord, ms) => self.hold(chord, ms),
            Action::Launch(name) => self.apps.launch(name),
            Action::Focus(title) => windows::focus(title, &mut self.enigo),
            Action::Minimize(title) => windows::minimize(title),
            Action::Close(title) => self.close(title),
            Action::Open(target) => Ok(open::that_detached(target)?),
            Action::Screenshot => self.screenshot(),
            Action::Record(on) => self.record(on),
            Action::Wait(ms) => {
                sleep(pause(ms));
                Ok(())
            }
            Action::Say(_)
            | Action::Ask(_)
            | Action::Done(_)
            | Action::Remember(_)
            | Action::Forget(_) => Ok(()),
        }
    }

    fn user_took_over(&self) -> bool {
        self.left_at
            .zip(self.enigo.location().ok())
            .is_some_and(|(left, now)| {
                (left.0 - now.0).abs().max((left.1 - now.1).abs()) > TAKEOVER_PX
            })
    }
}

impl Drop for Desk {
    fn drop(&mut self) {
        if let Some(recording) = self.recording.take() {
            let _ = recording.finish();
        }
    }
}

impl Hands for Desk {
    fn act(&mut self, action: &Action<'_>) -> Result<(), Fault> {
        if self.user_took_over() {
            self.left_at = None;
            return Err(Fault::Stopped);
        }
        self.perform(action)
            .map_err(|error| Fault::Hands(error.into()))?;
        self.left_at = self.enigo.location().ok();
        Ok(())
    }
}
