//! Названия знаков, картинок и цветов окон.

use catalog::Window;
use project::{Area, Icon};

use crate::pictures;
use crate::text::{LANGUAGE, Language, t};

pub fn window(window: Window) -> &'static str {
    window_in(LANGUAGE(), window)
}

pub fn window_in(language: Language, window: Window) -> &'static str {
    let t = |russian, english| language.choose(russian, english);
    match window {
        Window::Toolbar => t("Тулбары", "Toolbars"),
        Window::Items => t("Кнопки на клипах", "Item buttons"),
        Window::Controls => t("Обозреватель и дорожки", "Explorer and lanes"),
        Window::Tables => t("Менеджер треков", "Track manager"),
        Window::Routing => t("Окно маршрутов и обозреватель", "Routing and explorer"),
        Window::Grounds => t("Фоны, вкладки и прокрутка", "Backgrounds, tabs, scrollbars"),
        Window::Keys => t("Клавиши редактора MIDI", "MIDI editor keys"),
        Window::Marks => t("Метки на клипах и индикаторах", "Marks on items and meters"),
        Window::Rare => t("Редкие кнопки", "Rare buttons"),
        Window::Info => t("Сведения о треке", "Track information"),
    }
}

pub fn area(area: Area) -> &'static str {
    area_in(LANGUAGE(), area)
}

pub fn area_in(language: Language, area: Area) -> &'static str {
    let t = |russian, english| language.choose(russian, english);
    match area {
        Area::Windows => t("Окна", "Windows"),
        Area::Lists => t("Списки", "Lists"),
        Area::Arrange => t("Аранжировка", "Arrange"),
        Area::Markers => t("Маркеры и регионы", "Markers and regions"),
        Area::Items => t("Клипы", "Items"),
        Area::Lanes => t("Дорожки", "Lanes"),
        Area::Tracks => t("Панели треков", "Track panels"),
        Area::Mixer => t("Микшер", "Mixer"),
        Area::Meters => t("Индикаторы", "Meters"),
        Area::Transport => t("Транспорт", "Transport"),
        Area::Envelopes => t("Огибающие", "Envelopes"),
        Area::Midi => t("Редактор MIDI", "MIDI editor"),
        Area::Wiring => t("Схема соединений", "Wiring"),
        Area::Groups => t("Группы треков", "Track groups"),
    }
}

/// Название картинки вне панелей: «Сетка, включено».
pub fn window_image(name: &str) -> String {
    window_image_in(LANGUAGE(), name)
}

pub fn window_image_in(language: Language, name: &str) -> String {
    let t = |russian, english| language.choose(russian, english);
    if let Some(title) = pictures::name_in(language, name) {
        return title.to_owned();
    }
    let plain = name.strip_suffix("_sel");
    if let Some(title) = plain.and_then(|name| pictures::name_in(language, name)) {
        return format!("{title}, {}", t("выделено", "selected"));
    }
    let title = match art::window_icon(name) {
        Some(sign) => icon_in(language, sign),
        None => t("Пустая кнопка", "Blank button"),
    };
    let (name, tone) = match name.strip_suffix("_dark") {
        Some(name) => (name, Some(t("тёмное окно", "dark window"))),
        None => (name, None),
    };
    let state = match name.rsplit_once('_') {
        Some((_, "on" | "sel")) => Some(t("включено", "on")),
        Some((_, "off")) => Some(t("выключено", "off")),
        Some((_, "partial")) => Some(t("частично", "partly")),
        Some((_, "norm")) => Some(t("обычная", "normal")),
        Some((_, "inv")) => Some(t("перевёрнута", "inverted")),
        _ => None,
    };
    let parts = [Some(title), state, tone].into_iter().flatten();
    parts.collect::<Vec<_>>().join(", ")
}

