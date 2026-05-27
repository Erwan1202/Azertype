# Azertype — Phase 1 : Fondation & moteur de frappe — Plan d'implémentation


**Goal:** Avoir une application GTK4/libadwaita qui ouvre une fenêtre, fait taper un extrait codé en dur en frappe bloquante avec surlignage temps réel, et affiche un écran de résultats (MPM/CPM/précision/touches fautives) à la fin.

**Architecture:** Le moteur de frappe est un module Rust pur (sans GTK), entièrement testé en TDD : il compare la frappe au texte attendu, bloque sur les fautes, compte les erreurs par touche, et calcule les stats à partir d'une durée passée en paramètre (timing déterministe, donc testable). L'UI GTK lit l'état du moteur pour produire un balisage Pango et capture les touches via un `EventControllerKey`.

**Tech Stack:** Rust (edition 2021), `gtk4` (importé `gtk`), `libadwaita` (importé `adw`), Pango markup. Build via Cargo (Meson arrive en Phase 5).


---

## Structure des fichiers (cible Phase 1)

- `Cargo.toml` — métadonnées + dépendances gtk4/libadwaita.
- `src/main.rs` — point d'entrée : `adw::Application`, fenêtre, câblage clavier ↔ moteur, transition frappe → résultats.
- `src/engine.rs` — moteur de frappe **pur** (logique + stats) + tests unitaires.
- `src/frappe_view.rs` — rendu Pango du texte (`render_markup`, pur + testé) et construction du widget de frappe (`build`).
- `src/results_view.rs` — sélection des touches fautives (`top_error_keys`, pur + testé) et construction de l'écran résultats (`build`).

Chaque fichier a une responsabilité unique. La logique testable (moteur, rendu markup, tri des touches) est isolée des constructions GTK.

---

### Task 1 : Squelette du projet

**Files:**
- Create: `Cargo.toml`, `src/main.rs` (via `cargo init`)
- Create: `src/engine.rs`

- [ ] **Step 1 : Initialiser le projet Cargo**

Run :
```bash
cd /home/erwan/Desktop/Projet_Perso/APP/Azertype
cargo init --name azertype
```
Expected : crée `Cargo.toml` et `src/main.rs` (hello world). `.gitignore` existe déjà (ne pas l'écraser).

- [ ] **Step 2 : Fixer l'édition et créer le module moteur**

Remplacer `Cargo.toml` par :
```toml
[package]
name = "azertype"
version = "0.1.0"
edition = "2021"

[dependencies]
```

Créer `src/engine.rs` vide (juste un commentaire) :
```rust
// Moteur de frappe — logique pure, sans dépendance UI.
```

Remplacer `src/main.rs` par :
```rust
mod engine;

fn main() {
    println!("Azertype");
}
```

- [ ] **Step 3 : Vérifier que ça compile**

Run : `cargo build`
Expected : compile sans erreur (warning éventuel « unused » toléré).

- [ ] **Step 4 : Commit**

```bash
git add Cargo.toml Cargo.lock src/
git commit -m "chore(init): squelette Cargo et module moteur"
```

---

### Task 2 : Moteur de frappe — cœur (TDD)

**Files:**
- Modify: `src/engine.rs`

- [ ] **Step 1 : Écrire les tests qui échouent**

Ajouter à la fin de `src/engine.rs` :
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn advances_on_correct_char() {
        let mut e = Engine::new("ab");
        assert_eq!(e.input('a'), InputResult::Correct);
        assert_eq!(e.position(), 1);
        assert_eq!(e.errors(), 0);
    }

    #[test]
    fn blocks_and_counts_error_on_wrong_char() {
        let mut e = Engine::new("ab");
        assert_eq!(e.input('z'), InputResult::Wrong);
        assert_eq!(e.position(), 0);
        assert_eq!(e.errors(), 1);
    }

    #[test]
    fn finished_on_last_correct_char() {
        let mut e = Engine::new("ab");
        e.input('a');
        assert_eq!(e.input('b'), InputResult::Finished);
        assert!(e.is_finished());
    }

    #[test]
    fn per_key_errors_track_expected_accent() {
        let mut e = Engine::new("café");
        e.input('c');
        e.input('a');
        e.input('f');
        assert_eq!(e.input('e'), InputResult::Wrong);
        assert_eq!(e.per_key_errors().get(&'é'), Some(&1));
        assert_eq!(e.input('é'), InputResult::Finished);
    }

    #[test]
    fn backspace_moves_cursor_back() {
        let mut e = Engine::new("ab");
        e.input('a');
        e.backspace();
        assert_eq!(e.position(), 0);
        e.backspace();
        assert_eq!(e.position(), 0);
    }

    #[test]
    fn status_reflects_position() {
        let mut e = Engine::new("ab");
        e.input('a');
        assert_eq!(e.status_at(0), CharStatus::Correct);
        assert_eq!(e.status_at(1), CharStatus::Current);
    }
}
```

- [ ] **Step 2 : Lancer les tests pour vérifier qu'ils échouent**

Run : `cargo test --lib engine`
Expected : ÉCHEC à la compilation (`cannot find type Engine`, `InputResult`, etc.).

- [ ] **Step 3 : Écrire l'implémentation minimale**

Remplacer le contenu de `src/engine.rs` (en gardant le `mod tests` ajouté à l'étape 1 à la fin) par :
```rust
// Moteur de frappe — logique pure, sans dépendance UI.

