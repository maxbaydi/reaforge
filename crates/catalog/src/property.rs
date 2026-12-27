//! Свойства элементов и единицы их значений.

use serde::{Deserialize, Serialize};

/// Свойство элемента, панели или группы, которое задаёт тема.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Property {
    Visible,

    // Место. Внутри группы X и Y — сдвиг от места, которое выделила группа.
    X,
    Y,
    Width,
    Height,
    /// Какая часть прироста панели сдвигает край: 0 — стоит, 1 — следует за краем.
    AnchorLeft,
    AnchorTop,
    AnchorRight,
    AnchorBottom,

    // Поведение внутри группы.
    /// Доля свободного места вдоль группы, которую забирает элемент.
    Grow,
    /// Занять группу поперёк целиком.
    Stretch,

    // Свойства самой группы.
    Gap,
    CrossAlign,

    // Размеры панели.
    MinWidth,
    MinHeight,
    MaxWidth,
    MaxHeight,
    DockedHeight,
    SiblingIndent,
    ChildIndent,

    // Текст.
    Color,
    Background,
    Font,
    MarginLeft,
    MarginTop,
    MarginRight,
    MarginBottom,
    /// 0 — к началу, 0.5 — по центру, 1 — к концу. У группы — вдоль неё.
    Align,

    // Фейдеры и ручки.
    Pointer,
    ZeroLine,
    /// −1 — всегда фейдер, 1 — всегда ручка, 0 — по пропорциям места.
    Knob,

    // Списки эффектов, посылов и параметров.
    RowHeight,
    MinColumn,
    MaxColumn,
    LineSpacing,
    ScrollbarGap,
    ScrollbarWidth,
    ScrollButton,
    ColumnGap,
    InstanceAlign,
    /// −1 — скрыть, 0 — как решил пользователь, 1 — показать.
    ShowParameters,
    ShowEffects,
    ShowSends,

    // Индикатор уровня.
    ChannelGap,
    /// Как делить ширину между каналами: 0, 1, −1 или −2, см. `meter.vu.div`.
    ChannelFit,
    ReductionGap,
    ReductionWidth,
    RmsGap,
    RmsSize,
    Readout,
    ReadoutClip,
    RmsReadout,
    ScaleLitTop,
    ScaleLitTopShadow,
    ScaleLitBottom,
    ScaleLitBottomShadow,
    ScaleUnlitTop,
    ScaleUnlitTopShadow,
    ScaleUnlitBottom,
    ScaleUnlitBottomShadow,
    InputText,
    InputBox,
    InputBorder,
    /// Цифры шкалы рядом с индикатором: −1 — слева, 1 — справа, 0 — нет. Сам
    /// REAPER пишет их только внутри; рядом их ставит тема своими надписями.
    Marks,
    /// Ширина места под эти цифры.
    MarksWidth,
}

/// Что означает число или строка в значении свойства.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    Flag,
    /// Пиксели при масштабе 100 %: растут вместе с масштабом.
    Pixels,
    /// Доля или вес: от масштаба не зависит.
    Factor,
    /// Один из целых вариантов.
    Mode,
    /// Номер шрифта темы, от 1.
    Font,
    Paint,
}

impl Property {
    pub fn unit(self) -> Unit {
        match self {
            Self::Visible | Self::Stretch => Unit::Flag,
            Self::AnchorLeft
            | Self::AnchorTop
            | Self::AnchorRight
            | Self::AnchorBottom
            | Self::Grow
            | Self::CrossAlign
            | Self::Align
            | Self::InstanceAlign => Unit::Factor,
            Self::Knob
            | Self::Marks
            | Self::ShowParameters
            | Self::ShowEffects
            | Self::ShowSends
            | Self::ChannelFit => Unit::Mode,
            Self::Font => Unit::Font,
            Self::Color
            | Self::Background
            | Self::Pointer
            | Self::ZeroLine
            | Self::Readout
            | Self::ReadoutClip
            | Self::RmsReadout
            | Self::ScaleLitTop
            | Self::ScaleLitTopShadow
            | Self::ScaleLitBottom
            | Self::ScaleLitBottomShadow
            | Self::ScaleUnlitTop
            | Self::ScaleUnlitTopShadow
            | Self::ScaleUnlitBottom
            | Self::ScaleUnlitBottomShadow
            | Self::InputText
            | Self::InputBox
            | Self::InputBorder => Unit::Paint,
            Self::X
            | Self::Y
            | Self::Width
            | Self::Height
            | Self::Gap
            | Self::MinWidth
            | Self::MinHeight
            | Self::MaxWidth
            | Self::MaxHeight
            | Self::DockedHeight
            | Self::SiblingIndent
            | Self::ChildIndent
            | Self::MarginLeft
            | Self::MarginTop
            | Self::MarginRight
            | Self::MarginBottom
            | Self::RowHeight
            | Self::MinColumn
            | Self::MaxColumn
            | Self::LineSpacing
            | Self::ScrollbarGap
            | Self::ScrollbarWidth
            | Self::ScrollButton
            | Self::ColumnGap
            | Self::ChannelGap
            | Self::MarksWidth
            | Self::ReductionGap
            | Self::ReductionWidth
            | Self::RmsGap
            | Self::RmsSize => Unit::Pixels,
        }
    }
}
