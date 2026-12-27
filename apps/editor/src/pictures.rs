//! Названия картинок окон, на которых нет знака: по нему их не назвать.

use crate::text::Language;

/// Имя картинки, её название по-русски и по-английски. Выделенная пара названа
/// так же: её состояние добавляется само.
type Names = &'static [(&'static str, &'static str, &'static str)];

const NAMES: Names = &[
    (catalog::SCROLLBAR, "Полосы прокрутки", "Scrollbars"),
    ("scrollbar_2", "Прокрутка аранжировки", "Arrange scrollbar"),
    (
        "scrollbar_3",
        "Прокрутка редактора MIDI",
        "MIDI editor scrollbar",
    ),
    ("toolbar_bg", "Фон тулбара", "Toolbar background"),
    ("tab_down", "Вкладка внизу", "Bottom tab"),
    ("tab_up", "Вкладка вверху", "Top tab"),
    (
        "transport_group_bg",
        "Фон группы транспорта",
        "Transport group background",
    ),
    ("piano_white_key", "Белая клавиша", "White key"),
    ("piano_black_key", "Чёрная клавиша", "Black key"),
    (
        "item_seldot",
        "Метка выделенного клипа",
        "Selected item mark",
    ),
    ("meter_mute", "Трек заглушён", "Track is muted"),
    (
        "meter_unsolo",
        "Заглушён чужим соло",
        "Muted by another solo",
    ),
    ("meter_solodim", "Приглушён чужим соло", "Dimmed by a solo"),
    (
        "meter_automute",
        "Заглушён из-за перегрузки",
        "Muted automatically",
    ),
    (
        "meter_foldermute",
        "Заглушён вместе с папкой",
        "Muted with its folder",
    ),
    ("gen_knob_bg_small", "Подложка ручки", "Knob backing"),
    ("gen_volbg_horz", "Громкость, жёлоб", "Volume groove"),
    ("gen_volthumb_horz", "Громкость, движок", "Volume thumb"),
    ("gen_panbg_horz", "Панорама, жёлоб", "Pan groove"),
    ("gen_panthumb_horz", "Панорама, движок", "Pan thumb"),
    (
        "midi_inline_noteview_rect",
        "Ноты в клипе: прямоугольники",
        "Notes in the item: rectangles",
    ),
    (
        "midi_inline_noteview_triangle",
        "Ноты в клипе: треугольники",
        "Notes in the item: triangles",
    ),
    (
        "midi_inline_noteview_diamond",
        "Ноты в клипе: ромбы",
        "Notes in the item: diamonds",
    ),
    (
        "midi_inline_fold_none",
        "Ряды в клипе: все",
        "Rows in the item: all",
    ),
    (
        "midi_inline_fold_unnamed",
        "Ряды в клипе: с именами",
        "Rows in the item: named",
    ),
    (
        "midi_inline_fold_unused_unnamed",
        "Ряды в клипе: занятые и с именами",
        "Rows in the item: used and named",
    ),
    (
        "midi_inline_fold_custom_view",
        "Ряды в клипе: свой порядок",
        "Rows in the item: custom order",
    ),
    (
        "midi_inline_ccwithitems_off",
        "CC вместе с клипом, выключено",
        "CC with the item, off",
    ),
    (
        "midi_inline_ccwithitems_on",
        "CC вместе с клипом, включено",
        "CC with the item, on",
    ),
    (
        "midi_inline_scroll",
        "Прокрутка нот в клипе",
        "Scroll notes in the item",
    ),
    (
        "midi_inline_close",
        "Закрыть редактор в клипе",
        "Close the editor in the item",
    ),
    (
        "transport_basis_quarter",
        "Доля темпа: четверть",
        "Tempo beat: quarter",
    ),
    (
        "transport_basis_quarter_dotted",
        "Доля темпа: четверть с точкой",
        "Tempo beat: dotted quarter",
    ),
    (
        "transport_basis_eighth",
        "Доля темпа: восьмая",
        "Tempo beat: eighth",
    ),
    (
        "transport_basis_eighth_dotted",
        "Доля темпа: восьмая с точкой",
        "Tempo beat: dotted eighth",
    ),
    (
        "transport_basis_half",
        "Доля темпа: половина",
        "Tempo beat: half",
    ),
    (
        "transport_basis_half_dotted",
        "Доля темпа: половина с точкой",
        "Tempo beat: dotted half",
    ),
    (
        "monitor_fx_off",
        "Эффекты прослушивания: нет",
        "Monitoring FX: none",
    ),
    (
        "monitor_fx_on",
        "Эффекты прослушивания: есть",
        "Monitoring FX: active",
    ),
    (
        "monitor_fx_byp",
        "Эффекты прослушивания: в обходе",
        "Monitoring FX: bypassed",
    ),
    (
        "monitor_fx_byp_off",
        "Обход эффектов прослушивания: нет эффектов",
        "Monitoring FX bypass: none",
    ),
    (
        "monitor_fx_byp_on",
        "Обход эффектов прослушивания: работают",
        "Monitoring FX bypass: active",
    ),
    (
        "monitor_fx_byp_byp",
        "Обход эффектов прослушивания: в обходе",
        "Monitoring FX bypass: bypassed",
    ),
    ("tcp_infoblock_mute", "Мьют", "Mute"),
    ("tcp_infoblock_automute", "Автоматический мьют", "Auto mute"),
    ("tcp_infoblock_foldermute", "Мьют папки", "Folder mute"),
    ("tcp_infoblock_notsolo", "Не в соло", "Not soloed"),
    ("tcp_infoblock_solo_soloinplace", "Соло", "Solo in place"),
    (
        "tcp_infoblock_solo_solodefeat",
        "Защита от соло",
        "Solo safe",
    ),
    (
        "tcp_infoblock_recarm_input",
        "Запись: вход",
        "Recording: input",
    ),
    (
        "tcp_infoblock_recarm_midi_overdub",
        "Запись: MIDI поверх",
        "Recording: MIDI overdub",
    ),
    (
        "tcp_infoblock_recarm_midi_replace",
        "Запись: MIDI с заменой",
        "Recording: MIDI replace",
    ),
    (
        "tcp_infoblock_recarm_output_postfade",
        "Запись: выход после фейдера",
        "Recording: output, post-fader",
    ),
    (
        "tcp_infoblock_recarm_output_prefade",
        "Запись: выход до фейдера",
        "Recording: output, pre-fader",
    ),
    (
        "tcp_infoblock_recarm_norec",
        "Запись: только прослушивание",
        "Recording: monitoring only",
    ),
    (
        "tcp_infoblock_env",
        "Автоматизация: подстройка",
        "Automation: trim",
    ),
    (
        "tcp_infoblock_env_read",
        "Автоматизация: чтение",
        "Automation: read",
    ),
    (
        "tcp_infoblock_env_touch",
        "Автоматизация: касание",
        "Automation: touch",
    ),
    (
        "tcp_infoblock_env_touched",
        "Автоматизация: касание, идёт запись",
        "Automation: touch, writing",
    ),
    (
        "tcp_infoblock_env_latch",
        "Автоматизация: удержание",
        "Automation: latch",
    ),
    (
        "tcp_infoblock_env_latched",
        "Автоматизация: удержание, идёт запись",
        "Automation: latch, writing",
    ),
    (
        "tcp_infoblock_env_write",
        "Автоматизация: запись",
        "Automation: write",
    ),
    (
        "tcp_infoblock_env_preview",
        "Автоматизация: прослушивание",
        "Automation: latch preview",
    ),
    (
        "tcp_infoblock_env_preview_latched",
        "Автоматизация: прослушивание, есть изменения",
        "Automation: latch preview, touched",
    ),
    (
        "tcp_infoblock_io",
        "Маршруты: только мастер",
        "Routing: master only",
    ),
    ("tcp_infoblock_io_s", "Маршруты: посылы", "Routing: sends"),
    (
        "tcp_infoblock_io_r",
        "Маршруты: приёмы",
        "Routing: receives",
    ),
    (
        "tcp_infoblock_io_s_r",
        "Маршруты: посылы и приёмы",
        "Routing: sends and receives",
    ),
    (
        "tcp_infoblock_io_dis",
        "Маршруты: мастер выключен",
        "Routing: master off",
    ),
    (
        "tcp_infoblock_io_s_dis",
        "Маршруты: посылы, мастер выключен",
        "Routing: sends, master off",
    ),
    (
        "tcp_infoblock_io_r_dis",
        "Маршруты: приёмы, мастер выключен",
        "Routing: receives, master off",
    ),
    (
        "tcp_infoblock_io_s_r_dis",
        "Маршруты: посылы и приёмы, мастер выключен",
        "Routing: sends and receives, master off",
    ),
    (
        "tcp_infoblock_io_refer_s",
        "Шлёт выделенному треку",
        "Sends to the selected track",
    ),
    (
        "tcp_infoblock_io_refer_r",
        "Принимает с выделенного трека",
        "Receives from the selected track",
    ),
    (
        "tcp_infoblock_io_refer_s_r",
        "Связан с выделенным треком в обе стороны",
        "Sends to and receives from the selected track",
    ),
    ("tcp_infoblock_phase_normal", "Фаза обычная", "Phase normal"),
    (
        "tcp_infoblock_phase_invert",
        "Фаза перевёрнута",
        "Phase inverted",
    ),
    ("tcp_infoblock_vol_bg", "Фон громкости", "Volume background"),
    ("tcp_infoblock_pan_bg", "Фон панорамы", "Pan background"),
    (
        "tcp_infoblock_panl_bg",
        "Фон левой панорамы",
        "Left pan background",
    ),
    (
        "tcp_infoblock_panr_bg",
        "Фон правой панорамы",
        "Right pan background",
    ),
    ("tcp_infoblock_width_bg", "Фон ширины", "Width background"),
    (
        "tcp_infoblock_timebase_beat",
        "Привязка к долям, из проекта",
        "Timebase beats, from the project",
    ),
    (
        "tcp_infoblock_timebase_beat_on",
        "Привязка к долям, своя",
        "Timebase beats, own",
    ),
    (
        "tcp_infoblock_timebase_time",
        "Привязка ко времени, из проекта",
        "Timebase time, from the project",
    ),
    (
        "tcp_infoblock_timebase_time_on",
        "Привязка ко времени, своя",
        "Timebase time, own",
    ),
    (
        "tcp_infoblock_pinned_override",
        "Закреплён, но откреплены все",
        "Pinned, all tracks unpinned",
    ),
    (
        "tcp_infoblock_hidden_override",
        "Скрыт, но показаны все",
        "Hidden, all tracks shown",
    ),
];

