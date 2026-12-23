#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use rune::{Env, Key, KeyEvent, Mods, Runtime};
use rune_calc::input::handle_key;
use rune_calc::view::view;
use rune_calc::{AppState, CalcMode, SCENES, ThemeId};

fn make_rt(state: AppState, size: (f32, f32)) -> Runtime<AppState> {
    let mut rt = Runtime::new(state, view, size, Env::new(true, 2.0));
    rt.frame(0.0);
    rt
}

fn click_key(rt: &mut Runtime<AppState>, key: &str) {
    let (x, y) = rt
        .find(key)
        .unwrap_or_else(|| panic!("expected element with key `{key}`"));
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(1.0 / 60.0);
}

fn press_key(rt: &mut Runtime<AppState>, key: Key) {
    let mut handled = false;
    rt.update(|state, tx| {
        handled = handle_key(
            state,
            &KeyEvent {
                key,
                mods: Mods::default(),
            },
            tx,
        );
    });
    assert!(handled, "keyboard event was not handled");
    rt.frame(1.0 / 60.0);
}

fn rect_overlaps(a: [f32; 4], b: [f32; 4]) -> bool {
    let eps = 0.5;
    a[0] + eps < b[0] + b[2]
        && a[0] + a[2] > b[0] + eps
        && a[1] + eps < b[1] + b[3]
        && a[1] + a[3] > b[1] + eps
}

#[test]
fn pointer_click_e2e_arithmetic_flow() {
    let mut rt = make_rt(AppState::new(), (440.0, 700.0));

    for k in ["btn-4", "btn-2", "btn-mul", "btn-1", "btn-dot", "btn-5"] {
        click_key(&mut rt, k);
    }
    assert_eq!(rt.state.engine.live_preview().as_deref(), Some("= 63"));

    click_key(&mut rt, "btn-eq");
    assert_eq!(rt.state.engine.display_value(), "63");
    assert_eq!(rt.state.engine.history().len(), 1);
    assert_eq!(rt.state.engine.history()[0].result_display, "63");
}

#[test]
fn keyboard_e2e_precedence_and_ui_toggles() {
    let mut rt = make_rt(AppState::new(), (580.0, 700.0));

    for ch in ["2", "+", "3", "*", "4"] {
        press_key(&mut rt, Key::Text(ch.to_owned()));
    }
    press_key(&mut rt, Key::Enter);
    assert_eq!(rt.state.engine.display_value(), "14");

    press_key(&mut rt, Key::Text("s".to_owned()));
    assert_eq!(rt.state.engine.mode(), CalcMode::Scientific);

    press_key(&mut rt, Key::Text("h".to_owned()));
    assert!(rt.state.history_open);

    press_key(&mut rt, Key::Text("t".to_owned()));
    assert_eq!(rt.state.theme, ThemeId::Porcelain);

    press_key(&mut rt, Key::Escape);
    assert_eq!(rt.state.engine.display_value(), "0");
}

#[test]
fn all_scenes_have_clean_non_overlapping_geometry() {
    for &(name, setup) in SCENES {
        let mut state = AppState::new();
        setup(&mut state);
        let size = if state.engine.is_scientific() {
            (580.0, 700.0)
        } else {
            (440.0, 700.0)
        };
        let mut rt = make_rt(state, size);
        for _ in 0..10 {
            rt.frame(1.0 / 60.0);
        }

        let elements = rt.elements();
        let bezel = elements
            .iter()
            .find(|e| e.key.as_deref() == Some("display-bezel"))
            .unwrap_or_else(|| panic!("scene `{name}` missing display-bezel"))
            .rect;
        let value = elements
            .iter()
            .find(|e| e.key.as_deref() == Some("display-value"))
            .unwrap_or_else(|| panic!("scene `{name}` missing display-value"))
            .rect;

        assert!(
            value[0] >= bezel[0] - 1.0 && value[0] + value[2] <= bezel[0] + bezel[2] + 1.0,
            "scene `{name}` display-value overflowed bezel horizontally: value={value:?} bezel={bezel:?}"
        );

        let buttons: Vec<_> = elements
            .iter()
            .filter(|e| {
                e.key
                    .as_deref()
                    .is_some_and(|k| k.starts_with("btn-") && k != "btn-history-clear")
            })
            .collect();

        assert!(
            buttons.len() >= 20,
            "scene `{name}` expected >= 20 buttons, found {}",
            buttons.len()
        );

        for b in &buttons {
            let r = b.rect;
            assert!(
                r[2] > 10.0 && r[3] > 10.0,
                "scene `{name}` button `{:?}` collapsed: {r:?}",
                b.key
            );
            assert!(
                r[0] >= -0.5
                    && r[1] >= -0.5
                    && r[0] + r[2] <= size.0 + 0.5
                    && r[1] + r[3] <= size.1 + 0.5,
                "scene `{name}` button `{:?}` out of viewport {size:?}: {r:?}",
                b.key
            );
        }

        for i in 0..buttons.len() {
            for j in (i + 1)..buttons.len() {
                assert!(
                    !rect_overlaps(buttons[i].rect, buttons[j].rect),
                    "scene `{name}` overlapping buttons `{:?}` ({:?}) and `{:?}` ({:?})",
                    buttons[i].key,
                    buttons[i].rect,
                    buttons[j].key,
                    buttons[j].rect
                );
            }
        }
    }
}

#[test]
fn all_scenes_expose_accessible_button_names() {
    for &(name, setup) in SCENES {
        let mut state = AppState::new();
        setup(&mut state);
        let size = if state.engine.is_scientific() {
            (580.0, 700.0)
        } else {
            (440.0, 700.0)
        };
        let rt = make_rt(state, size);
        let a11y_json = rt.accessibility_json();
        assert!(
            a11y_json.is_object() || a11y_json.is_array(),
            "scene `{name}` returned empty accessibility tree"
        );
        let rendered = format!("{a11y_json}");
        assert!(
            rendered.contains("Equals"),
            "scene `{name}` missing accessible label `Equals`"
        );
        assert!(
            rendered.contains("Result"),
            "scene `{name}` missing accessible label `Result`"
        );
    }
}

#[test]
fn spring_transitions_settle_without_nan_geometry() {
    let mut rt = make_rt(AppState::new(), (580.0, 700.0));
    click_key(&mut rt, "mode-scientific");
    click_key(&mut rt, "btn-history");
    for _ in 0..60 {
        rt.frame(1.0 / 60.0);
    }
    for el in rt.elements() {
        assert!(
            el.rect.iter().all(|v| v.is_finite()),
            "non-finite rect on `{:?}`: {:?}",
            el.key,
            el.rect
        );
    }
}
