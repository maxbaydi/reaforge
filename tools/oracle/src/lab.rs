//! Отдельный REAPER для проверки: своя папка настроек, без плагинов и звука.

use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};
use std::{env, fs, thread};

use bridge::{Bridge, BridgeError, ReaperProcess, Runner, ThemeFiles, install};
use image::RgbImage;
use theme_io::ColorFile;

const PROGRAM: &str = r"C:\Program Files\REAPER (x64)\reaper.exe";
const CAPTURE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/capture.py");
const THEME_NAME: &str = "ReaForge Oracle";
const START_TIMEOUT: Duration = Duration::from_secs(20);
const ANSWER_TIMEOUT: Duration = Duration::from_secs(5);
/// Время, за которое REAPER успевает перерисовать окно.
const REPAINT: Duration = Duration::from_millis(400);

const PROJECT: &str = "<REAPER_PROJECT 0.1 \"7.0\" 0\n  <TRACK\n    NAME \"\"\n  >\n>\n";

/// Состояние единственного трека проекта.
pub struct TrackState {
    pub name: &'static str,
    pub height: u32,
    pub selected: bool,
    pub armed: bool,
}

impl TrackState {
    pub const ALL: [Self; 4] = [
        Self::new("высокий", 160, false, false),
        Self::new("базовая высота", 120, false, false),
        Self::new("низкий", 80, false, false),
        Self::new("выделен и пишет", 160, true, true),
    ];

    const fn new(name: &'static str, height: u32, selected: bool, armed: bool) -> Self {
        Self {
            name,
            height,
            selected,
            armed,
        }
    }
}

pub struct Lab {
    root: PathBuf,
    process: Child,
    reaper: ReaperProcess,
    bridge: Bridge<ReaperProcess>,
}

impl Lab {
    pub fn start() -> Result<Self, Box<dyn Error>> {
        // Скрипты уходят в уже открытый REAPER. Если это программа пользователя,
        // проверка сменила бы ему тему.
        if ReaperProcess::is_running() {
            return Err("REAPER уже открыт — закройте его и повторите".into());
        }
        let root = env::temp_dir().join("reaforge-oracle");
        if root.exists() {
            fs::remove_dir_all(&root)?;
        }
        let empty = root.join("empty");
        let profile = root.join("profile");
        fs::create_dir_all(&empty)?;
        fs::create_dir_all(&profile)?;
        let settings = profile.join("reaper.ini");
        fs::write(&settings, settings_text(&empty))?;
        let project = root.join("oracle.rpp");
        fs::write(&project, PROJECT)?;

        let process = Command::new(PROGRAM)
            .arg("-cfgfile")
            .arg(&settings)
            .args(["-newinst", "-nosplash", "-ignoreerrors"])
            .arg(&project)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        let reaper = ReaperProcess::with_settings(settings);
        let bridge = Bridge::new(reaper.clone(), &root.join("bridge"), ANSWER_TIMEOUT)?;
        let lab = Self {
            root,
            process,
            reaper,
            bridge,
        };
        lab.wait_until_ready()?;
        Ok(lab)
    }

    fn wait_until_ready(&self) -> Result<(), Box<dyn Error>> {
        let deadline = Instant::now() + START_TIMEOUT;
        loop {
            match self.bridge.info() {
                Ok(info) if info.resources == self.root.join("profile") => return Ok(()),
                Ok(info) => return Err(format!("ответил другой REAPER: {info:?}").into()),
                Err(BridgeError::StillLoading | BridgeError::NoAnswer)
                    if Instant::now() < deadline => {}
                Err(error) => return Err(error.into()),
            }
        }
    }

    /// Ставит тему с заданным `rtconfig.txt` и включает её.
    pub fn apply(&mut self, layout: &str) -> Result<(), Box<dyn Error>> {
        let colors = ColorFile::new(THEME_NAME).to_text();
        let mut theme = ThemeFiles::new(THEME_NAME, colors);
        theme.add("rtconfig.txt", layout);
        let color_themes = self.bridge.info()?.color_themes();
        let installed = install(&theme, &color_themes)?;
        let started = Instant::now();
        self.bridge.open_theme(&installed.path)?;
        println!("тема применена за {} мс", started.elapsed().as_millis());
        Ok(())
    }

    pub fn set_track(&self, state: &TrackState) -> Result<(), Box<dyn Error>> {
        let script = self.root.join("track.lua");
        let done = self.root.join("track.done");
        let text = format!(
            "local track = reaper.GetTrack(0, 0)\n\
             reaper.SetMediaTrackInfo_Value(track, 'I_HEIGHTOVERRIDE', {})\n\
             reaper.SetMediaTrackInfo_Value(track, 'I_SELECTED', {})\n\
             reaper.SetMediaTrackInfo_Value(track, 'I_RECARM', {})\n\
             reaper.TrackList_AdjustWindows(false)\n\
             io.open([[{}]], 'w'):close()\n",
            state.height,
            u8::from(state.selected),
            u8::from(state.armed),
            done.display()
        );
        fs::write(&script, text)?;
        self.reaper.run(&script)?;
        wait_for(&done)?;
        fs::remove_file(&done)?;
        thread::sleep(REPAINT);
        Ok(())
    }

    pub fn capture(&self, name: &str) -> Result<RgbImage, Box<dyn Error>> {
        let path = self.root.join(format!("{name}.png"));
        let status = Command::new("python")
            .arg(CAPTURE)
            .arg(self.process.id().to_string())
            .arg(&path)
            .status()?;
        if !status.success() {
            return Err("снимок окна не получился".into());
        }
        Ok(image::open(&path)?.into_rgb8())
    }
}

impl Drop for Lab {
    fn drop(&mut self) {
        // Это наш собственный экземпляр: сохранять в нём нечего.
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

fn wait_for(path: &Path) -> Result<(), Box<dyn Error>> {
    let deadline = Instant::now() + ANSWER_TIMEOUT;
    while !path.exists() {
        if Instant::now() > deadline {
            return Err("REAPER не выполнил скрипт".into());
        }
        thread::sleep(Duration::from_millis(20));
    }
    Ok(())
}

/// Настройки: без звука, плагинов, заставки и проверки обновлений.
/// `vstfullstate` отмечает, что пути плагинов уже настроены: иначе REAPER
/// добавит к ним общие папки и начнёт запускать чужие плагины.
fn settings_text(empty: &Path) -> String {
    let empty = empty.display();
    format!(
        "[REAPER]\nvstpath={empty}\nvstpath64={empty}\nclap_path_win64={empty}\n\
         vstfullstate=49989\nverchk=0\nsplash=0\nwnd_x=100\nwnd_y=60\nwnd_w=1300\nwnd_h=760\nleftpanewid=380\n\
         [audioconfig]\nmode=4\n"
    )
}