/// Название состояния элемента.
pub fn state(state: &str) -> &'static str {
    match state.strip_suffix("-vertical").unwrap_or(state) {
        "normal" => t("Обычное", "Normal"),
        "on" => t("Включено", "On"),
        "off" => t("Выключено", "Off"),
        "empty" => t("Пусто", "Empty"),
        "knob" => t("Ручка", "Knob"),
        "background" => t("Фон", "Background"),
        "selected" => t("Выделено", "Selected"),
        "track" => t("Жёлоб", "Groove"),
        "thumb" => t("Движок", "Thumb"),
        "bypass" => t("Обход", "Bypassed"),
        "offline" => t("Выгружено", "Offline"),
        "mute" => t("Без звука", "Muted"),
        "meter" | "strip" => t("Полосы", "Bars"),
        "overlay" => t("Поверх", "Overlay"),
        "clip" => t("Перегрузка", "Clip"),
        "auto" => t("Авто", "Auto"),
        "auto-on" => t("Авто, включено", "Auto, on"),
        "no-record" => t("Без записи", "No recording"),
        "auto-no-record" => t("Авто, без записи", "Auto, no recording"),
        "defeat" => t("Защита от соло", "Solo safe"),
        "trim" => t("Подстройка", "Trim"),
        "read" => t("Чтение", "Read"),
        "touch" => t("Касание", "Touch"),
        "write" => t("Запись", "Write"),
        "latch" => t("Удержание", "Latch"),
        "preview" => t("Прослушивание", "Preview"),
        "send" => t("Посылы", "Sends"),
        "send-off" => t("Посылы, мастер выключен", "Sends, master off"),
        "receive" => t("Приёмы", "Receives"),
        "receive-off" => t("Приёмы, мастер выключен", "Receives, master off"),
        "both" => t("Посылы и приёмы", "Sends and receives"),
        "both-off" => t(
            "Посылы и приёмы, мастер выключен",
            "Sends and receives, master off",
        ),
        "none" => t("Нет посылов", "No sends"),
        "none-off" => t("Нет посылов, мастер выключен", "No sends, master off"),
        "input" => t("Вход", "Input"),
        "output" => t("Выход", "Output"),
        "folder" => t("Папка", "Folder"),
        "folder-selected" => t("Выделенная папка", "Selected folder"),
        "last" => t("Последний", "Last"),
        "small" => t("Мелкие", "Small"),
        "tiny" => t("Свёрнутые", "Collapsed"),
        "time" => t("Время", "Time"),
        "beat" => t("Доли", "Beats"),
        "sync" => t("Синхронно", "Synced"),
        "sync-on" => t("Синхронно, включено", "Synced, on"),
        "item" => t("В клипы", "Into items"),
        "item-on" => t("В клипы, включено", "Into items, on"),
        "loop" => t("Петля", "Loop"),
        "loop-on" => t("Петля, включено", "Loop, on"),
        "error" => t("Ошибка", "Error"),
        _ => t("Другое", "Other"),
    }
}

pub fn icon(icon: Icon) -> &'static str {
    icon_in(LANGUAGE(), icon)
}

