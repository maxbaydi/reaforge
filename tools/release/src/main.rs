//! Выпуск ReaForge: собирает программу, архив с ней и установщик.
//!
//! ```sh
//! cargo run -p release      # файлы появятся в папке dist
//! ```

use std::path::Path;
use std::process::{Command, ExitCode};
use std::{env, fs};

use release::{File, Outcome, Release, archive, installer, libraries, notices, package};
use serde_json::Value;

const PRODUCT: &str = "ReaForge";
/// Пакет и файл программы.
const PACKAGE: &str = "editor";
const PROGRAM: &str = "reaforge";
const FOLDER: &str = "dist";
const AUTHORS: &str = "## Лицензия и авторы";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Outcome<()> {
    let host = host()?;
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let metadata = cargo(
        here,
        &[
            "metadata",
            "--format-version=1",
            "--locked",
            "--filter-platform",
            &host,
        ],
    )?;
    let metadata: Value = serde_json::from_slice(&metadata)?;
    let root = folder(&metadata, "workspace_root")?;
    let target = folder(&metadata, "target_directory")?;
    cargo(
        root,
        &["build", "--release", "--locked", "--package", PACKAGE],
    )?;

    let program = format!("{PROGRAM}{}", env::consts::EXE_SUFFIX);
    let files = [
        File::program(&program, fs::read(target.join("release").join(&program))?),
        File::text("GUIDE.md", &fs::read_to_string(root.join("docs/guide.md"))?),
        File::text("LICENSE.txt", &fs::read_to_string(root.join("LICENSE"))?),
        File::text(
            "LIBRARIES.txt",
            &format!(
                "{}\n{}",
                authors(root)?,
                notices(&libraries(&metadata, PACKAGE)?)
            ),
        ),
    ];
    let (system, processor) = (env::consts::OS, env::consts::ARCH);
    let version = env!("CARGO_PKG_VERSION");
    let name = format!("{PRODUCT}-{version}-{system}-{processor}");
    let dist = root.join(FOLDER);
    fs::create_dir_all(&dist)?;
    let path = dist.join(format!("{name}.zip"));
    archive(&path, &name, &files)?;
    println!("{}", path.display());

    let release = Release {
        name: &name,
        version,
        processor,
        root,
        target,
        dist: &dist,
    };
    let path = match system {
        "windows" => installer(&release, &files)?,
        "linux" => package(&release, &files)?,
        _ => return Ok(()),
    };
    println!("{}", path.display());
    Ok(())
}

fn folder<'a>(metadata: &'a Value, name: &str) -> Outcome<&'a Path> {
    let path = metadata[name].as_str();
    Ok(Path::new(
        path.ok_or_else(|| format!("cargo не назвал {name}"))?,
    ))
}

/// Чей код вошёл в саму программу: раздел из README.
fn authors(root: &Path) -> Outcome<String> {
    let text = fs::read_to_string(root.join("README.md"))?;
    let (_, authors) = text
        .split_once(AUTHORS)
        .ok_or("в README нет раздела об авторах")?;
    Ok(authors.trim_start().to_owned())
}

/// Система, для которой собирается программа, — та же, где идёт сборка.
fn host() -> Outcome<String> {
    let output = Command::new("rustc").arg("-vV").output()?;
    let output = String::from_utf8(output.stdout)?;
    let mut lines = output.lines();
    let host = lines.find_map(|line| line.strip_prefix("host: "));
    Ok(host.ok_or("rustc не назвал систему")?.to_owned())
}

/// Запускает cargo и возвращает его ответ; ход сборки виден на экране.
fn cargo(root: &Path, arguments: &[&str]) -> Outcome<Vec<u8>> {
    let cargo = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let mut command = Command::new(cargo);
    command.current_dir(root).args(arguments);
    let output = command.stderr(std::process::Stdio::inherit()).output()?;
    match output.status.success() {
        true => Ok(output.stdout),
        false => Err(format!("cargo {} — ошибка", arguments[0]).into()),
    }
}
