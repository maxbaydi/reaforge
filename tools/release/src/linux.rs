//! Пакет `.deb` для Debian, Ubuntu и систем на их основе.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::archive::{File, unpack};
use crate::{Outcome, Release};

const NAME: &str = "reaforge";
const ENTRY: &str = include_str!("../../../packaging/linux/reaforge.desktop");
const ICON_SIDE: u32 = 256;
/// Текст GPL-3 есть в каждой системе Debian, поэтому пакет на него ссылается.
const COPYRIGHT: &str = "\
ReaForge — GPL-3.0-or-later.
The license text is in /usr/share/common-licenses/GPL-3.

Authors of the code inside ReaForge and licenses of the libraries it uses
are in LIBRARIES.txt in this folder.
";
/// Обязательное поле пакета. Адреса у проекта нет, `.invalid` говорит об этом.
const MAINTAINER: &str = "ReaForge <noreply@reaforge.invalid>";

/// Дерево файлов будущего пакета.
#[derive(Debug)]
pub struct Package {
    root: PathBuf,
    version: String,
    architecture: &'static str,
    /// Размер в килобайтах.
    size: usize,
}

impl Package {
    /// Раскладывает файлы программы по местам, где их ищет система.
    pub fn new(work: &Path, version: &str, processor: &str, files: &[File]) -> Outcome<Self> {
        let architecture = match processor {
            "x86_64" => "amd64",
            "aarch64" => "arm64",
            _ => return Err(format!("для процессора {processor} пакета нет").into()),
        };
        let find = |name: &str| {
            let mut files = files.iter();
            files
                .find(|file| file.name() == name)
                .ok_or_else(|| format!("в выпуске нет файла {name}"))
        };
        let documents = format!("usr/share/doc/{NAME}");
        let icons = "usr/share/icons/hicolor";
        let files = [
            find(NAME)?.renamed(&format!("usr/bin/{NAME}")),
            find("GUIDE.md")?.renamed(&format!("{documents}/GUIDE.md")),
            find("LIBRARIES.txt")?.renamed(&format!("{documents}/LIBRARIES.txt")),
            File::text(&format!("{documents}/copyright"), COPYRIGHT),
            File::text(&format!("usr/share/applications/{NAME}.desktop"), ENTRY),
            File::text(&format!("{icons}/scalable/apps/{NAME}.svg"), icon::SVG),
            File::plain(
                &format!("{icons}/{ICON_SIDE}x{ICON_SIDE}/apps/{NAME}.png"),
                icon::png(ICON_SIDE)?,
            ),
        ];
        let root = work.join("package");
        unpack(&root, &files)?;
        let bytes: usize = files.iter().map(|file| file.content().len()).sum();
        Ok(Self {
            root,
            version: version.to_owned(),
            architecture,
            size: bytes.div_ceil(1024),
        })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn file_name(&self) -> String {
        format!("{NAME}_{}_{}.deb", self.version, self.architecture)
    }

    /// Записывает сведения о пакете; `depends` — библиотеки, которые система
    /// поставит вместе с ним.
    pub fn describe(&self, depends: &str) -> Outcome<()> {
        let control = format!(
            "Package: {NAME}\n\
             Version: {}\n\
             Architecture: {}\n\
             Maintainer: {MAINTAINER}\n\
             Installed-Size: {}\n\
             Depends: {depends}\n\
             Section: sound\n\
             Priority: optional\n\
             Description: visual theme editor for REAPER\n \
             Design REAPER themes with the mouse and apply them to a running REAPER.\n",
            self.version, self.architecture, self.size
        );
        let folder = self.root.join("DEBIAN");
        fs::create_dir_all(&folder)?;
        fs::write(folder.join("control"), control)?;
        Ok(())
    }

    /// Библиотеки, которые нужны программе, по сведениям самой системы.
    fn libraries(&self, work: &Path) -> Outcome<String> {
        const FIELD: &str = "shlibs:Depends=";
        // Без описания исходного пакета `dpkg-shlibdeps` не работает.
        let folder = work.join("debian");
        fs::create_dir_all(&folder)?;
        fs::write(folder.join("control"), format!("Source: {NAME}\n"))?;
        let program = self.root.join("usr/bin").join(NAME);
        let output = Command::new("dpkg-shlibdeps")
            .arg("-O")
            .arg(&program)
            .current_dir(work)
            .output()?;
        let answer = String::from_utf8(output.stdout)?;
        let mut lines = answer.lines();
        let found = lines.find_map(|line| line.strip_prefix(FIELD));
        Ok(found
            .ok_or_else(|| {
                let reason = String::from_utf8_lossy(&output.stderr);
                format!("dpkg-shlibdeps не назвал библиотеки: {reason}")
            })?
            .to_owned())
    }
}

/// Собирает пакет и возвращает путь к нему.
pub fn package(release: &Release, files: &[File]) -> Outcome<PathBuf> {
    let work = release.target.join("installer");
    let package = Package::new(&work, release.version, release.processor, files)?;
    package.describe(&package.libraries(&work)?)?;
    let path = release.dist.join(package.file_name());
    let status = Command::new("dpkg-deb")
        .args(["--build", "--root-owner-group"])
        .args([package.root(), &path])
        .status()?;
    match status.success() {
        true => Ok(path),
        false => Err("dpkg-deb не собрал пакет".into()),
    }
}
