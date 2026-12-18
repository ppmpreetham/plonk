use std::fmt::Write;
use std::time::{Duration, Instant};

use plonk_core::config::GRID;
use xa11y::{App, AppExt, CaptureOptions, Element, ElementData, Rect, Role};

use super::config::{OUTLINE_BUDGET, OUTLINE_CONTROLS, OUTLINE_DEPTH, OUTLINE_NAME, OUTLINE_NODES};

pub fn write(out: &mut String, origin: (i32, i32), size: (u32, u32)) {
    let started = Instant::now();
    out.clear();
    let Some(window) = front() else { return };
    let options = CaptureOptions::new()
        .max_depth(OUTLINE_DEPTH)
        .max_nodes(OUTLINE_NODES)
        .timeout(OUTLINE_BUDGET.saturating_sub(started.elapsed()));
    let Ok(tree) = window.capture(&options) else {
        return;
    };
    tree.nodes
        .iter()
        .filter_map(|node| {
            let at = centre(node.bounds.as_ref()?, origin, size)?;
            Some((word(node)?, label(node)?, at))
        })
        .take(OUTLINE_CONTROLS)
        .for_each(|(role, name, at)| line(out, role, name, at));
}

fn front() -> Option<Element> {
    let app = App::foreground(Duration::ZERO).ok()?;
    app.windows()
        .ok()
        .and_then(|windows| windows.into_iter().find(|window| window.states.active))
        .or_else(|| Some(app.as_element()))
}

fn word(control: &ElementData) -> Option<&'static str> {
    let word = match control.role {
        Role::Button => "button",
        Role::Link => "link",
        Role::TextField | Role::TextArea => "field",
        Role::CheckBox => "checkbox",
        Role::RadioButton => "radio",
        Role::Switch => "switch",
        Role::ComboBox => "combo",
        Role::MenuItem => "menu",
        Role::Tab => "tab",
        Role::ListItem | Role::TreeItem => "item",
        Role::Slider => "slider",
        Role::SpinButton => "spinner",
        _ => return None,
    };
    (control.states.visible && control.states.enabled).then_some(word)
}

fn label(control: &ElementData) -> Option<&str> {
    let name = [&control.name, &control.placeholder]
        .into_iter()
        .filter_map(|text| Some(tidy(text.as_deref()?)))
        .find(|text| !text.is_empty())
        .unwrap_or_default();
    (!name.is_empty() || matches!(control.role, Role::TextField | Role::TextArea)).then_some(name)
}

fn tidy(name: &str) -> &str {
    let name = name.trim();
    let cut = (0..=OUTLINE_NAME.min(name.len()))
        .rev()
        .find(|&at| name.is_char_boundary(at))
        .unwrap_or(0);
    name[..cut].trim_end()
}

fn centre(bounds: &Rect, origin: (i32, i32), size: (u32, u32)) -> Option<(u16, u16)> {
    let middle = |start: i32, length: u32| i64::from(start) + i64::from(length / 2);
    (bounds.width > 0 && bounds.height > 0).then_some(())?;
    Some((
        grid(middle(bounds.x, bounds.width) - i64::from(origin.0), size.0)?,
        grid(
            middle(bounds.y, bounds.height) - i64::from(origin.1),
            size.1,
        )?,
    ))
}

fn grid(pixel: i64, span: u32) -> Option<u16> {
    let last = i64::from(span.max(2)) - 1;
    (0..i64::from(span))
        .contains(&pixel)
        .then(|| u16::try_from((pixel * i64::from(GRID) + last / 2) / last).ok())?
}

fn line(out: &mut String, role: &str, name: &str, at: (u16, u16)) {
    out.push_str(role);
    out.push_str(" \"");
    out.extend(name.chars().map(|c| match c {
        '"' => ' ',
        c if c.is_control() => ' ',
        c => c,
    }));
    let _ = writeln!(out, "\" {} {}", at.0, at.1);
}

#[cfg(test)]
mod tests {
    use xa11y::Rect;

    use super::{centre, grid, line, tidy};

    #[test]
    fn a_name_is_trimmed_and_cut_between_characters() {
        assert_eq!(tidy("  Save \n"), "Save");
        assert_eq!(tidy(&"é".repeat(30)), "é".repeat(20));
        assert_eq!(tidy(&format!("{} tail", "a".repeat(39))), "a".repeat(39));
    }

    #[test]
    fn the_ends_of_the_display_are_the_ends_of_the_grid() {
        assert_eq!(grid(0, 1920), Some(0));
        assert_eq!(grid(1919, 1920), Some(1000));
        assert_eq!(grid(960, 1920), Some(500));
        assert_eq!(grid(-1, 1920), None);
        assert_eq!(grid(1920, 1920), None);
        assert_eq!(grid(0, 0), None);
    }

    #[test]
    fn the_centre_is_measured_from_the_display_and_needs_a_size() {
        let bounds = |x, width| Rect {
            x,
            y: 100,
            width,
            height: 50,
        };

        assert_eq!(
            centre(&bounds(2100, 100), (1920, 0), (1001, 251)),
            Some((230, 500))
        );
        assert_eq!(centre(&bounds(2100, 0), (1920, 0), (1001, 251)), None);
        assert_eq!(centre(&bounds(100, 100), (1920, 0), (1001, 251)), None);
    }

    #[test]
    fn a_line_is_the_role_the_quoted_name_and_the_point() {
        let mut out = String::from("button \"OK\" 1 2\n");

        line(&mut out, "field", "say \"hi\"\tnow", (500, 20));

        assert_eq!(out, "button \"OK\" 1 2\nfield \"say  hi  now\" 500 20\n");
    }
}