pub fn icon_in(language: Language, icon: Icon) -> &'static str {
    let t = |russian, english| language.choose(russian, english);
    match icon {
        Icon::Mute => t("Мьют", "Mute"),
        Icon::Solo => t("Соло", "Solo"),
        Icon::SoloSafe => t("Защита от соло", "Solo safe"),
        Icon::Record => t("Запись", "Record"),
        Icon::RecordAuto => t("Автозапись", "Auto record"),
        Icon::RecordItem => t("Запись в клипы", "Record into items"),
        Icon::RecordLoop => t("Запись по кругу", "Loop record"),
        Icon::NoRecord => t("Запрещено", "Not allowed"),
        Icon::Input => t("Вход", "Input"),
        Icon::Output => t("Выход", "Output"),
        Icon::Speaker => t("Динамик", "Speaker"),
        Icon::SpeakerAuto => t("Динамик, авто", "Speaker, auto"),
        Icon::Phase => t("Фаза", "Phase"),
        Icon::Effects => t("Эффекты", "Effects"),
        Icon::InputEffects => t("Эффекты входа", "Input effects"),
        Icon::Power => t("Питание", "Power"),
        Icon::Route => t("Маршруты", "Routing"),
        Icon::Send => t("Посыл", "Send"),
        Icon::Receive => t("Приём", "Receive"),
        Icon::SendReceive => t("Посыл и приём", "Send and receive"),
        Icon::Envelope => t("Огибающая", "Envelope"),
        Icon::Read => t("Чтение", "Read"),
        Icon::Touch => t("Касание", "Touch"),
        Icon::Write => t("Запись автоматизации", "Write"),
        Icon::Latch => t("Удержание", "Latch"),
        Icon::Preview => t("Прослушивание", "Preview"),
        Icon::Mono => t("Моно", "Mono"),
        Icon::Stereo => t("Стерео", "Stereo"),
        Icon::FolderOpen => t("Папка открыта", "Folder open"),
        Icon::FolderClosed => t("Папка закрыта", "Folder closed"),
        Icon::FolderEnd => t("Конец папки", "End of folder"),
        Icon::RowsFull => t("Три строки", "Three rows"),
        Icon::RowsSmall => t("Две строки", "Two rows"),
        Icon::RowsTiny => t("Одна строка", "One row"),
        Icon::Menu => t("Меню", "Menu"),
        Icon::Close => t("Закрыть", "Close"),
        Icon::Learn => t("Обучение", "Learn"),
        Icon::Wave => t("Волна", "Wave"),
        Icon::Home => t("В начало", "Go to start"),
        Icon::End => t("В конец", "Go to end"),
        Icon::Stop => t("Стоп", "Stop"),
        Icon::Play => t("Воспроизведение", "Play"),
        Icon::PlaySync => t("Воспроизведение синхронно", "Synced play"),
        Icon::Pause => t("Пауза", "Pause"),
        Icon::Repeat => t("Повтор", "Repeat"),
        Icon::Beat => t("Доли", "Beats"),
        Icon::Clock => t("Время", "Time"),
        Icon::Star => t("Звезда", "Star"),
        Icon::New => t("Новый проект", "New project"),
        Icon::Open => t("Открыть", "Open"),
        Icon::Save => t("Сохранить", "Save"),
        Icon::Settings => t("Настройки", "Settings"),
        Icon::Undo => t("Отменить", "Undo"),
        Icon::Redo => t("Повторить", "Redo"),
        Icon::Revert => t("Вернуть сохранённое", "Revert"),
        Icon::Metronome => t("Метроном", "Metronome"),
        Icon::Crossfade => t("Кроссфейд", "Crossfade"),
        Icon::Group => t("Группа", "Group"),
        Icon::RippleOne => t("Сдвиг на треке", "Ripple, one track"),
        Icon::RippleAll => t("Сдвиг на всех треках", "Ripple, all tracks"),
        Icon::Ripple => t("Сдвиг выключен", "Ripple off"),
        Icon::MoveEnvelopes => t("Огибающие с клипами", "Envelopes move with items"),
        Icon::Grid => t("Сетка", "Grid"),
        Icon::Snap => t("Привязка", "Snap"),
        Icon::SnapRelative => t("Относительная привязка", "Relative snap"),
        Icon::Lock => t("Замок", "Lock"),
        Icon::Unlock => t("Открытый замок", "Unlocked"),
        Icon::Dock => t("Док", "Docker"),
        Icon::Filter => t("Фильтр", "Filter"),
        Icon::Quantize => t("Квантование", "Quantize"),
        Icon::Replace => t("Замена", "Replace"),
        Icon::ItemSelect => t("Выбор клипа", "Item selection"),
        Icon::TrackSelect => t("Выбор трека", "Track selection"),
        Icon::PianoRoll => t("Пианоролл", "Piano roll"),
        Icon::NamedNotes => t("Ноты с именами", "Named notes"),
        Icon::EventList => t("Список событий", "Event list"),
        Icon::Notation => t("Ноты", "Notation"),
        Icon::Step => t("Пошаговый ввод", "Step input"),
        Icon::Note => t("Заметка", "Note"),
        Icon::Pool => t("Общий источник", "Pooled"),
        Icon::Take => t("Дубли", "Takes"),
        Icon::Up => t("Вверх", "Up"),
        Icon::Down => t("Вниз", "Down"),
        Icon::Left => t("Назад", "Back"),
        Icon::Right => t("Вперёд", "Forward"),
        Icon::Refresh => t("Обновить", "Refresh"),
        Icon::Visible => t("Видно", "Visible"),
        Icon::Hidden => t("Скрыто", "Hidden"),
        Icon::Target => t("Цель", "Target"),
        Icon::Remove => t("Удалить", "Remove"),
    }
}
