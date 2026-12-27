//! Настройки вида REAPER из справочника: REAPER принимает каждое значение и
//! возвращается к прежнему.

use bridge::steps;
use catalog::View;

use crate::lab::{Lab, Outcome};
use crate::report::Report;

/// Ставит значение и возвращает прежнее. Ошибка — что пошло не так.
fn try_choice(lab: &Lab, view: View, index: usize) -> Outcome<()> {
    let usual = steps(view.choices()[0].changes);
    let undo = lab.set_view(&steps(view.choices()[index].changes))?;
    if undo.is_empty() {
        return Err("REAPER ничего не изменил".into());
    }
    lab.set_view(&undo)?;
    let left = lab.set_view(&usual)?;
    if !left.is_empty() {
        return Err(format!("прежнее значение не вернулось: {left:?}").into());
    }
    Ok(())
}

pub fn check(lab: &Lab, report: &mut Report) -> Outcome<()> {
    for view in View::ALL {
        // Первое значение справочника — то, что в REAPER сразу после установки.
        let usual = lab.set_view(&steps(view.choices()[0].changes));
        let problem = match usual {
            Ok(changed) if changed.is_empty() => None,
            Ok(changed) => Some(format!("в REAPER по умолчанию иначе: {changed:?}")),
            Err(error) => Some(error.to_string()),
        };
        report.check(&format!("{view:?}: значение по умолчанию"), problem);
        for (index, choice) in view.choices().iter().enumerate().skip(1) {
            let problem = try_choice(lab, view, index).err();
            let place = format!("{view:?}: {}", choice.id);
            report.check(&place, problem.map(|error| error.to_string()));
        }
    }
    Ok(())
}