use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputResult {
    Correct,
    Wrong,
    Finished,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CharStatus {
    Correct,
    Current,
    Pending,
}

pub struct Engine {
    target: Vec<char>,
    pos: usize,
    errors: u32,
    per_key_errors: HashMap<char, u32>,
}

impl Engine {
    pub fn new(target: &str) -> Self {
        Engine {
            target: target.chars().collect(),
            pos: 0,
            errors: 0,
            per_key_errors: HashMap::new(),
        }
    }

    pub fn input(&mut self, c: char) -> InputResult {
        if self.pos >= self.target.len() {
            return InputResult::Finished;
        }
        let expected = self.target[self.pos];
        if c == expected {
            self.pos += 1;
            if self.pos == self.target.len() {
                InputResult::Finished
            } else {
                InputResult::Correct
            }
        } else {
            self.errors += 1;
            *self.per_key_errors.entry(expected).or_insert(0) += 1;
            InputResult::Wrong
        }
    }

    pub fn backspace(&mut self) {
        self.pos = self.pos.saturating_sub(1);
    }

    pub fn is_finished(&self) -> bool {
        self.pos >= self.target.len()
    }

    pub fn position(&self) -> usize {
        self.pos
    }

    pub fn errors(&self) -> u32 {
        self.errors
    }

    pub fn per_key_errors(&self) -> &HashMap<char, u32> {
        &self.per_key_errors
    }

    pub fn target(&self) -> &[char] {
        &self.target
    }

    pub fn status_at(&self, i: usize) -> CharStatus {
        if i < self.pos {
            CharStatus::Correct
        } else if i == self.pos {
            CharStatus::Current
        } else {
            CharStatus::Pending
        }
    }
}
```

- [ ] **Step 4 : Lancer les tests pour vérifier qu'ils passent**

Run : `cargo test --lib engine`
Expected : 6 tests PASS.

- [ ] **Step 5 : Commit**

```bash
git add src/engine.rs
git commit -m "feat(engine): frappe bloquante et comptage des fautes par touche"
```

---

### Task 3 : Moteur de frappe — statistiques (TDD)

**Files:**
- Modify: `src/engine.rs`

- [ ] **Step 1 : Écrire les tests qui échouent**

Dans `src/engine.rs`, ajouter ces tests à l'intérieur du `mod tests` existant (après les tests de la Task 2) :
```rust
    #[test]
    fn stats_perfect_run() {
        let mut e = Engine::new("abcde");
        for c in "abcde".chars() {
            e.input(c);
        }
        let s = e.stats(std::time::Duration::from_secs(60));
        assert_eq!(s.cpm, 5.0);
        assert_eq!(s.mpm, 1.0);
        assert_eq!(s.accuracy, 100.0);
        assert_eq!(s.errors, 0);
    }

    #[test]
    fn stats_accuracy_with_errors() {
        let mut e = Engine::new("ab");
        e.input('z');
        e.input('a');
        e.input('b');
        let s = e.stats(std::time::Duration::from_secs(60));
        assert!((s.accuracy - 66.6667).abs() < 0.01);
        assert_eq!(s.errors, 1);
    }

    #[test]
    fn stats_zero_elapsed_is_safe() {
        let e = Engine::new("ab");
        let s = e.stats(std::time::Duration::from_secs(0));
        assert_eq!(s.cpm, 0.0);
        assert_eq!(s.mpm, 0.0);
        assert_eq!(s.accuracy, 100.0);
    }
```

- [ ] **Step 2 : Lancer les tests pour vérifier qu'ils échouent**

Run : `cargo test --lib engine`
Expected : ÉCHEC compilation (`no method named stats`, `no type Stats`).

- [ ] **Step 3 : Écrire l'implémentation**

Dans `src/engine.rs`, ajouter le struct `Stats` après l'enum `CharStatus` :
```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Stats {
    pub mpm: f64,
    pub cpm: f64,
    pub accuracy: f64,
    pub errors: u32,
    pub per_key_errors: HashMap<char, u32>,
}
```

Et ajouter cette méthode dans le bloc `impl Engine` (après `status_at`) :
```rust
    pub fn stats(&self, elapsed: std::time::Duration) -> Stats {
        let minutes = elapsed.as_secs_f64() / 60.0;
        let correct = self.pos as f64;
        let cpm = if minutes > 0.0 { correct / minutes } else { 0.0 };
        let mpm = cpm / 5.0;
        let total = self.pos as u32 + self.errors;
        let accuracy = if total > 0 {
            (self.pos as f64 / total as f64) * 100.0
        } else {
            100.0
        };
        Stats {
            mpm,
            cpm,
            accuracy,
            errors: self.errors,
            per_key_errors: self.per_key_errors.clone(),
        }
    }
```

- [ ] **Step 4 : Lancer les tests pour vérifier qu'ils passent**

Run : `cargo test --lib engine`
Expected : 9 tests PASS au total.

- [ ] **Step 5 : Commit**

```bash
git add src/engine.rs
git commit -m "feat(engine): calcul MPM/CPM et précision"
```

---

### Task 4 : Rendu Pango du texte (TDD)

**Files:**
- Create: `src/frappe_view.rs`
- Modify: `src/main.rs` (ajout `mod frappe_view;`)

- [ ] **Step 1 : Déclarer le module**

Dans `src/main.rs`, ajouter sous `mod engine;` :
```rust
mod frappe_view;
```

- [ ] **Step 2 : Écrire les tests qui échouent**

Créer `src/frappe_view.rs` :
```rust
use crate::engine::{CharStatus, Engine};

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
}
```

- [ ] **Step 3 : Lancer les tests pour vérifier qu'ils échouent**

Run : `cargo test --lib frappe_view`
Expected : ÉCHEC compilation (`cannot find function render_markup`).

- [ ] **Step 4 : Écrire l'implémentation**

Dans `src/frappe_view.rs`, ajouter au-dessus du `mod tests` :
```rust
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
```

- [ ] **Step 5 : Lancer les tests pour vérifier qu'ils passent**

Run : `cargo test --lib frappe_view`
Expected : 3 tests PASS.

- [ ] **Step 6 : Commit**

```bash
git add src/main.rs src/frappe_view.rs
git commit -m "feat(ui): rendu Pango du texte de frappe"
```

---

### Task 5 : Fenêtre GTK4/libadwaita + écran de frappe (vérif manuelle)

**Files:**
- Modify: `Cargo.toml`
- Modify: `src/frappe_view.rs` (ajout `build`)
- Modify: `src/main.rs` (réécriture en app GTK)

- [ ] **Step 1 : Ajouter les dépendances**

Remplacer la section `[dependencies]` de `Cargo.toml` par :
```toml
[dependencies]
gtk = { package = "gtk4", version = "0.9", features = ["v4_10"] }
adw = { package = "libadwaita", version = "0.7", features = ["v1_4"] }
```
Note : versions indicatives. Si `cargo build` signale une incompatibilité avec la version GTK installée sur Fedora, ajuster (`cargo add gtk4`, `cargo add libadwaita`) puis garder l'alias `package =`.

- [ ] **Step 2 : Ajouter le constructeur de widget de frappe**

Dans `src/frappe_view.rs`, ajouter en haut du fichier :
```rust
use gtk::prelude::*;
use gtk::{Align, Box as GtkBox, Justification, Label, Orientation};
```
Et ajouter cette fonction (après `render_markup`, avant `mod tests`) :
```rust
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
```

- [ ] **Step 3 : Réécrire `src/main.rs` (fenêtre minimale)**

Remplacer **tout** `src/main.rs` par :
```rust
mod engine;
mod frappe_view;

