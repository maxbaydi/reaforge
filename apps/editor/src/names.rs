//! Названия панелей, элементов, свойств и состояний на языке пользователя.

use catalog::{CUSTOM_PREFIX, Flag, Panel, Property, View};
use editing::New;
use project::{Condition, Design, Flow, Project};

use crate::text::{LANGUAGE, Language, t};

pub fn panel(panel: Panel) -> &'static str {
    panel_in(LANGUAGE(), panel)
}

pub fn panel_in(language: Language, panel: Panel) -> &'static str {
    let t = |russian, english| language.choose(russian, english);
    match panel {
        Panel::Track => t("Треки", "Tracks"),
        Panel::Mixer => t("Микшер", "Mixer"),
        Panel::MasterTrack => t("Мастер в треках", "Master track"),
        Panel::MasterMixer => t("Мастер в микшере", "Master in mixer"),
        Panel::Envelope => t("Огибающие", "Envelopes"),
        Panel::Transport => t("Транспорт", "Transport"),
    }
}

pub fn flag(flag: Flag) -> &'static str {
    match flag {
        Flag::Selected => t("Выделен", "Selected"),
        Flag::Armed => t("Запись включена", "Record armed"),
        Flag::Folder => t("Папка", "Folder"),
        Flag::FolderEnd => t("Последний в папке", "Last in folder"),
        Flag::InFolder => t("Внутри папки", "Inside a folder"),
        Flag::Colored => t("Свой цвет", "Custom color"),
        Flag::WidePan => t("Панорама с шириной", "Pan with width"),
        Flag::HasEffects => t("Есть эффекты", "Has effects"),
        Flag::HasParameters => t("Есть параметры эффектов", "Has effect parameters"),
        Flag::HasSends => t("Есть посылы", "Has sends"),
        Flag::MixerVisible => t("Микшер открыт", "Mixer open"),
        Flag::EffectEnvelope => t("Параметр эффекта", "Effect parameter"),
        Flag::Docked => t("Закреплён", "Docked"),
        Flag::Centered => t("По центру", "Centered"),
        Flag::RateShown => t("Скорость показана", "Rate shown"),
        Flag::SignatureShown => t("Размер показан", "Signature shown"),
    }
}

/// Название элемента или группы.
pub fn item(design: &Design, panel: Panel, id: &str) -> String {
    item_in(LANGUAGE(), design, panel, id)
}

pub fn item_in(language: Language, design: &Design, panel: Panel, id: &str) -> String {
    let t = |russian, english| language.choose(russian, english);
    if let Some(group) = design.groups.iter().find(|group| group.id == id) {
        return group_name(language, &group.id, group.flow);
    }
    let own = design.elements.iter().find(|element| element.id == id);
    if let Some(custom) = own.and_then(|element| element.custom.as_ref()) {
        let name = id.strip_prefix(CUSTOM_PREFIX).unwrap_or(id);
        let kind = match custom {
            custom if !custom.action.is_empty() => t("Кнопка", "Button"),
            custom if !custom.text.is_empty() => return format!("«{}»", custom.text),
            custom if custom.picture => t("Рисунок", "Picture"),
            _ => t("Подложка", "Backdrop"),
        };
        return format!("{kind} {name}");
    }
    element_in(language, panel, id).to_owned()
}

/// Группы, созданные мышью, называются `row1` и `column2`.
fn group_name(language: Language, id: &str, flow: Flow) -> String {
    let t = |russian, english| language.choose(russian, english);
    let (prefix, name) = match flow {
        Flow::Row => ("row", t("Ряд", "Row")),
        Flow::Column => ("column", t("Колонка", "Column")),
    };
    match id.strip_prefix(prefix).map(str::parse::<u32>) {
        Some(Ok(number)) => format!("{name} {number}"),
        _ => id.to_owned(),
    }
}

/// Название того, что можно добавить на панель.
pub fn new(panel: Panel, new: New) -> &'static str {
    match new {
        New::Known(id) => element(panel, id),
        New::Text => t("Надпись", "Label"),
        New::Button => t("Кнопка с действием", "Action button"),
        New::Fill => t("Подложка", "Backdrop"),
        New::Picture => t("Рисунок", "Picture"),
    }
}

