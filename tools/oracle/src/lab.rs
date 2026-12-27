//! Отдельный REAPER для проверки: своя папка настроек, без плагинов и звука.

use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};
use std::{env, fs, thread};

use bridge::{ARCHIVE_EXTENSION, Bridge, ReaperProcess, Step, ThemeFiles, archive, install};
use catalog::Panel;
use walter::Area;

use crate::picture::Picture;

pub type Outcome<T> = Result<T, Box<dyn Error>>;

const PROGRAM: &str = r"C:\Program Files\REAPER (x64)\reaper.exe";
const CAPTURE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/capture.py");
const SESSION: &str = include_str!("session.lua");
const SETTINGS: &str = "reaper.ini";
const START_TIMEOUT: Duration = Duration::from_secs(60);
const ANSWER_TIMEOUT: Duration = Duration::from_secs(10);
const POLL_INTERVAL: Duration = Duration::from_millis(10);
/// Время, за которое REAPER успевает перерисовать окно.
const REPAINT: Duration = Duration::from_millis(300);

/// Сколько треков в проекте. У первого открыта огибающая громкости.
pub const TRACKS: usize = 5;

/// Состояние трека, которое меняют проверки.
#[derive(Clone, Copy, Debug)]
pub struct Track {
    pub height: u32,
    pub selected: bool,
    pub armed: bool,
}

/// Где REAPER показывает панели трека, относительно первого трека.
#[derive(Clone, Copy, Debug)]
pub struct Position {
    pub tcp_y: f32,
    pub tcp_height: f32,
    pub mcp_x: f32,
    pub mcp_width: f32,
}

/// Проверочный REAPER. Команды идут через файлы в его собственной папке, поэтому
/// к другому открытому REAPER проверка не обращается.
pub struct Lab {
    root: PathBuf,
    process: Child,
}

impl Lab {
    pub fn start() -> Outcome<Self> {
        // Команды сюда не попадут, но мост редактора обращается к любому
        // открытому REAPER и мог бы ответить от имени программы пользователя.
        if ReaperProcess::is_running() {
            return Err("REAPER уже открыт — закройте его и повторите".into());
        }
        let root = env::temp_dir().join("reaforge-oracle");
        if root.exists() {
            fs::remove_dir_all(&root)?;
        }
        let profile = root.join("profile");
        let empty = root.join("empty");
        for folder in [&empty, &profile.join("session"), &profile.join("Scripts")] {
            fs::create_dir_all(folder)?;
        }
        fs::write(profile.join("Scripts").join("__startup.lua"), SESSION)?;
        let settings = profile.join(SETTINGS);
        fs::write(&settings, settings_text(&empty))?;
        let project = root.join("oracle.rpp");
        fs::write(&project, project_text())?;

        let process = Command::new(PROGRAM)
            .arg("-cfgfile")
            .arg(&settings)
            .args(["-newinst", "-nosplash", "-ignoreerrors"])
            .arg(&project)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        let lab = Self { root, process };
        lab.run_within("return 'ready'", START_TIMEOUT)?;
        Ok(lab)
    }

    /// Папка со снимками.
    pub fn root(&self) -> &Path {
        &self.root
    }

    fn profile(&self) -> PathBuf {
        self.root.join("profile")
    }

    /// Мост редактора к проверочному REAPER.
    fn bridge(&self) -> Outcome<Bridge<ReaperProcess>> {
        let reaper = ReaperProcess::with_settings(self.profile().join(SETTINGS));
        Ok(Bridge::new(
            reaper,
            &self.root.join("bridge"),
            ANSWER_TIMEOUT,
        )?)
    }

    /// Меняет настройки вида REAPER тем же путём, что и редактор. Возвращает
    /// шаги, которые вернут прежние.
    pub fn set_view(&self, steps: &[Step]) -> Outcome<Vec<Step>> {
        Ok(self.bridge()?.set_view(steps)?)
    }

    /// Проверяет, что проверочный REAPER отвечает мосту редактора.
    pub fn check_bridge(&self) -> Outcome<()> {
        let info = self.bridge()?.info()?;
        if info.resources != self.profile() {
            return Err(format!("ответил другой REAPER: {info:?}").into());
        }
        Ok(())
    }

