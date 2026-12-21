//! Значок окна, а в Windows — ещё значок файла и сведения о версии.

use std::error::Error;
use std::path::{Path, PathBuf};
use std::{env, fs};

/// Значок в заголовке окна и на панели задач.
const WINDOW_SIZE: u32 = 64;

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo::rerun-if-changed=build.rs");
    let folder = PathBuf::from(env::var("OUT_DIR")?);
    fs::write(folder.join("icon.rgba"), icon::rgba(WINDOW_SIZE))?;
    println!("cargo::rustc-env=ICON_SIZE={WINDOW_SIZE}");
    if env::var("CARGO_CFG_TARGET_OS")? == "windows" {
        resources(&folder.join("icon.ico"))?;
    }
    Ok(())
}

/// Значок файла и сведения, которые Windows показывает в его свойствах.
fn resources(file: &Path) -> Result<(), Box<dyn Error>> {
    fs::write(file, icon::ico()?)?;
    winresource::WindowsResource::new()
        .set_icon(&file.to_string_lossy())
        .set("ProductName", "ReaForge")
        .set("FileDescription", "ReaForge")
        .set("OriginalFilename", "reaforge.exe")
        .set("LegalCopyright", "GPL-3.0-or-later")
        .compile()?;
    Ok(())
}
