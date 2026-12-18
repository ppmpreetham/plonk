use std::{env, error::Error, thread::sleep, time::Duration};

use plonk_voice::Voice;

fn main() -> Result<(), Box<dyn Error>> {
    let text = env::args().nth(1).ok_or("give the words to say")?;
    Voice::new()?.say(&text)?;
    sleep(Duration::from_secs(4));
    Ok(())
}