/// Название картинки без её состояния.
pub fn name_in(language: Language, image: &str) -> Option<&'static str> {
    let mut names = NAMES.iter();
    let (_, russian, english) = names.find(|(name, ..)| *name == image)?;
    Some(language.choose(russian, english))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use catalog::{Format, Window, window_image, window_images};

    use super::NAMES;
    use crate::signs;
    use crate::text::Language;

    #[test]
    fn every_name_belongs_to_a_picture() {
        for (name, ..) in NAMES {
            assert!(
                *name == catalog::SCROLLBAR || window_image(name).is_some(),
                "{name}"
            );
        }
    }

    #[test]
    fn pictures_of_one_window_are_told_apart() {
        for language in Language::ALL {
            for window in Window::ALL {
                let mut known = BTreeSet::new();
                for image in
                    window_images().filter(|image| image.window == window && image.is_extra)
                {
                    let title = signs::window_image_in(language, image.name);
                    assert!(known.insert(title.clone()), "{}: {title}", image.name);
                }
            }
        }
    }

    #[test]
    fn nothing_but_a_button_is_called_a_button() {
        let blank = signs::window_image_in(Language::Russian, "toolbar_blank");
        for image in window_images().filter(|image| image.format != Format::Button) {
            let title = signs::window_image_in(Language::Russian, image.name);
            assert_ne!(title, blank, "{}", image.name);
        }
    }
}
