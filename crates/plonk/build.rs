use std::{env, io};

fn main() -> io::Result<()> {
    println!("cargo:rerun-if-changed=../../assets/icon.ico");
    if env::var("CARGO_CFG_TARGET_OS").is_ok_and(|os| os == "windows") {
        winresource::WindowsResource::new()
            .set_icon("../../assets/icon.ico")
            .compile()?;
    }
    Ok(())
}
