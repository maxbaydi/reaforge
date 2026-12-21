//! Выбор экземпляра REAPER, которому можно передать скрипт.

use std::path::{Path, PathBuf};

use bridge::{BridgeError, Instance, ready_instance};

fn instance(program: &str, has_window: bool) -> Instance {
    Instance {
        program: PathBuf::from(program),
        has_window,
    }
}

#[test]
fn script_goes_only_to_a_reaper_with_a_window() {
    // Пока главного окна нет, `-nonewinst` открыла бы второй REAPER.
    let loading = ready_instance(&[instance("a/reaper.exe", false)]);
    assert!(matches!(loading, Err(BridgeError::StillLoading)));
    assert!(matches!(ready_instance(&[]), Err(BridgeError::NotRunning)));

    // Проверка плагинов — отдельный процесс REAPER без окна.
    let both = [
        instance("scan/reaper.exe", false),
        instance("main/reaper.exe", true),
    ];
    assert_eq!(ready_instance(&both).unwrap(), Path::new("main/reaper.exe"));
}