use adw::prelude::*;
use gtk::glib;

use crate::engine::Engine;

const APP_ID: &str = "io.github.azertype.Azertype";
const EXTRAIT: &str = "Longtemps, je me suis couché de bonne heure.";

fn main() -> glib::ExitCode {
    let app = adw::Application::builder().application_id(APP_ID).build();
    app.connect_activate(build_ui);
    app.run()
}

fn build_ui(app: &adw::Application) {
    let engine = Engine::new(EXTRAIT);

    let (page, label) = frappe_view::build();
    label.set_markup(&frappe_view::render_markup(&engine, false));

    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("Azertype")
        .default_width(720)
        .default_height(420)
        .content(&page)
        .build();

    window.present();
}
```

- [ ] **Step 4 : Compiler**

Run : `cargo build`
Expected : compile (le téléchargement des crates GTK peut prendre un moment). En cas d'erreur d'API, ajuster selon le message du compilateur.

- [ ] **Step 5 : Vérification manuelle**

Run : `cargo run`
Expected : une fenêtre « Azertype » s'ouvre, affichant l'extrait avec le premier caractère souligné en bleu et le reste en gris. Fermer la fenêtre.

- [ ] **Step 6 : Commit**

```bash
git add Cargo.toml Cargo.lock src/frappe_view.rs src/main.rs
git commit -m "feat(ui): fenêtre GTK4/libadwaita et écran de frappe"
```

---

### Task 6 : Écran de résultats (TDD du tri des touches + construction)

**Files:**
- Create: `src/results_view.rs`
- Modify: `src/main.rs` (ajout `mod results_view;`)

- [ ] **Step 1 : Déclarer le module**

Dans `src/main.rs`, ajouter sous `mod frappe_view;` :
```rust
mod results_view;
```

- [ ] **Step 2 : Écrire le test qui échoue**

Créer `src/results_view.rs` :
```rust
use std::collections::HashMap;

