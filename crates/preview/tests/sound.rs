//! Волна и огибающая для холста: похожи на настоящую запись и не меняются от
//! показа к показу.

use preview::{Curve, Peak, Voice, outline, peaks, rectified};

const COLUMNS: usize = 240;
const VOICES: [Voice; 3] = [Voice::Drums, Voice::Bass, Voice::Vocals];

fn first(voice: Voice) -> Vec<Peak> {
    peaks(voice, 1, COLUMNS).swap_remove(0)
}

fn loudness(peak: &Peak) -> f32 {
    peak.up.max(peak.down)
}

fn mean(peaks: &[Peak]) -> f32 {
    peaks.iter().map(loudness).sum::<f32>() / peaks.len() as f32
}

/// Числа из данных контура: пары «столбец, высота».
fn points(path: &str) -> Vec<(f32, f32)> {
    let numbers: Vec<f32> = path
        .split(|c: char| c.is_ascii_alphabetic() || c == ' ')
        .filter(|word| !word.is_empty())
        .map(|word| word.parse().expect("число в контуре"))
        .collect();
    assert_eq!(numbers.len() % 2, 0, "координаты идут парами");
    numbers.chunks(2).map(|pair| (pair[0], pair[1])).collect()
}

#[test]
fn every_voice_fills_all_its_columns() {
    for voice in VOICES {
        for channel in peaks(voice, 1, COLUMNS) {
            assert_eq!(channel.len(), COLUMNS, "{voice:?}");
            for peak in &channel {
                assert!((0.0..=1.0).contains(&peak.up), "{voice:?}: {peak:?}");
                assert!((0.0..=1.0).contains(&peak.down), "{voice:?}: {peak:?}");
            }
            let loudest = channel.iter().map(loudness).fold(0.0, f32::max);
            assert!(loudest > 0.6, "{voice:?} слишком тихо: {loudest}");
        }
    }
}

#[test]
fn the_same_take_always_looks_the_same() {
    for voice in VOICES {
        assert_eq!(peaks(voice, 1, COLUMNS), peaks(voice, 1, COLUMNS));
        assert_ne!(peaks(voice, 1, COLUMNS), peaks(voice, 2, COLUMNS));
    }
    assert_ne!(first(Voice::Bass), first(Voice::Vocals));
}

#[test]
fn a_longer_clip_continues_the_shorter_one() {
    // Растянутый клип показывает больше записи, а не другую запись.
    for voice in VOICES {
        let (short, long) = (peaks(voice, 1, 80), peaks(voice, 1, COLUMNS));
        for (short, long) in short.iter().zip(&long) {
            assert_eq!(short[..], long[..80], "{voice:?}");
        }
    }
}

#[test]
fn drums_are_hits_that_fade_out() {
    let drums = peaks(Voice::Drums, 1, COLUMNS);
    assert_eq!(drums.len(), 2, "ударные записаны в стерео");
    assert_ne!(drums[0], drums[1], "каналы не бывают одинаковыми");

    // Удар — резкий скачок громкости; за ним она убывает.
    let channel = &drums[0];
    let hits: Vec<usize> = (1..COLUMNS - 12)
        .filter(|&at| loudness(&channel[at]) > loudness(&channel[at - 1]) + 0.45)
        .collect();
    assert!(hits.len() >= 4, "ударов {}", hits.len());
    for at in hits {
        let (hit, tail) = (&channel[at..at + 3], &channel[at + 9..at + 12]);
        assert!(mean(hit) > mean(tail) * 2.0, "удар {at} не затухает");
    }
}

#[test]
fn bass_holds_its_notes() {
    let bass = peaks(Voice::Bass, 1, COLUMNS);
    assert_eq!(bass.len(), 1, "бас записан в моно");
    let silent = bass[0].iter().filter(|peak| loudness(peak) < 0.1).count();
    assert!(silent < COLUMNS / 10, "тишины {silent}");
    assert!(mean(&bass[0]) > 0.4);
}

#[test]
fn a_voice_pauses_between_phrases() {
    let vocals = first(Voice::Vocals);
    let (mut pause, mut longest, mut pauses) = (0, 0, 0);
    for peak in &vocals {
        pause = if loudness(peak) < 0.08 { pause + 1 } else { 0 };
        longest = longest.max(pause);
        pauses += usize::from(pause == 6);
    }
    assert!(pauses >= 2, "пауз {pauses}");
    assert!(longest < COLUMNS / 4, "тишина длиной {longest}");
}

#[test]
fn a_wave_is_not_a_saw() {
    // Прежняя волна была ломаной линией: пики через равные промежутки.
    for voice in VOICES {
        let channel = first(voice);
        assert!(channel.iter().any(|peak| peak.up != peak.down));
        let turns: Vec<usize> = (1..COLUMNS - 1)
            .filter(|&at| {
                let [before, here, after] = [at - 1, at, at + 1].map(|at| channel[at].up);
                here > before && here > after
            })
            .collect();
        let steps: Vec<usize> = turns.windows(2).map(|pair| pair[1] - pair[0]).collect();
        assert!(steps.iter().any(|step| step != &steps[0]), "{voice:?}");
    }
}

