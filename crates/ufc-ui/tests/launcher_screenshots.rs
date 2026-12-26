#![allow(clippy::unwrap_used, clippy::expect_used)]

//! Headless-скриншоты экранов клиента (P0-13, P1-15 / UFC-182): CPU-растеризатор
//! `dream-soft-render` прогоняет тот же UI-код через `egui::Context::run_ui`,
//! без окна и GPU. По умолчанию тест проверяет детерминизм, непустоту и
//! непрозрачность кадра; при `UFC_SCREENSHOT_DIR=<dir>` записывает PNG-файлы
//! всех экранов в двух темах.
//!
//! Пиксельный golden-gate включается только на канонической платформе
//! (`tests/golden/screenshots.json`: `canonical_os`, `runner_image`) при
//! `UFC_UI_GOLDEN=1` — в CI это только закреплённый Ubuntu-раннер. Манифест
//! привязывает каждый PNG к SHA-256 и не позволяет случайно закоммитить
//! скриншоты, снятые на другой ОС/раннере (причина падения run 51821668617).
//! Обновление goldens: `UFC_UI_UPDATE_GOLDEN=1` на канонической платформе.

use std::collections::{hash_map::DefaultHasher, BTreeMap};
use std::env;
use std::fs;
use std::hash::{Hash, Hasher};
use std::io::BufReader;
use std::path::Path;

use dream_soft_render::egui_adapter::RenderFrame;
use dream_soft_render::SoftwareRenderer;
use egui::Context;
use png::{BitDepth, ColorType, Decoder, Encoder};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use ufc_ui::launcher::{LauncherApp, Screen, Settings, Theme};

const WIDTH: usize = 1024;
const HEIGHT: usize = 640;
const GOLDEN_MANIFEST: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/golden/screenshots.json");
const GOLDEN_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/ui/screenshots");

#[derive(Debug, Deserialize, Serialize)]
struct GoldenManifest {
    version: u16,
    canonical_os: String,
    runner_image: String,
    algorithm: String,
    width: usize,
    height: usize,
    frames: BTreeMap<String, String>,
}

impl GoldenManifest {
    fn load() -> Self {
        let bytes = fs::read(GOLDEN_MANIFEST).expect("golden manifest readable");
        let manifest: Self = serde_json::from_slice(&bytes).expect("golden manifest parseable");
        assert_eq!(manifest.version, 1, "golden manifest version");
        assert_eq!(
            manifest.algorithm, "sha256-png",
            "golden manifest algorithm"
        );
        assert_eq!(manifest.width, WIDTH, "golden manifest width");
        assert_eq!(manifest.height, HEIGHT, "golden manifest height");
        manifest
    }

    fn save(&self) {
        let json = serde_json::to_string_pretty(self).expect("golden manifest serialize");
        fs::write(GOLDEN_MANIFEST, format!("{json}\n")).expect("golden manifest writable");
    }

    fn assert_canonical(&self) {
        assert_eq!(
            env::consts::OS,
            self.canonical_os,
            "golden-скриншоты каноничны только для {} (раннер {}); перегенерируйте их там \
             через UFC_UI_UPDATE_GOLDEN=1, текущая ОС: {}",
            self.runner_image,
            self.canonical_os,
            env::consts::OS
        );
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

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
    let gate = env::var("UFC_UI_GOLDEN").ok().as_deref() == Some("1");
    let update = env::var("UFC_UI_UPDATE_GOLDEN").ok().as_deref() == Some("1");
    let mut manifest = GoldenManifest::load();
    if gate || update {
        manifest.assert_canonical();
    }

    let mut captured: BTreeMap<String, Vec<u8>> = BTreeMap::new();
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
            captured.insert(name, first);
        }
    }

    if update {
        let dir = Path::new(GOLDEN_DIR);
        fs::create_dir_all(dir).expect("golden screenshot dir");
        for (name, rgba) in &captured {
            let path = dir.join(name);
            write_png(&path, rgba);
            let golden_bytes = fs::read(&path).expect("golden screenshot readable");
            manifest
                .frames
                .insert(name.clone(), sha256_hex(&golden_bytes));
        }
        manifest.save();
    } else if gate {
        assert_eq!(
            manifest.frames.len(),
            captured.len(),
            "манифест golden-скриншотов расходится с набором экранов"
        );
        let dir = Path::new(GOLDEN_DIR);
        for (name, rgba) in &captured {
            let expected = manifest
                .frames
                .get(name)
                .unwrap_or_else(|| panic!("нет записи в манифесте для {name}"));
            let path = dir.join(name);
            let golden_bytes = fs::read(&path).unwrap_or_else(|_| {
                panic!(
                    "нет golden-скриншота {path:?} (сгенерируйте UFC_UI_UPDATE_GOLDEN=1 на {})",
                    manifest.runner_image
                )
            });
            assert_eq!(
                sha256_hex(&golden_bytes),
                *expected,
                "{name}: golden PNG не совпадает с манифестом (перезаписан на другой ОС?)"
            );
            assert_eq!(
                *rgba,
                read_png(&path),
                "{name}: расхождение с golden-скриншотом"
            );
        }
    }
}
