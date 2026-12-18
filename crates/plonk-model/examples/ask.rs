use std::{env, error::Error, fs, time::Instant};

use plonk_core::{Ask, Brain, Shot, System};
use plonk_model::{Model, PROVIDERS, Route, models, t3_origin, t3_sign_in};

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    let [spec, rest @ ..] = args.as_slice() else {
        return Err("give provider/model, then a jpeg and a goal to ask it".into());
    };
    if spec == "sign-in" {
        let base = t3_origin().ok_or("T3 Code is not running")?;
        let token = t3_sign_in(&base, &mut |url| {
            println!("{url}");
            let _ = std::io::Write::flush(&mut std::io::stdout());
        })?;
        println!("signed in, token of {} characters", token.len());
        fs::write(rest.first().ok_or("give a file for the token")?, token)?;
        return Ok(());
    }
    let [jpeg, goal] = rest else {
        let provider = PROVIDERS
            .iter()
            .find(|provider| provider.id == spec)
            .ok_or("no such provider")?;
        let mut count = 0;
        models(
            provider,
            env::var(provider.key_env).ok().as_deref(),
            &mut |id| {
                count += 1;
                if count <= 8 {
                    println!("{id}");
                }
            },
        )?;
        println!("{count} models");
        return Ok(());
    };
    let vars: Vec<(String, String)> = env::vars().collect();
    let route = Route::parse(spec, |name| {
        vars.iter()
            .find(|(known, _)| known == name)
            .map(|(_, value)| value.as_str())
    })?;
    let (jpeg, mut reply, start) = (fs::read(jpeg)?, String::new(), Instant::now());
    let ask = Ask {
        system: System { os: "Windows" },
        goal,
        log: "",
        memory: "",
        shot: Shot {
            jpeg: &jpeg,
            width: 1280,
            height: 720,
            outline: "",
        },
    };
    Model::new([route]).plan(&ask, &mut reply, &mut |_| ())?;
    println!("{:?}\n{reply}", start.elapsed());
    Ok(())
}
