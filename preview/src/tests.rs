use super::{HEIGHT, Item, Mode, Preview, Root, Style, Theme, WIDTH};
use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext, prelude::*, px, size};
use std::collections::HashSet;
use ui::WindowExt;

#[test]
fn directory_is_complete_and_searchable() {
    let names: HashSet<_> = Item::ALL.iter().map(|i| i.name()).collect();
    assert_eq!(names.len(), 74);
    assert!(Item::DateRangePicker.matches("日期"));
    assert!(Item::DateRangePicker.matches("range"));
    assert!(!Item::Calendar.matches("button"));
    assert_eq!(Item::search("date"), None);
    assert_eq!(Item::search("button"), Some(Item::Button));
    assert_eq!(Item::search(""), None);
    assert_eq!(Item::search("验证码"), Some(Item::InputOTP));
}

fn fixture(cx: &mut TestAppContext) -> (Entity<Preview>, VisualTestContext) {
    cx.update(|cx| {
        ui::init(Theme::new(Style::Clean, Mode::Light), cx);
        cx.set_reduce_motion(true);
    });
    let handle = cx.add_window(|window, cx| {
        let view = cx.new(|cx| Preview::new(window, cx));
        Root::new(view, window, cx)
    });
    let mut cx = VisualTestContext::from_window(handle.into(), cx);
    let view = handle.root(&mut cx).unwrap().read_with(&cx, |root, _| {
        root.view().clone().downcast::<Preview>().unwrap()
    });
    cx.simulate_resize(size(px(WIDTH), px(HEIGHT)));
    cx.run_until_parked();
    (view, cx)
}

#[cfg(debug_assertions)]
fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let bounds = cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("missing {selector}"));
    cx.simulate_click(bounds.center(), Modifiers::default());
    cx.run_until_parked();
}

#[cfg(debug_assertions)]
#[gpui::test]
fn activation_gates_survive_switching_themes(cx: &mut TestAppContext) {
    let (view, mut cx) = fixture(cx);
    click(&mut cx, "触发交互");
    assert_eq!(view.read_with(&cx, |v, _| v.playground.count), 1);
    click(&mut cx, "disabled");
    click(&mut cx, "触发交互");
    click(&mut cx, "hepo");
    assert_eq!(cx.update(|_, cx| Theme::current(cx).style), Style::Hepo);
    click(&mut cx, "disabled");
    click(&mut cx, "loading");
    click(&mut cx, "触发交互");
    assert_eq!(view.read_with(&cx, |v, _| v.playground.count), 1);
    click(&mut cx, "loading");
    click(&mut cx, "重置计数");
    assert_eq!(view.read_with(&cx, |v, _| v.playground.count), 0);
    click(&mut cx, "Switch");
    assert_eq!(view.read_with(&cx, |v, _| v.item), Item::Switch);
}

#[cfg(debug_assertions)]
#[gpui::test]
fn copied_button_matches_local_theme_and_current_props(cx: &mut TestAppContext) {
    let (view, mut cx) = fixture(cx);
    view.update(&mut cx, |view, cx| {
        view.playground.local = Some(Style::HepoInterior);
        cx.notify();
    });
    cx.run_until_parked();
    click(&mut cx, "Outlined");
    click(&mut cx, "大");
    click(&mut cx, "loading");
    click(&mut cx, "copy");
    let code = cx.update(|_, cx| cx.read_from_clipboard().unwrap().text().unwrap());
    assert!(code.contains("Style::HepoInterior"));
    assert!(code.contains("Variant::Outline"));
    assert!(code.contains("Size::Large"));
    assert!(code.contains(".loading(true)"));
    assert_eq!(cx.update(|_, cx| Theme::current(cx).style), Style::Clean);
}

