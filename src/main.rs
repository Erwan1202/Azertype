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
                        drop(st);
                        let results = results_view::build(&stats);
                        stack.add_named(&results, Some("results"));
                        stack.set_visible_child_name("results");
                        return glib::Propagation::Stop;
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
