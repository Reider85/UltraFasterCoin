//! Точка входа desktop-лаунчера UltraFasterCoin (P0-13, ADR-0013).
//!
//! Все строки интерфейса берутся из i18n, все стили — из дизайн-токенов.
//! Логирование в скелете не инициализируется: `ufc-node` в лаунчер не тянется.

use ufc_ui::i18n::{lookup, Key};
use ufc_ui::launcher::{LauncherApp, Settings};

fn main() {
    let (settings, config_error) = Settings::load_or_default();
    let locale = settings.locale();
    let title = lookup(locale, Key::AppTitle);
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };

    let result = eframe::run_native(
        title,
        options,
        Box::new(move |creation_context| {
            let mut app = LauncherApp::new(settings);
            app.config_error = config_error;
            app.apply_visuals(&creation_context.egui_ctx);
            Ok(Box::new(app) as Box<dyn eframe::App>)
        }),
    );
    if result.is_err() {
        std::process::exit(1);
    }
}