#[test]
fn an_outline_is_closed_around_its_channel() {
    for voice in VOICES {
        let channels = peaks(voice, 1, COLUMNS);
        let path = outline(&channels);
        let parts: Vec<&str> = path.split_inclusive('Z').collect();
        assert_eq!(parts.len(), channels.len(), "{voice:?}: контур на канал");
        // Каналы стоят друг под другом и не задевают соседа.
        let height = 100.0 / parts.len() as f32;
        for (index, part) in parts.iter().enumerate() {
            assert!(part.starts_with('M') && part.ends_with('Z'));
            let points = points(part);
            let (top, bottom) = (height * index as f32, height * (index + 1) as f32);
            assert!(
                points.iter().all(|(_, y)| (top..=bottom).contains(y)),
                "{voice:?}: канал {index} вышел за свою полосу"
            );
            let xs = || points.iter().map(|(x, _)| *x);
            assert_eq!(xs().fold(f32::MAX, f32::min), 0.0);
            assert_eq!(xs().fold(0.0, f32::max), COLUMNS as f32);
        }
    }
}

#[test]
fn nothing_to_draw_is_an_empty_outline() {
    assert_eq!(outline(&peaks(Voice::Drums, 1, 0)), "");
    assert_eq!(outline(&[]), "");
    assert_eq!(rectified(&[]), "");
}

/// Так REAPER рисует волну с включённым «Rectify peaks»: каждый канал растёт от
/// своей нижней линии, и громкий звук занимает всю высоту канала.
#[test]
fn a_rectified_wave_grows_from_the_bottom_of_its_channel() {
    for voice in VOICES {
        let channels = peaks(voice, 1, COLUMNS);
        let path = rectified(&channels);
        let parts: Vec<&str> = path.split_inclusive('Z').collect();
        assert_eq!(parts.len(), channels.len(), "{voice:?}: контур на канал");
        let height = 100.0 / parts.len() as f32;
        for (index, part) in parts.iter().enumerate() {
            let points = points(part);
            let (top, bottom) = (height * index as f32, height * (index + 1) as f32);
            assert!(
                points.iter().all(|(_, y)| (top..=bottom).contains(y)),
                "{voice:?}: канал {index} вышел за свою полосу"
            );
            // Контур начинается и кончается на нижней линии канала.
            let (first, last) = (points[0], points[points.len() - 1]);
            assert_eq!((first.1, last.1), (bottom, bottom), "{voice:?}");
            // Самый громкий столбец поднимается выше середины канала: у обычной
            // волны верхняя половина туда не доходит.
            let highest = points.iter().map(|(_, y)| *y).fold(f32::MAX, f32::min);
            let loudest = channels[index].iter().map(loudness).fold(0.0, f32::max);
            let expected = bottom - loudest * height;
            assert!(
                (highest - expected).abs() < 0.1,
                "{voice:?}: {highest} и {expected}"
            );
        }
    }
}

#[test]
fn a_curve_goes_through_its_points() {
    let curve = Curve(&[(0.0, 20.0), (30.0, 20.0), (45.0, 70.0), (100.0, 40.0)]);
    let expected = [(0.0, 20.0), (30.0, 20.0), (45.0, 70.0), (100.0, 40.0)];
    assert_eq!(points(&curve.line()), expected);
    assert!(!curve.line().contains('Z'), "линия не замкнута");

    // Заливка — от линии до низа дорожки.
    let area = curve.area();
    assert!(area.ends_with('Z'));
    let area = points(&area);
    assert_eq!(area[..4], expected);
    assert_eq!(area[4..], [(100.0, 100.0), (0.0, 100.0)]);

    // Каждая точка — отдельный штрих нулевой длины с круглым концом.
    assert_eq!(curve.dots().matches('M').count(), 4);
    assert_eq!(Curve(&[]).line(), "");
    assert_eq!(Curve(&[]).area(), "");
}

/// Прямоугольники нот из контура: левый край, верх, ширина и высота.
fn bars(path: &str) -> Vec<[f32; 4]> {
    let bars = path.split('M').filter(|part| !part.is_empty()).map(|part| {
        let numbers: Vec<f32> = part
            .split(|sign: char| !(sign.is_ascii_digit() || sign == '.' || sign == '-'))
            .filter_map(|text| text.parse().ok())
            .collect();
        [numbers[0], numbers[1], numbers[2], numbers[3]]
    });
    bars.collect()
}

#[test]
fn a_midi_clip_shows_its_notes_as_bars() {
    let path = preview::notes(1, 240);
    let notes = bars(&path);
    assert!(notes.len() >= 8, "нот {}", notes.len());
    for [x, y, width, height] in &notes {
        assert!(
            *x >= 0.0 && x + width <= 240.0,
            "нота вышла за клип: {x} {width}"
        );
        assert!(
            *y >= 0.0 && y + height <= 100.0,
            "нота вышла по высоте: {y}"
        );
        assert!(*width > 2.0 && *height > 2.0);
    }
    // Ноты идут одна за другой и стоят на разной высоте.
    assert!(notes.windows(2).all(|pair| pair[0][0] < pair[1][0]));
    let mut heights: Vec<i32> = notes.iter().map(|note| note[1] as i32).collect();
    heights.sort_unstable();
    heights.dedup();
    assert!(heights.len() > 3);
}

#[test]
fn each_midi_take_has_its_own_notes() {
    assert_eq!(preview::notes(1, 240), preview::notes(1, 240));
    assert_ne!(preview::notes(1, 240), preview::notes(2, 240));
    assert_eq!(preview::notes(1, 0), "");
}
