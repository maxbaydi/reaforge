//! Открытый REAPER как процесс системы.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;

use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

use crate::{BridgeError, Runner};

const PROGRAM: &str = "reaper";

/// Экземпляр REAPER, найденный среди процессов.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Instance {
    pub program: PathBuf,
    /// Открыто ли главное окно. До этого скрипт передать некому.
    pub has_window: bool,
}

/// Находит открытый REAPER, где бы он ни был установлен, и передаёт ему скрипт.
#[derive(Clone, Debug, Default)]
pub struct ReaperProcess {
    settings: Option<PathBuf>,
}

impl ReaperProcess {
    /// Для REAPER, запущенного с отдельным файлом настроек. Если он закроется в
    /// момент передачи, система откроет его же, а не REAPER пользователя.
    pub fn with_settings(settings: PathBuf) -> Self {
        Self {
            settings: Some(settings),
        }
    }

    pub fn is_running() -> bool {
        !instances().is_empty()
    }

    /// Команда, которая передаёт скрипт уже открытому REAPER.
    fn forward(&self, program: &Path, script: &Path) -> Command {
        let bundle = program
            .ancestors()
            .find(|path| path.extension().is_some_and(|extension| extension == "app"));
        if let Some(bundle) = bundle {
            // На macOS файлы открытой программе передаёт система.
            let mut command = Command::new("open");
            command.arg("-a").arg(bundle).arg(script);
            return command;
        }
        let mut command = Command::new(program);
        if let Some(settings) = &self.settings {
            command.arg("-cfgfile").arg(settings);
        }
        command.arg("-nonewinst").arg(script);
        command
    }
}

impl Runner for ReaperProcess {
    fn run(&self, script: &Path) -> Result<(), BridgeError> {
        let program = ready_instance(&instances())?;
        let mut child = self
            .forward(&program, script)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|source| BridgeError::Io {
                path: program,
                source,
            })?;
        // Посредник завершается сам; его остаётся только дождаться.
        thread::spawn(move || child.wait());
        Ok(())
    }
}

/// Программа, которой можно передать скрипт. Без этой проверки команда
/// запустила бы ещё один REAPER.
pub fn ready_instance(instances: &[Instance]) -> Result<PathBuf, BridgeError> {
    if instances.is_empty() {
        return Err(BridgeError::NotRunning);
    }
    instances
        .iter()
        .find(|instance| instance.has_window)
        .map(|instance| instance.program.clone())
        .ok_or(BridgeError::StillLoading)
}

fn instances() -> Vec<Instance> {
    let mut system = System::new();
    let kind = ProcessRefreshKind::nothing().with_exe(UpdateKind::Always);
    system.refresh_processes_specifics(ProcessesToUpdate::All, true, kind);
    let is_reaper = |program: &Path| {
        program
            .file_stem()
            .is_some_and(|stem| stem.eq_ignore_ascii_case(PROGRAM))
    };
    system
        .processes()
        .iter()
        .filter_map(|(pid, process)| Some((pid.as_u32(), process.exe()?)))
        .filter(|(_, program)| is_reaper(program))
        .map(|(pid, program)| Instance {
            program: program.to_path_buf(),
            has_window: has_main_window(pid),
        })
        .collect()
}

#[cfg(windows)]
fn has_main_window(pid: u32) -> bool {
    const MAIN_WINDOW_CLASS: &str = "REAPERwnd";
    let mut found = false;
    // Прерванный перебор система считает ошибкой, поэтому итог — только `found`.
    let _ = winsafe::EnumWindows(|window| {
        found = window.GetWindowThreadProcessId().1 == pid
            && window.IsWindowVisible()
            && window
                .GetClassName()
                .is_ok_and(|class| class == MAIN_WINDOW_CLASS);
        !found
    });
    found
}

/// На macOS скрипт передаёт система, на Linux окно без X11 не проверить.
#[cfg(not(windows))]
fn has_main_window(_pid: u32) -> bool {
    true
}
