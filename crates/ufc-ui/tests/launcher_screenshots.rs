#![allow(clippy::unwrap_used, clippy::expect_used)]

//! Headless-скриншоты экранов клиента (P0-13, P1-15 / UFC-182): CPU-растеризатор
//! `dream-soft-render` прогоняет тот же UI-код через `egui::Context::run_ui`,
//! без окна и GPU. По умолчанию тест проверяет детерминизм, непустоту и
//! непрозрачность кадра; при `UFC_SCREENSHOT_DIR=<dir>` записывает PNG-файлы
//! всех экранов в двух темах. На Linux дополнительно сверяется пиксель-в-пиксель
//! с закоммиченными golden-скриншотами (`docs/ui/screenshots/`); на остальных
//! ОС полное сравнение отключено из-за различий системных шрифтов/растеризации.

use std::collections::hash_map::DefaultHasher;
use std::env;
use std::fs;
use std::hash::{Hash, Hasher};
#[cfg(target_os = "linux")]
use std::io::BufReader;
use std::path::Path;

use dream_soft_render::egui_adapter::RenderFrame;
use dream_soft_render::SoftwareRenderer;
use egui::Context;
#[cfg(target_os = "linux")]
use png::Decoder;
use png::{BitDepth, ColorType, Encoder};
use ufc_ui::launcher::{LauncherApp, Screen, Settings, Theme};

const WIDTH: usize = 1024;
const HEIGHT: usize = 640;
#[cfg(target_os = "linux")]
const GOLDEN_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/ui/screenshots");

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

#[cfg(target_os = "linux")]
fn read_png(path: &Path) -> Vec<u8> {
    let decoder = Decoder::new(BufReader::new(
        fs::File::open(path).expect("golden screenshot readable"),
    ));
    let mut reader = decoder.read_info().expect("golden png header");
    let mut buffer = vec![0; reader.output_buffer_size().expect("golden png buffer size")];
    let info = reader.next_frame(&mut buffer).expect("golden png frame");
    assert_eq!(info.width as usize, WIDTH, "{path:?}: ширина");
    assert_eq!(info.height as usize, HEIGHT, "{path:?}: высота");
    assert_eq!(info.color_type, ColorType::Rgba, "{path:?}: цветовой тип");
    buffer.truncate(info.buffer_size());
    buffer
}

#[test]
fn launcher_screens_render_deterministically() {
    let output = env::var_os("UFC_SCREENSHOT_DIR");

    for (index, screen) in Screen::ALL.iter().copied().enumerate() {
        for theme in Theme::ALL {
            let first = render(screen, *theme);
            let second = render(screen, *theme);
            assert_eq!(first.len(), WIDTH * HEIGHT * 4);
            assert_eq!(
                hash(&first),
                hash(&second),
                "{screen:?}/{theme:?}: кадр недетерминирован"
            );
            assert_ne!(
                hash(&first),
                hash(&vec![0; first.len()]),
                "{screen:?}/{theme:?}: пустой кадр"
            );
            assert_eq!(
                first[3], 255,
                "{screen:?}/{theme:?}: кадр должен быть непрозрачным"
            );

            let name = format!("{:02}-{screen:?}-{}.png", index + 1, theme.code());
            if let Some(directory) = &output {
                let given = Path::new(directory);
                let dir = if given.is_absolute() {
                    given.to_path_buf()
                } else {
                    Path::new(env!("CARGO_MANIFEST_DIR"))
                        .join("../..")
                        .join(given)
                };
                fs::create_dir_all(&dir).expect("screenshot dir");
                write_png(&dir.join(&name), &first);
            }
            #[cfg(target_os = "linux")]
            {
                let golden = Path::new(GOLDEN_DIR).join(&name);
                assert!(
                    golden.exists(),
                    "нет golden-скриншота {golden:?} (сгенерируйте UFC_SCREENSHOT_DIR={GOLDEN_DIR})"
                );
                assert_eq!(
                    first,
                    read_png(&golden),
                    "{name}: расхождение с golden-скриншотом"
                );
            }
        }
    }
}
