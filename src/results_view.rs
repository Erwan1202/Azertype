use std::collections::HashMap;

use adw::prelude::*;
use gtk::{Align, Box as GtkBox, Label, Orientation};

use crate::engine::Stats;

pub fn top_error_keys(map: &HashMap<char, u32>, n: usize) -> Vec<(char, u32)> {
    let mut keys: Vec<(char, u32)> = map.iter().map(|(k, v)| (*k, *v)).collect();
    keys.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    keys.truncate(n);
    keys
}

pub fn build(stats: &Stats) -> GtkBox {
    let container = GtkBox::builder()
        .orientation(Orientation::Vertical)
        .valign(Align::Center)
        .halign(Align::Center)
        .spacing(12)
        .build();

    let title = Label::new(Some("Résultats"));
    title.add_css_class("title-1");
    container.append(&title);

    let line = |text: &str| {
        let l = Label::new(Some(text));
        l.add_css_class("title-3");
        l
    };

    container.append(&line(&format!(
        "Vitesse : {:.0} MPM ({:.0} CPM)",
        stats.mpm, stats.cpm
    )));
    container.append(&line(&format!("Précision : {:.1} %", stats.accuracy)));
    container.append(&line(&format!("Fautes : {}", stats.errors)));

    let top = top_error_keys(&stats.per_key_errors, 3);
    let top_text = if top.is_empty() {
        "Touches à revoir : aucune".to_string()
    } else {
        let parts: Vec<String> = top.iter().map(|(k, n)| format!("'{k}' ×{n}")).collect();
        format!("Touches à revoir : {}", parts.join(", "))
    };
    container.append(&line(&top_text));

    container
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn top_error_keys_sorted_by_count_then_char() {
        let mut map = HashMap::new();
        map.insert('é', 3);
        map.insert('a', 5);
        map.insert('z', 5);
        let top = top_error_keys(&map, 2);
        assert_eq!(top, vec![('a', 5), ('z', 5)]);
    }

    #[test]
    fn top_error_keys_empty_map() {
        let map: HashMap<char, u32> = HashMap::new();
        assert!(top_error_keys(&map, 3).is_empty());
    }

    #[test]
    fn top_error_keys_returns_all_when_n_exceeds_len() {
        let mut map = HashMap::new();
        map.insert('a', 2);
        map.insert('b', 1);
        let top = top_error_keys(&map, 10);
        assert_eq!(top, vec![('a', 2), ('b', 1)]);
    }
}
