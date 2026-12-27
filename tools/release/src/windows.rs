//! Установщик Windows: его собирает Inno Setup.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs};

use crate::archive::{File, unpack};
use crate::{Outcome, Release};

const SCRIPT: &str = "packaging/windows/reaforge.iss";
const COMPILER: &str = "ISCC.exe";
/// Путь к компилятору, если Inno Setup стоит без записи в реестре.
const VARIABLE: &str = "ISCC";
/// Записи об установленном Inno Setup: для всех и для одного пользователя.
const KEYS: [&str; 3] = [
    r"HKLM\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\Inno Setup 6_is1",
    r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Inno Setup 6_is1",
    r"HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Inno Setup 6_is1",
];
const LOCATION: &str = "InstallLocation";

/// Собирает установщик и возвращает путь к нему.
pub fn installer(release: &Release, files: &[File]) -> Outcome<PathBuf> {
    let work = release.target.join("installer");
    let folder = work.join("files");
    unpack(&folder, files)?;
    let icon = work.join("icon.ico");
    fs::write(&icon, icon::ico()?)?;

    let name = format!("{}-setup", release.name);
    let status = Command::new(compiler()?)
        .arg("/Q")
        .arg(option("/O", release.dist))
        .arg(format!("/F{name}"))
        .arg(format!("/DVersion={}", release.version))
        .arg(format!("/DRepository={}", release.repository))
        .arg(option("/DFiles=", &folder))
        .arg(option("/DIcon=", &icon))
        .arg(release.root.join(SCRIPT))
        .status()?;
    match status.success() {
        true => Ok(release.dist.join(format!("{name}.exe"))),
        false => Err("Inno Setup не собрал установщик".into()),
    }
}

fn option(name: &str, path: &Path) -> OsString {
    let mut option = OsString::from(name);
    option.push(path);
    option
}

fn compiler() -> Outcome<PathBuf> {
    if let Some(path) = env::var_os(VARIABLE) {
        return Ok(path.into());
    }
    let folders = KEYS.iter().filter_map(|key| {
        let query = Command::new("reg")
            .args(["query", key, "/v", LOCATION])
            .output()
            .ok()?;
        inno_folder(&String::from_utf8_lossy(&query.stdout))
    });
    folders
        .map(|folder| folder.join(COMPILER))
        .find(|path| path.is_file())
        .ok_or_else(|| {
            format!("не найден Inno Setup 6: установите его или назовите {COMPILER} в {VARIABLE}")
                .into()
        })
}

/// Папка программы из ответа `reg query`.
pub fn inno_folder(answer: &str) -> Option<PathBuf> {
    let mut lines = answer.lines().map(str::trim);
    let value = lines.find_map(|line| line.strip_prefix(LOCATION))?;
    let path = value.trim().strip_prefix("REG_SZ")?.trim();
    (!path.is_empty()).then(|| path.into())
}
