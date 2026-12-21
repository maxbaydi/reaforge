//! Установщик Windows и пакет Linux: что в них лежит и как находятся программы.

use std::fs;
use std::path::Path;

use release::{File, Package, inno_folder, unpack};
use tempfile::TempDir;

fn files() -> Vec<File> {
    vec![
        File::program("reaforge", vec![7; 3000]),
        File::text("GUIDE.md", "Руководство"),
        File::text("LICENSE.txt", "Условия"),
        File::text("LIBRARIES.txt", "Библиотеки"),
    ]
}

fn package(root: &Path) -> Package {
    Package::new(root, "0.1.0", "x86_64", &files()).unwrap()
}

#[test]
fn files_are_laid_out_in_an_empty_folder() {
    let root = TempDir::new().unwrap();
    let folder = root.path().join("ReaForge");
    fs::create_dir(&folder).unwrap();
    fs::write(folder.join("прошлый выпуск"), "").unwrap();
    unpack(&folder, &files()).unwrap();
    let mut names: Vec<String> = fs::read_dir(&folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    assert_eq!(
        names,
        ["GUIDE.md", "LIBRARIES.txt", "LICENSE.txt", "reaforge"]
    );
    assert_eq!(fs::read(folder.join("reaforge")).unwrap().len(), 3000);
}

#[test]
fn inno_setup_is_found_by_its_registry_entry() {
    let answer = "\r\nHKEY_LOCAL_MACHINE\\SOFTWARE\\Inno Setup 6_is1\r\n    \
                  InstallLocation    REG_SZ    C:\\Program Files\\Inno Setup 6\\\r\n\r\n";
    let folder = inno_folder(answer).unwrap();
    assert_eq!(folder, Path::new("C:\\Program Files\\Inno Setup 6\\"));
    assert_eq!(inno_folder("\r\nключа нет\r\n"), None);
}

#[test]
fn package_puts_the_program_where_linux_looks_for_it() {
    let root = TempDir::new().unwrap();
    let package = package(root.path());
    let read = |path: &str| fs::read(package.root().join(path));
    assert_eq!(read("usr/bin/reaforge").unwrap().len(), 3000);
    let entry = String::from_utf8(read("usr/share/applications/reaforge.desktop").unwrap());
    let entry = entry.unwrap();
    for line in [
        "Type=Application",
        "Exec=reaforge %f",
        "Icon=reaforge",
        "Name=ReaForge",
    ] {
        assert!(entry.lines().any(|known| known == line), "{line}");
    }
    let icons = "usr/share/icons/hicolor";
    let svg = read(&format!("{icons}/scalable/apps/reaforge.svg")).unwrap();
    assert!(svg.starts_with(b"<svg"));
    let png = read(&format!("{icons}/256x256/apps/reaforge.png")).unwrap();
    assert!(png.starts_with(b"\x89PNG"));
    assert_eq!(
        read("usr/share/doc/reaforge/GUIDE.md").unwrap(),
        "Руководство".as_bytes()
    );
}

#[test]
fn package_names_every_license() {
    let root = TempDir::new().unwrap();
    let package = package(root.path());
    let folder = package.root().join("usr/share/doc/reaforge");
    let read = |name: &str| fs::read_to_string(folder.join(name)).unwrap();
    // Свою лицензию система уже хранит: пакет только ссылается на неё.
    assert!(read("copyright").contains("/usr/share/common-licenses/GPL-3"));
    assert!(read("copyright").contains("LIBRARIES.txt"));
    assert_eq!(read("LIBRARIES.txt"), "Библиотеки");
}

#[test]
fn package_describes_itself() {
    let root = TempDir::new().unwrap();
    let package = package(root.path());
    package
        .describe("libc6 (>= 2.35), libwebkit2gtk-4.1-0")
        .unwrap();
    let text = fs::read_to_string(package.root().join("DEBIAN/control")).unwrap();
    let field = |name: &str| {
        let mut lines = text.lines().filter_map(|line| line.split_once(": "));
        lines
            .find(|(known, _)| *known == name)
            .map(|(_, value)| value)
    };
    assert_eq!(field("Package"), Some("reaforge"));
    assert_eq!(field("Version"), Some("0.1.0"));
    // Debian называет эту архитектуру по-своему.
    assert_eq!(field("Architecture"), Some("amd64"));
    assert_eq!(
        field("Depends"),
        Some("libc6 (>= 2.35), libwebkit2gtk-4.1-0")
    );
    let size: u32 = field("Installed-Size").unwrap().parse().unwrap();
    assert!((3..200).contains(&size), "в килобайтах: {size}");
    assert!(
        text.ends_with('\n'),
        "без последней строки dpkg не читает файл"
    );
    assert_eq!(package.file_name(), "reaforge_0.1.0_amd64.deb");
}

#[test]
fn unknown_processor_is_an_error() {
    let root = TempDir::new().unwrap();
    let error = Package::new(root.path(), "0.1.0", "sparc", &files()).unwrap_err();
    assert!(error.to_string().contains("sparc"), "{error}");
}
