//! Дополнительные макеты панели.

use project::{Condition, Design, Scale, Style};

/// Можно ли назвать макет этим именем.
pub fn is_free_name(design: &Design, name: &str) -> bool {
    let name = name.trim();
    let is_scaled = Scale::ALL
        .iter()
        .any(|scale| name.ends_with(&format!("{}%", scale.percent())));
    let is_taken = design.layouts.iter().any(|known| known == name);
    !name.is_empty() && !name.contains('"') && !is_scaled && !is_taken
}

pub fn add_layout(design: &mut Design, name: &str) {
    if is_free_name(design, name) {
        design.layouts.push(name.trim().to_owned());
    }
}

pub fn rename_layout(design: &mut Design, old: &str, new: &str) {
    if !is_free_name(design, new) {
        return;
    }
    for layout in design.layouts.iter_mut().filter(|layout| *layout == old) {
        *layout = new.trim().to_owned();
    }
    each_style(design, |style| {
        for condition in style.rules.iter_mut().flat_map(|rule| &mut rule.when) {
            if matches!(condition, Condition::Layout(name) if name == old) {
                *condition = Condition::Layout(new.trim().to_owned());
            }
        }
    });
}

/// Убирает макет вместе с правилами, которые действовали только в нём.
pub fn remove_layout(design: &mut Design, name: &str) {
    design.layouts.retain(|layout| layout != name);
    let own = Condition::Layout(name.to_owned());
    each_style(design, |style| {
        style.rules.retain(|rule| !rule.when.contains(&own));
    });
}

pub(crate) fn each_style(design: &mut Design, mut change: impl FnMut(&mut Style)) {
    change(&mut design.style);
    let elements = design.elements.iter_mut().map(|element| &mut element.style);
    let groups = design.groups.iter_mut().map(|group| &mut group.style);
    elements.chain(groups).for_each(change);
}