#[cfg(debug_assertions)]
#[gpui::test]
fn apply_custom_colors_and_restore_preset(cx: &mut TestAppContext) {
    let (view, mut cx) = fixture(cx);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("preview.json");
    cx.update(|window, cx| view.update(cx, |v, cx| v.restore(path.clone(), window, cx)));
    click(&mut cx, "palette");
    assert!(cx.update(|window, cx| window.has_active_sheet(cx)));
    click(&mut cx, "松林");
    click(&mut cx, "应用配色");
    assert_eq!(
        cx.update(|_, cx| ui::hex(Theme::current(cx).accent)),
        "#28745B"
    );
    assert!(view.read_with(&cx, |view, _| view.custom.is_some()));
    let saved = std::fs::read(&path).unwrap();
    click(&mut cx, "endfield");
    assert_eq!(
        cx.update(|_, cx| ui::hex(Theme::current(cx).accent)),
        "#FFFA00"
    );
    assert!(view.read_with(&cx, |view, _| view.custom.is_none()));
    std::fs::write(&path, &saved).unwrap();
    cx.update(|window, cx| view.update(cx, |v, cx| v.restore(path.clone(), window, cx)));
    assert_eq!(
        cx.update(|_, cx| ui::hex(Theme::current(cx).accent)),
        "#28745B"
    );
    std::fs::write(&path, "{").unwrap();
    cx.update(|window, cx| view.update(cx, |v, cx| v.restore(path, window, cx)));
    assert_eq!(
        cx.update(|_, cx| ui::hex(Theme::current(cx).accent)),
        "#28745B"
    );
}

#[cfg(debug_assertions)]
#[gpui::test]
fn escape_dismisses_modal(cx: &mut TestAppContext) {
    let (view, mut cx) = fixture(cx);
    view.update(&mut cx, |view, cx| {
        view.select(Item::Modal);
        cx.notify();
    });
    cx.run_until_parked();
    click(&mut cx, "编辑项目");
    assert!(cx.update(|window, cx| window.has_active_dialog(cx)));
    cx.simulate_keystrokes("escape");
    assert!(!cx.update(|window, cx| window.has_active_dialog(cx)));
}

#[gpui::test]
fn autocomplete_accepts_keyboard_selection(cx: &mut TestAppContext) {
    let (view, mut cx) = fixture(cx);
    let input = view.update(&mut cx, |view, cx| {
        view.select(Item::Autocomplete);
        cx.notify();
        view.examples.autocomplete.state.clone()
    });
    cx.run_until_parked();
    cx.update(|window, cx| input.update(cx, |s, cx| s.focus(window, cx)));
    cx.simulate_input("鹤");
    cx.simulate_keystrokes("down enter");
    assert_eq!(input.read_with(&cx, |s, _| s.value()), "鹤坡图录");
}

#[gpui::test]
fn search_and_render_catalog(cx: &mut TestAppContext) {
    let (view, mut cx) = fixture(cx);
    cx.update(|window, cx| {
        let search = view.read(cx).search.clone();
        search.update(cx, |s, cx| s.focus(window, cx));
    });
    cx.simulate_input("TextField");
    cx.simulate_keystrokes("enter");
    assert_eq!(view.read_with(&cx, |v, _| v.item), Item::TextField);
    for style in Style::ALL {
        for mode in [Mode::Light, Mode::Dark] {
            let width = if mode == Mode::Light { WIDTH } else { 800. };
            cx.simulate_resize(size(px(width), px(600.)));
            cx.update(|_, cx| Theme::new(style, mode).apply(cx));
            for &item in Item::ALL {
                cx.update(|window, cx| {
                    view.update(cx, |view, cx| {
                        view.select(item);
                        cx.notify();
                    });
                    window.draw(cx).clear(cx);
                    let theme = Theme::current(cx);
                    assert_eq!((theme.style, theme.mode), (style, mode));
                    assert_eq!(ui::native::Theme::global(cx).primary, theme.accent);
                });
            }
        }
    }
}

#[gpui::test]
fn date_field_checks_the_gregorian_calendar(cx: &mut TestAppContext) {
    let (_, mut cx) = fixture(cx);
    cx.update(|window, cx| {
        let field = ui::DateField::new(window, cx);
        for (text, valid) in [
            ("2024-02-29", true),
            ("2025-02-29", false),
            ("2026-13-01", false),
        ] {
            field.state.update(cx, |state, cx| {
                state.set_value(text, window, cx);
            });
            assert_eq!(field.value(cx).is_some(), valid);
        }
    });
}