/// Название элемента REAPER.
pub fn element(panel: Panel, id: &str) -> &'static str {
    element_in(LANGUAGE(), panel, id)
}

pub fn element_in(language: Language, panel: Panel, id: &str) -> &'static str {
    let t = |russian, english| language.choose(russian, english);
    match id {
        "trackidx" => t("Номер трека", "Track number"),
        "label" if panel == Panel::Envelope => t("Название огибающей", "Envelope name"),
        "label" => t("Название", "Name"),
        "folder" => t("Папка", "Folder"),
        "foldercomp" => t("Высота вложенных", "Child height"),
        "recarm" => t("Запись", "Record arm"),
        "recmon" => t("Мониторинг", "Input monitoring"),
        "recmode" => t("Режим записи", "Record mode"),
        "recinput" => t("Вход записи", "Record input"),
        "mute" => t("Мьют", "Mute"),
        "solo" => t("Соло", "Solo"),
        "phase" => t("Фаза", "Phase"),
        "io" => t("Маршруты", "Routing"),
        "env" => t("Автоматизация", "Automation"),
        "fx" => t("Эффекты", "Effects"),
        "fxbyp" => t("Обход эффектов", "Effects bypass"),
        "fxin" => t("Эффекты входа", "Input effects"),
        "volume" => t("Громкость", "Volume"),
        "pan" => t("Панорама", "Pan"),
        "width" => t("Ширина стерео", "Stereo width"),
        "volume.label" => t("Значение громкости", "Volume value"),
        "pan.label" => t("Значение панорамы", "Pan value"),
        "width.label" => t("Значение ширины", "Width value"),
        "meter" => t("Индикатор", "Meter"),
        "infoblock" => t("Сведения о треке", "Track info"),
        "fxlist" => t("Список эффектов", "Effects list"),
        "sendlist" => t("Список посылов", "Sends list"),
        "fxparm" => t("Параметры эффектов", "Effect parameters"),
        "fxembed" => t("Окно эффекта", "Embedded effect"),
        "fxembedheader" => t("Шапка окна эффекта", "Embedded effect header"),
        "extmixer.position" => t("Эффекты и посылы", "Effects and sends"),
        "mono" => t("Моно", "Mono"),
        "menubutton" => t("Меню мастера", "Master menu"),
        "arm" => t("Запись автоматизации", "Envelope arm"),
        "bypass" => t("Обход", "Bypass"),
        "hide" => t("Скрыть огибающую", "Hide envelope"),
        "learn" => t("Обучение", "Learn"),
        "mod" => t("Модуляция", "Modulation"),
        "fader" => t("Фейдер", "Fader"),
        "value" => t("Значение", "Value"),
        "rew" => t("В начало", "Go to start"),
        "fwd" => t("В конец", "Go to end"),
        "stop" => t("Стоп", "Stop"),
        "play" => t("Воспроизведение", "Play"),
        "pause" => t("Пауза", "Pause"),
        "rec" => t("Запись", "Record"),
        "repeat" => t("Повтор", "Repeat"),
        "automode" => t("Режим автоматизации", "Automation mode"),
        "status" => t("Время и состояние", "Time and status"),
        "sel" => t("Выделение времени", "Time selection"),
        "bpm.edit" => t("Темп", "Tempo"),
        "bpm.tap" => t("Настучать темп", "Tap tempo"),
        "curtimesig" => t("Размер такта", "Time signature"),
        "timebase" => t("Привязка ко времени", "Timebase"),
        "rate" => t("Скорость", "Play rate"),
        "rate.fader" => t("Фейдер скорости", "Play rate fader"),
        _ => t("Элемент", "Element"),
    }
}