    /// Ставит тему и включает её. Возвращает предупреждения REAPER о раскладке.
    pub fn apply(&self, theme: &ThemeFiles) -> Outcome<Vec<String>> {
        let installed = install(theme, &self.profile().join("ColorThemes"))?;
        self.open(&installed.path, &installed.path)
    }

    /// Включает тему, собранную в один файл. REAPER сам кладёт её к остальным.
    pub fn apply_archive(&self, theme: &ThemeFiles) -> Outcome<Vec<String>> {
        let name = format!("Архив.{ARCHIVE_EXTENSION}");
        let path = self.root.join(&name);
        archive(theme, &path)?;
        self.open(&path, &self.profile().join("ColorThemes").join(name))
    }

    /// Открывает тему и ждёт, что REAPER включит её по пути `shown`.
    fn open(&self, path: &Path, shown: &Path) -> Outcome<Vec<String>> {
        let (path, shown) = (path.display(), shown.display());
        self.run(&format!(
            "reaper.ClearConsole()\nreaper.OpenColorThemeFile([[{path}]])\n\
             local theme = reaper.GetLastColorThemeFile()\n\
             assert(theme == [[{shown}]], 'включилась другая тема: ' .. theme)"
        ))?;
        Ok(self.capture("theme")?.1)
    }

    /// Выполняет код Lua внутри REAPER.
    pub fn run(&self, code: &str) -> Outcome<String> {
        self.run_within(code, ANSWER_TIMEOUT)
    }

    fn run_within(&self, code: &str, timeout: Duration) -> Outcome<String> {
        let session = self.profile().join("session");
        let (draft, command) = (session.join("draft.lua"), session.join("command.lua"));
        fs::write(&draft, code)?;
        fs::rename(&draft, &command)?;
        let path = session.join("answer.txt");
        let deadline = Instant::now() + timeout;
        while !path.exists() {
            if Instant::now() > deadline {
                return Err("REAPER не выполнил команду".into());
            }
            thread::sleep(POLL_INTERVAL);
        }
        let answer = fs::read_to_string(&path)?;
        fs::remove_file(&path)?;
        match answer.split_once('\n') {
            Some(("ok", result)) => Ok(result.to_owned()),
            _ => Err(answer.into()),
        }
    }

    pub fn set_tracks(&self, tracks: &[Track; TRACKS]) -> Outcome<()> {
        let mut code = String::new();
        for (index, track) in tracks.iter().enumerate() {
            let (selected, armed) = (u8::from(track.selected), u8::from(track.armed));
            code.push_str(&format!(
                "do local track = reaper.GetTrack(0, {index})\n\
                 reaper.SetMediaTrackInfo_Value(track, 'I_HEIGHTOVERRIDE', {})\n\
                 reaper.SetMediaTrackInfo_Value(track, 'I_SELECTED', {selected})\n\
                 reaper.SetMediaTrackInfo_Value(track, 'I_RECARM', {armed}) end\n",
                track.height
            ));
        }
        code.push_str("reaper.TrackList_AdjustWindows(false)");
        self.run(&code)?;
        Ok(())
    }

    /// Включает макет. Пустое имя — основной вид.
    pub fn set_layout(&self, panel: Panel, layout: &str) -> Outcome<()> {
        // В именах разделов REAPER вместо точки — подчёркивание.
        let section = panel.prefix().replace('.', "_");
        self.run(&format!(
            "reaper.ThemeLayout_SetLayout('{section}', [[{layout}]])"
        ))?;
        Ok(())
    }

