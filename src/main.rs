mod engine;
mod frappe_view;
mod results_view;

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