pub fn property(property: Property) -> &'static str {
    use Property as P;
    match property {
        P::Visible => t("Показывать", "Visible"),
        P::X => "X",
        P::Y => "Y",
        P::Width => t("Ширина", "Width"),
        P::Height => t("Высота", "Height"),
        P::AnchorLeft => t("Левый край", "Left edge"),
        P::AnchorTop => t("Верхний край", "Top edge"),
        P::AnchorRight => t("Правый край", "Right edge"),
        P::AnchorBottom => t("Нижний край", "Bottom edge"),
        P::Grow => t("Забирать свободное место", "Take free space"),
        P::Stretch => t("Растянуть поперёк", "Stretch across"),
        P::Gap => t("Промежуток", "Gap"),
        P::CrossAlign => t("Поперёк группы", "Across the group"),
        P::MinWidth => t("Наименьшая ширина", "Minimum width"),
        P::MinHeight => t("Наименьшая высота", "Minimum height"),
        P::MaxWidth => t("Наибольшая ширина", "Maximum width"),
        P::MaxHeight => t("Наибольшая высота", "Maximum height"),
        P::DockedHeight => t("Высота в доке", "Docked height"),
        P::SiblingIndent => t("Отступ при переносе рядом", "Drop indent, sibling"),
        P::ChildIndent => t("Отступ при переносе внутрь", "Drop indent, child"),
        P::Color => t("Цвет текста", "Text color"),
        P::Background => t("Фон", "Background"),
        P::Font => t("Шрифт", "Font"),
        P::MarginLeft => t("Отступ слева", "Left margin"),
        P::MarginTop => t("Отступ сверху", "Top margin"),
        P::MarginRight => t("Отступ справа", "Right margin"),
        P::MarginBottom => t("Отступ снизу", "Bottom margin"),
        P::Align => t("Выравнивание", "Alignment"),
        P::Pointer => t("Цвет указателя", "Pointer color"),
        P::ZeroLine => t("Отметка нуля", "Zero line"),
        P::Knob => t("Вид", "Look"),
        P::RowHeight => t("Высота строки", "Row height"),
        P::MinColumn => t("Наименьшая колонка", "Minimum column"),
        P::MaxColumn => t("Наибольшая колонка", "Maximum column"),
        P::LineSpacing => t("Промежуток строк", "Line spacing"),
        P::ScrollbarGap => t("Отступ прокрутки", "Scrollbar gap"),
        P::ScrollbarWidth => t("Ширина прокрутки", "Scrollbar width"),
        P::ScrollButton => t("Кнопки прокрутки", "Scroll buttons"),
        P::ColumnGap => t("Промежуток колонок", "Column gap"),
        P::InstanceAlign => t("Выравнивание эффекта", "Effect name alignment"),
        P::ShowParameters => t("Параметры", "Parameters"),
        P::ShowEffects => t("Эффекты", "Effects"),
        P::ShowSends => t("Посылы", "Sends"),
        P::ChannelGap => t("Промежуток каналов", "Channel gap"),
        P::ChannelFit => t("Деление на каналы", "Channel split"),
        P::ReductionGap => t("Отступ компрессии", "Reduction gap"),
        P::ReductionWidth => t("Ширина компрессии", "Reduction width"),
        P::RmsGap => t("Отступ RMS", "RMS gap"),
        P::RmsSize => t("Размер RMS", "RMS size"),
        P::Readout => t("Цвет пика", "Peak value"),
        P::ReadoutClip => t("Цвет перегрузки", "Clipped value"),
        P::RmsReadout => t("Цвет значения RMS", "RMS value"),
        P::ScaleLitTop => t("Шкала сверху, горит", "Scale top, lit"),
        P::ScaleLitTopShadow => t("Тень шкалы сверху, горит", "Scale top shadow, lit"),
        P::ScaleLitBottom => t("Шкала снизу, горит", "Scale bottom, lit"),
        P::ScaleLitBottomShadow => t("Тень шкалы снизу, горит", "Scale bottom shadow, lit"),
        P::ScaleUnlitTop => t("Шкала сверху", "Scale top"),
        P::ScaleUnlitTopShadow => t("Тень шкалы сверху", "Scale top shadow"),
        P::ScaleUnlitBottom => t("Шкала снизу", "Scale bottom"),
        P::ScaleUnlitBottomShadow => t("Тень шкалы снизу", "Scale bottom shadow"),
        P::InputText => t("Текст входа", "Input text"),
        P::InputBox => t("Поле входа", "Input box"),
        P::InputBorder => t("Рамка входа", "Input border"),
        P::Marks => t("Цифры рядом", "Numbers beside"),
        P::MarksWidth => t("Место под цифры", "Room for numbers"),
    }
}

