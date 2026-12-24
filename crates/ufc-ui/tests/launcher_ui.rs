#![allow(clippy::unwrap_used, clippy::expect_used)]

//! Тесты скелета лаунчера (P0-13): никаких хардкодов стилей и английских строк
//! в UI-коде, покрытие i18n-ключей экранами и клавиатурная навигация
//! (симуляция Tab/Shift+Tab/Enter через `egui::Context::run_ui`).

use std::fs;

use egui::{vec2, Context, Event, Key as EguiKey, Modifiers, Pos2, RawInput, Rect};
use ufc_ui::i18n::Key;
use ufc_ui::launcher::{LauncherApp, Screen, Settings};

fn launcher_sources() -> Vec<(&'static str, String)> {
    let root = env!("CARGO_MANIFEST_DIR");
    [
        "src/format.rs",
        "src/launcher.rs",
        "src/node_dashboard.rs",
        "src/state_view.rs",
        "src/tx_builder.rs",
        "src/wallet.rs",
        "src/bin/ufc-launcher.rs",
    ]
    .into_iter()
    .map(|relative| {
        let path = format!("{root}/{relative}");
        (
            relative,
            fs::read_to_string(&path).expect("launcher source readable"),
        )
    })
    .collect()
}

fn contains_hex_color(source: &str) -> bool {
    let bytes = source.as_bytes();
    for index in 0..bytes.len().saturating_sub(6) {
        if bytes[index] == b'#'
            && bytes[index + 1..index + 7]
                .iter()
                .all(|byte| byte.is_ascii_hexdigit())
        {
            return true;
        }
    }
    false
}

#[test]
fn ui_code_has_no_hardcoded_colors() {
    for (name, source) in launcher_sources() {
        assert!(
            !contains_hex_color(&source),
            "{name}: цвета только из design/tokens.toml"
        );
        for forbidden in ["Color32::from_rgb(", "Color32::from_rgba("] {
            assert!(
                !source.contains(forbidden),
                "{name}: найден хардкод цвета `{forbidden}`"
            );
        }
    }
}

#[test]
fn ui_code_has_no_english_literals() {
    for (name, source) in launcher_sources() {
        for forbidden in ["label(\"", "heading(\"", "button(\""] {
            assert!(
                !source.contains(forbidden),
                "{name}: строка UI должна идти через i18n (`{forbidden}`)"
            );
        }
    }
}

#[test]
fn all_screens_use_i18n_keys_and_honest_stubs() {
    let available: std::collections::HashSet<Key> = Key::ALL.iter().copied().collect();
    for screen in Screen::ALL {
        assert!(available.contains(&screen.nav_key()), "{screen:?}: nav key");
        assert!(
            available.contains(&screen.title_key()),
            "{screen:?}: title key"
        );
        for key in screen.content_keys() {
            assert!(available.contains(key), "{screen:?}: content key {key:?}");
        }
        if *screen != Screen::Settings {
            assert!(
                screen.content_keys().contains(&Key::CommonUnavailable),
                "{screen:?}: honest unavailable marker обязателен"
            );
            assert!(
                screen.content_keys().contains(&Key::CommonStageNote),
                "{screen:?}: явная пометка о стадии обязательна"
            );
        }
    }
}

fn key_event(key: EguiKey, shift: bool) -> RawInput {
    let modifiers = Modifiers {
        shift,
        ..Modifiers::NONE
    };
    let press = |pressed| Event::Key {
        key,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers,
    };
    RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(800.0, 600.0))),
        events: vec![press(false), press(true)],
        ..Default::default()
    }
}

fn frame(ctx: &Context, app: &mut LauncherApp, input: RawInput) {
    let mut output = ctx.run_ui(input, |ui| app.draw(ui));
    output.textures_delta.clear();
}

#[test]
fn tab_enter_and_shift_tab_navigation_works() {
    let ctx = Context::default();
    let mut app = LauncherApp::new(Settings::default());

    frame(&ctx, &mut app, key_event(EguiKey::Tab, false));
    assert_eq!(
        app.focus,
        Screen::Wallet.index(),
        "Tab должен двигать фокус"
    );

    frame(&ctx, &mut app, key_event(EguiKey::Enter, false));
    assert_eq!(app.screen, Screen::Wallet, "Enter должен открывать экран");

    frame(&ctx, &mut app, key_event(EguiKey::Tab, true));
    assert_eq!(
        app.focus,
        Screen::Home.index(),
        "Shift+Tab с Wallet возвращает на Home"
    );

    frame(&ctx, &mut app, key_event(EguiKey::Tab, true));
    assert_eq!(
        app.focus,
        Screen::Settings.index(),
        "Shift+Tab должен циклически переходить к последнему экрану"
    );
}

#[test]
fn escape_returns_to_home_from_every_client_screen() {
    let ctx = Context::default();
    let mut app = LauncherApp::new(Settings::default());

    for screen in Screen::ALL {
        app.set_screen(*screen);
        frame(&ctx, &mut app, key_event(EguiKey::Escape, false));
        assert_eq!(
            app.screen,
            Screen::Home,
            "{screen:?}: Esc должен возвращать на Home"
        );
        assert_eq!(app.focus, Screen::Home.index());
    }
}

#[test]
fn settings_controls_are_reachable_by_keyboard() {
    let ctx = Context::default();
    let mut app = LauncherApp::new(Settings::default());
    app.set_screen(Screen::Settings);

    frame(&ctx, &mut app, key_event(EguiKey::Tab, false));
    assert_eq!(app.focus, Screen::ALL.len(), "фокус на языковых кнопках");
    frame(&ctx, &mut app, key_event(EguiKey::Enter, false));
    assert_eq!(
        app.locale(),
        ufc_ui::i18n::Locale::Ru,
        "Enter переключает локаль"
    );

    frame(&ctx, &mut app, key_event(EguiKey::Tab, false));
    assert_eq!(app.focus, Screen::ALL.len() + 1, "фокус на кнопках темы");
    frame(&ctx, &mut app, key_event(EguiKey::Enter, false));
    assert_eq!(
        app.theme(),
        ufc_ui::launcher::Theme::Light,
        "Enter переключает тему"
    );

    frame(&ctx, &mut app, key_event(EguiKey::Tab, true));
    assert_eq!(app.focus, Screen::ALL.len(), "Shift+Tab возвращает к языку");
}