    pub fn positions(&self) -> Outcome<Vec<Position>> {
        let answer = self.run(
            "local lines = {}\n\
             for index = 0, reaper.CountTracks(0) - 1 do\n\
               local track, values = reaper.GetTrack(0, index), {}\n\
               for _, name in ipairs({'I_TCPY', 'I_TCPH', 'I_MCPX', 'I_MCPW'}) do\n\
                 values[#values + 1] = string.format('%d', reaper.GetMediaTrackInfo_Value(track, name))\n\
               end\n\
               lines[#lines + 1] = table.concat(values, ' ')\n\
             end\n\
             return table.concat(lines, '\\n')",
        )?;
        answer
            .lines()
            .map(|line| {
                let values: Vec<f32> = line.split(' ').map(str::parse).collect::<Result<_, _>>()?;
                let [tcp_y, tcp_height, mcp_x, mcp_width] = values[..] else {
                    return Err(format!("непонятный ответ REAPER: {line}").into());
                };
                Ok(Position {
                    tcp_y,
                    tcp_height,
                    mcp_x,
                    mcp_width,
                })
            })
            .collect()
    }

    /// Снимок главного окна и строки, которые REAPER вывел в консоль.
    pub fn capture(&self, name: &str) -> Outcome<(Picture, Vec<String>)> {
        self.capture_window(name, None)
    }

    /// Снимок окна с этим классом или началом заголовка; `None` — главное окно. С
    /// размером окно сначала растягивается до него.
    pub fn capture_window(
        &self,
        name: &str,
        window: Option<(&str, Option<(u32, u32)>)>,
    ) -> Outcome<(Picture, Vec<String>)> {
        thread::sleep(REPAINT);
        let path = self.root.join(format!("{name}.png"));
        let size = window.and_then(|(_, size)| size);
        let size = size.map(|(width, height)| [width.to_string(), height.to_string()]);
        let output = Command::new("python")
            .arg(CAPTURE)
            .arg(self.process.id().to_string())
            .arg(&path)
            .args(window.map(|(window, _)| window))
            .args(size.into_iter().flatten())
            .output()?;
        if !output.status.success() {
            let reason = String::from_utf8_lossy(&output.stderr);
            return Err(format!("снимок окна не получился: {reason}").into());
        }
        let console = String::from_utf8(output.stdout)?;
        let lines = console.lines().filter(|line| !line.trim().is_empty());
        Ok((
            Picture::new(image::open(&path)?.into_rgb8()),
            lines.map(str::to_owned).collect(),
        ))
    }
}

impl Drop for Lab {
    fn drop(&mut self) {
        // Это наш собственный экземпляр: сохранять в нём нечего.
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

/// Часть элемента, которая помещается на панели.
pub fn visible(area: Area, (width, height): (f32, f32)) -> Option<Area> {
    let shown = Area {
        left: area.left.max(0.0),
        top: area.top.max(0.0),
        right: area.right.min(width),
        bottom: area.bottom.min(height),
    };
    (!shown.is_empty()).then_some(shown)
}

fn project_text() -> String {
    const ENVELOPE: &str = "    <VOLENV2\n      ACT 1 -1\n      VIS 1 1 1\n      LANEHEIGHT 48 0\n\
         \x20     ARM 0\n      PT 0 1 0\n    >\n";
    let tracks: String = (0..TRACKS)
        .map(|index| {
            let envelope = if index == 0 { ENVELOPE } else { "" };
            format!("  <TRACK\n    NAME \"\"\n{envelope}  >\n")
        })
        .collect();
    format!("<REAPER_PROJECT 0.1 \"7.0\" 0\n{tracks}>\n")
}

/// Настройки: без звука, плагинов, заставки и проверки обновлений; транспорт
/// закреплён, микшер закреплён внизу и закрыт.
/// `vstfullstate` отмечает, что пути плагинов уже настроены: иначе REAPER
/// добавит к ним общие папки и начнёт запускать чужие плагины.
fn settings_text(empty: &Path) -> String {
    let empty = empty.display();
    format!(
        "[REAPER]\nvstpath={empty}\nvstpath64={empty}\nclap_path_win64={empty}\n\
         vstfullstate=49989\nverchk=0\nsplash=0\nwnd_x=60\nwnd_y=20\nwnd_w=1500\nwnd_h=980\nleftpanewid=380\n\
         dockheight=400\nmixwnd_dock=1\nmixwnd_vis=0\ntransport_dock=1\ntransport_vis=1\n\
         [audioconfig]\nmode=4\n"
    )
}