/// Условие правила словами: «высота < 40», «не выделен».
pub fn condition(project: &Project, condition: &Condition) -> String {
    match condition {
        Condition::Layout(name) => format!("«{name}»"),
        Condition::Width(operator, limit) => {
            format!("{} {} {limit}", t("ширина", "width"), operator.sign())
        }
        Condition::Height(operator, limit) => {
            format!("{} {} {limit}", t("высота", "height"), operator.sign())
        }
        Condition::Flag(state, true) => flag(*state).to_owned(),
        Condition::Flag(state, false) => format!("{} {}", t("не", "not"), flag(*state)),
        Condition::Parameter(id, operator, value) => {
            let known = project.parameters.iter().find(|known| known.id == *id);
            let title = known.map_or(id.as_str(), |known| known.title.as_str());
            format!("{title} {} {value}", operator.sign())
        }
    }
}

/// Настройка вида самого REAPER.
pub fn view(view: View) -> &'static str {
    match view {
        View::ClipName => t("Название клипа", "Clip name"),
        View::ClipButtons => t("Кнопки на клипе", "Clip buttons"),
        // «Волна» в том же меню — её цвет.
        View::Peaks => t("Вид волны", "Waveform shape"),
        View::GridOrder => t("Сетка и клипы", "Grid and clips"),
        View::GridLines => t("Линии сетки", "Grid lines"),
        View::TracksSide => t("Панель треков", "Track panel"),
        View::MixerMaster => t("Мастер в микшере", "Master in mixer"),
        View::MixerEffects => t("Эффекты в полосе", "Effects in the strip"),
        View::MixerSends => t("Посылы в полосе", "Sends in the strip"),
        View::GridStyle => t("Вид линий сетки", "Grid line style"),
        View::GridDensity => t("Густота сетки", "Grid density"),
        View::TransportPlace => t("Место транспорта", "Transport place"),
        View::RulerUnit => t("Единицы линейки", "Ruler units"),
        View::RulerSecond => t("Вторая шкала линейки", "Second ruler scale"),
    }
}

/// Значение настройки вида REAPER по его имени в справочнике.
pub fn view_choice(view: View, id: &'static str) -> &'static str {
    match (view, id) {
        (View::ClipName, "above") => t("Над клипом", "Above the clip"),
        (View::ClipName, "inside") => t("Внутри", "Inside"),
        (View::ClipName, "hidden") => t("Скрыто", "Hidden"),
        (View::Peaks, "normal") => t("Обычная", "Normal"),
        (View::Peaks, "rectified") => t("Выпрямленная", "Rectified"),
        (View::GridOrder, "over") => t("Поверх клипов", "Over clips"),
        (View::GridOrder, "under") => t("Под клипами", "Under clips"),
        (View::GridStyle, "dotted") => t("Пунктир", "Dotted"),
        (View::GridStyle, "solid") => t("Сплошные", "Solid"),
        (View::GridDensity, "fixed") => t("Постоянная", "Fixed"),
        (View::GridDensity, "adaptive") => t("По масштабу", "Follows the zoom"),
        (View::TransportPlace, "below") => t("Под клипами", "Below the clips"),
        (View::TransportPlace, "above-ruler") => t("Над линейкой", "Above the ruler"),
        (View::TransportPlace, "bottom") => t("Внизу окна", "Bottom of the window"),
        (View::TransportPlace, "top") => t("Вверху окна", "Top of the window"),
        (View::RulerUnit, "bars") => t("Такты и доли", "Bars and beats"),
        (View::RulerUnit, "bars-minimal") => t("Только такты", "Bars only"),
        (_, "time") => t("Время", "Time"),
        (_, "none") => t("Нет", "None"),
        (_, "shown") => t("Показать", "Show"),
        (_, "hidden") => t("Скрыть", "Hide"),
        (_, "left") => t("Слева", "Left"),
        (_, "right") => t("Справа", "Right"),
        // У значения, которого нет в этом списке, названием остаётся имя.
        _ => id,
    }
}