use adw::prelude::*;
use gtk::prelude::*;
use gtk::{Align, Box as GtkBox, Label, Orientation};

use crate::engine::Stats;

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
}
```

- [ ] **Step 3 : Lancer le test pour vérifier qu'il échoue**

Run : `cargo test --lib results_view`
Expected : ÉCHEC compilation (`cannot find function top_error_keys`).

- [ ] **Step 4 : Écrire l'implémentation**

Dans `src/results_view.rs`, ajouter au-dessus du `mod tests` :
```rust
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
```

- [ ] **Step 5 : Lancer les tests pour vérifier qu'ils passent**

Run : `cargo test --lib results_view`
Expected : 2 tests PASS.

- [ ] **Step 6 : Compiler l'ensemble**

Run : `cargo build`
Expected : compile (warning « function build is never used » toléré jusqu'à la Task 7).

- [ ] **Step 7 : Commit**

```bash
git add src/main.rs src/results_view.rs
git commit -m "feat(ui): écran de résultats et top des touches fautives"
```

---

### Task 7 : Capture clavier + transition vers les résultats (vérif manuelle)

**Files:**
- Modify: `src/main.rs` (réécriture complète avec état partagé + contrôleur clavier)

- [ ] **Step 1 : Réécrire `src/main.rs`**

Remplacer **tout** `src/main.rs` par :
```rust
mod engine;
mod frappe_view;
mod results_view;

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use adw::prelude::*;
use gtk::glib;
use gtk::{EventControllerKey, Stack, StackTransitionType};

use crate::engine::{Engine, InputResult};

const APP_ID: &str = "io.github.azertype.Azertype";
const EXTRAIT: &str = "Longtemps, je me suis couché de bonne heure.";

struct AppState {
    engine: Engine,
    started_at: Option<Instant>,
    error_flash: bool,
}

fn main() -> glib::ExitCode {
    let app = adw::Application::builder().application_id(APP_ID).build();
    app.connect_activate(build_ui);
    app.run()
}

