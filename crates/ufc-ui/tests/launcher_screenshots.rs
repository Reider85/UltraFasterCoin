#![allow(clippy::unwrap_used, clippy::expect_used)]

//! Headless-скриншоты экранов лаунчера (P0-13): CPU-растеризатор
//! `dream-soft-render` прогоняет тот же UI-код через `egui::Context::run_ui`,
//! без окна и GPU. По умолчанию тест проверяет детерминизм и непустоту кадра;
//! при `UFC_SCREENSHOT_DIR=<dir>` записывает PNG-файлы для PR.

use std::collections::hash_map::DefaultHasher;
use std::env;
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::Path;

use dream_soft_render::egui_adapter::RenderFrame;
use dream_soft_render::SoftwareRenderer;
use egui::Context;
use png::{BitDepth, ColorType, Encoder};
use ufc_ui::launcher::{LauncherApp, Screen, Settings, Theme};

const WIDTH: usize = 1024;
const HEIGHT: usize = 640;

fn render(screen: Screen, theme: Theme) -> Vec<u8> {
    let ctx = Context::default();
    let settings = Settings {
        theme: theme.code().to_string(),
        ..Settings::default()
    };
    let mut app = LauncherApp::new(settings);
    app.set_screen(screen);
    app.apply_visuals(&ctx);

    let mut renderer = SoftwareRenderer::default();
    renderer
        .render_egui(WIDTH, HEIGHT, &RenderFrame::new(&ctx), |ui| app.draw(ui))
        .expect("headless frame renders");
    renderer.surface().pixels.clone()
}

fn hash(bytes: &[u8]) -> u64 {
    let mut hasher = DefaultHasher::new();
    bytes.hash(&mut hasher);
    hasher.finish()
}

fn write_png(path: &Path, rgba: &[u8]) {
    let file = fs::File::create(path).expect("screenshot file");
    let mut encoder = Encoder::new(file, WIDTH as u32, HEIGHT as u32);
    encoder.set_color(ColorType::Rgba);
    encoder.set_depth(BitDepth::Eight);
    let mut writer = encoder.write_header().expect("png header");
    writer.write_image_data(rgba).expect("png data");
}

#[test]
fn launcher_screens_render_deterministically() {
    let output = env::var_os("UFC_SCREENSHOT_DIR");

    for (index, screen) in Screen::ALL.iter().copied().enumerate() {
        let first = render(screen, Theme::Dark);
        let second = render(screen, Theme::Dark);
        assert_eq!(first.len(), WIDTH * HEIGHT * 4);
        assert_eq!(
            hash(&first),
            hash(&second),
            "{screen:?}: кадр недетерминирован"
        );
        assert_ne!(
            hash(&first),
            hash(&vec![0; first.len()]),
            "{screen:?}: пустой кадр"
        );
        assert_eq!(first[3], 255, "{screen:?}: кадр должен быть непрозрачным");

        if let Some(directory) = &output {
            let dir = Path::new(directory);
            fs::create_dir_all(dir).expect("screenshot dir");
            let path = dir.join(format!("{:02}-{:?}.png", index + 1, screen));
            write_png(&path, &first);
        }
    }
}
