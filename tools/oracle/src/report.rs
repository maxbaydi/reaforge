//! Итоги проверки.

use walter::Area;

/// Считает совпадения и печатает только расхождения.
#[derive(Default)]
pub struct Report {
    checked: usize,
    failed: usize,
}

impl Report {
    pub fn check(&mut self, place: &str, problem: Option<String>) {
        self.checked += 1;
        if let Some(problem) = problem {
            self.failed += 1;
            println!("  ✗ {place}: {problem}");
        }
    }

    pub fn areas(&mut self, place: &str, expected: Option<Area>, found: Option<Area>) {
        let problem = || format!("ждём {}, видим {}", show(expected), show(found));
        self.check(place, (expected != found).then(problem));
    }

    /// REAPER не должен ни на что жаловаться при загрузке темы.
    pub fn warnings(&mut self, theme: &str, lines: &[String]) {
        let problem = (!lines.is_empty()).then(|| lines.join("\n      "));
        self.check(&format!("предупреждения темы «{theme}»"), problem);
    }

    /// Печатает итог раздела и начинает следующий.
    pub fn section(&mut self, title: &str) -> usize {
        let Self { checked, failed } = std::mem::take(self);
        let mark = if failed == 0 { "✓" } else { "✗" };
        println!("{mark} {title}: совпало {} из {checked}", checked - failed);
        failed
    }
}

fn show(area: Option<Area>) -> String {
    area.map_or("скрыт".into(), |a| {
        format!("[{} {} {} {}]", a.left, a.top, a.right, a.bottom)
    })
}
