use gtk::prelude::*;
use gtk::{Align, Box as GtkBox, Justification, Label, Orientation};

use crate::engine::{CharStatus, Engine};

fn escape_pango(c: char) -> String {
    match c {
        '&' => "&amp;".to_string(),
        '<' => "&lt;".to_string(),
        '>' => "&gt;".to_string(),
        other => other.to_string(),
    }
}

pub fn render_markup(engine: &Engine, error: bool) -> String {
    let mut out = String::new();
    for (i, &c) in engine.target().iter().enumerate() {
        let e = escape_pango(c);
        let span = match engine.status_at(i) {
            CharStatus::Correct => format!("<span foreground=\"#26a269\">{e}</span>"),
            CharStatus::Current => {
                if error {
                    format!("<span background=\"#e01b24\" foreground=\"#ffffff\">{e}</span>")
                } else {
                    format!("<span underline=\"single\" foreground=\"#1c71d8\">{e}</span>")
                }
            }
            CharStatus::Pending => format!("<span foreground=\"#9a9996\">{e}</span>"),
        };
        out.push_str(&span);
    }
    out
}

pub fn build() -> (GtkBox, Label) {
    let container = GtkBox::builder()
        .orientation(Orientation::Vertical)
        .valign(Align::Center)
        .halign(Align::Center)
        .margin_top(48)
        .margin_bottom(48)
        .margin_start(48)
        .margin_end(48)
        .build();

    let label = Label::builder()
        .wrap(true)
        .justify(Justification::Center)
        .build();
    label.add_css_class("title-2");

    container.append(&label);
    (container, label)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_correct_then_current() {
        let mut e = Engine::new("ab");
        e.input('a');
        let m = render_markup(&e, false);
        assert_eq!(
            m,
            "<span foreground=\"#26a269\">a</span>\
<span underline=\"single\" foreground=\"#1c71d8\">b</span>"
        );
    }

    #[test]
    fn current_char_is_red_on_error() {
        let e = Engine::new("a");
        let m = render_markup(&e, true);
        assert_eq!(
            m,
            "<span background=\"#e01b24\" foreground=\"#ffffff\">a</span>"
        );
    }

    #[test]
    fn escapes_pango_special_chars() {
        let e = Engine::new("<");
        let m = render_markup(&e, false);
        assert_eq!(
            m,
            "<span underline=\"single\" foreground=\"#1c71d8\">&lt;</span>"
        );
    }

    #[test]
    fn finished_engine_renders_all_correct() {
        let mut e = Engine::new("ab");
        e.input('a');
        e.input('b');
        let m = render_markup(&e, false);
        assert_eq!(
            m,
            "<span foreground=\"#26a269\">a</span>\
<span foreground=\"#26a269\">b</span>"
        );
    }
}
