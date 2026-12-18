use std::{env, error::Error, thread::sleep, time::Duration};

use plonk_core::{Action, Hands};
use plonk_desktop::{Desk, Manners};

fn main() -> Result<(), Box<dyn Error>> {
    let lines: Vec<String> = env::args().skip(1).collect();
    let mut desk = Desk::connect()?;
    desk.release(Manners {
        pastes: true,
        glides: true,
        captures: env::temp_dir().join("plonk-captures"),
    });
    lines.iter().try_for_each(|line| {
        println!("{line}");
        desk.act(&Action::try_from(line.as_str())?)?;
        sleep(Duration::from_millis(300));
        Ok(())
    })
}