fn build_ui(app: &adw::Application) {
    let state = Rc::new(RefCell::new(AppState {
        engine: Engine::new(EXTRAIT),
        started_at: None,
        error_flash: false,
    }));

    let stack = Stack::builder()
        .transition_type(StackTransitionType::SlideLeft)
        .build();

    let (frappe_page, label) = frappe_view::build();
    stack.add_named(&frappe_page, Some("frappe"));
    label.set_markup(&frappe_view::render_markup(&state.borrow().engine, false));

    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("Azertype")
        .default_width(720)
        .default_height(420)
        .content(&stack)
        .build();

    let key_controller = EventControllerKey::new();
    {
        let state = state.clone();
        let stack = stack.clone();
        let label = label.clone();
        key_controller.connect_key_pressed(move |_, keyval, _, _| {
            let mut st = state.borrow_mut();
            if st.engine.is_finished() {
                return glib::Propagation::Proceed;
            }
            if keyval == gtk::gdk::Key::BackSpace {
                st.engine.backspace();
                st.error_flash = false;
            } else if let Some(c) = keyval.to_unicode() {
                if st.started_at.is_none() {
                    st.started_at = Some(Instant::now());
                }
                match st.engine.input(c) {
                    InputResult::Correct => st.error_flash = false,
                    InputResult::Wrong => st.error_flash = true,
                    InputResult::Finished => {
                        st.error_flash = false;
                        let elapsed = st.started_at.unwrap().elapsed();
                        let stats = st.engine.stats(elapsed);
                        let results = results_view::build(&stats);
                        stack.add_named(&results, Some("results"));
                        stack.set_visible_child_name("results");
                    }
                }
            } else {
                return glib::Propagation::Proceed;
            }
            label.set_markup(&frappe_view::render_markup(&st.engine, st.error_flash));
            glib::Propagation::Stop
        });
    }
    window.add_controller(key_controller);

    window.present();
}
```

- [ ] **Step 2 : Compiler**

Run : `cargo build`
Expected : compile sans erreur. En cas d'erreur d'API (`to_unicode`, `gdk::Key`, `Propagation`), ajuster selon le message du compilateur.

- [ ] **Step 3 : Vérification manuelle**

Run : `cargo run`
Expected, en tapant l'extrait *« Longtemps, je me suis couché de bonne heure. »* :
- chaque bonne touche passe le caractère en vert et avance le curseur (souligné bleu) ;
- une mauvaise touche surligne le caractère courant en rouge et n'avance pas ;
- la touche `é` (AZERTY) fonctionne comme caractère attendu ;
- à la fin, l'écran bascule sur « Résultats » avec MPM/CPM, précision, fautes et top des touches.

- [ ] **Step 4 : Lancer toute la suite de tests**

Run : `cargo test`
Expected : tous les tests PASS (9 engine + 3 frappe_view + 2 results_view = 14).

- [ ] **Step 5 : Commit**

```bash
git add src/main.rs
git commit -m "feat(ui): capture clavier et transition vers les résultats"
```

---

## Auto-revue

**Couverture du périmètre Phase 1 :**
- Moteur de frappe pur, bloquant, fautes par touche → Tasks 2–3 ✅
- Calcul MPM/CPM/précision → Task 3 ✅
- Rendu temps réel (vert/rouge/gris) → Task 4 (markup) + Task 7 (live) ✅
- Fenêtre GTK4/libadwaita native → Task 5 ✅
- Écran résultats avec top touches fautives → Task 6 ✅
- Boucle complète frappe → résultats → Task 7 ✅
- Gestion AZERTY (accent `é`) → testée Task 2, vérifiée Task 7 ✅

Hors Phase 1 (phases suivantes) : corpus/thèmes, stockage SQLite/historique, dictée Piper, packaging Meson/Flatpak. Conforme au découpage.

**Cohérence des types :** `Engine::{new, input, backspace, is_finished, position, errors, per_key_errors, target, status_at, stats}`, `InputResult::{Correct, Wrong, Finished}`, `CharStatus::{Correct, Current, Pending}`, `Stats {mpm, cpm, accuracy, errors, per_key_errors}` — utilisés de façon identique dans `frappe_view`, `results_view` et `main`. `render_markup(&Engine, bool)`, `frappe_view::build() -> (GtkBox, Label)`, `results_view::{top_error_keys(&HashMap, usize), build(&Stats) -> GtkBox}`.

**Placeholders :** aucun TODO/TBD ; tout le code est fourni. Les versions de crates GTK sont indicatives avec procédure d'ajustement explicite (risque d'intégration assumé, signalé dans le spec).
