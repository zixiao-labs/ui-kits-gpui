use super::*;
use gpui::Hsla;

fn luminance(color: Hsla) -> f32 {
    let c = color.to_rgb();
    let linear = |n: f32| {
        if n <= 0.04045 {
            n / 12.92
        } else {
            ((n + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(c.r) + 0.7152 * linear(c.g) + 0.0722 * linear(c.b)
}

#[test]
fn theme_pairs_preserve_contrast() {
    for style in Style::ALL {
        for mode in [Mode::Light, Mode::Dark] {
            let t = Theme::new(style, mode);
            for (fg, bg) in [
                (t.text, t.surface),
                (t.text, t.raised),
                (t.ink, t.surface),
                (t.on_accent, t.accent),
                (t.on_accent, t.hover),
                (t.on_tonal, t.tonal),
            ] {
                let (a, b) = (luminance(fg), luminance(bg));
                let ratio = (a.max(b) + 0.05) / (a.min(b) + 0.05);
                assert!(
                    ratio >= 4.5,
                    "{style:?} {mode:?}: {} / {} = {ratio}",
                    hex(fg),
                    hex(bg)
                );
            }
        }
    }
}

#[test]
fn style_keys_colors_and_geometry_match_the_adapters() {
    let expected = [
        ("clean", "#8B5CF6", "#8B5CF6", 999.),
        ("endfield", "#FFFA00", "#FFFA00", 0.),
        ("hepo", "#3F5662", "#B8CCCF", 4.),
        ("hepo-interior", "#82503D", "#E6B993", 4.),
        ("minimal", "#25563F", "#A7D8B8", 6.),
        ("soft", "#71509A", "#D6B7F4", 999.),
        ("brutalist", "#E5F36A", "#E5F36A", 0.),
    ];
    for (style, (id, light, dark, radius)) in Style::ALL.into_iter().zip(expected) {
        assert_eq!(style.id(), id);
        for (mode, accent) in [(Mode::Light, light), (Mode::Dark, dark)] {
            let t = Theme::new(style, mode);
            assert_eq!(hex(t.accent), accent);
            assert_eq!(t.button_radius, radius);
            assert_eq!(
                t.shadow().is_some(),
                matches!(style, Style::Soft | Style::Brutalist)
            );
            assert_eq!(
                t.font != t.display_font,
                matches!(style, Style::Hepo | Style::HepoInterior)
            );
        }
    }
}

#[test]
fn sort_changes_direction_only_on_same_column() {
    let sort = Sort::default().toggle(0);
    assert!(sort.descending);
    assert_eq!(
        sort.toggle(1),
        Sort {
            column: 1,
            descending: false
        }
    );
}

#[test]
fn custom_palette_uses_the_seed_only_for_fills() {
    for mode in [Mode::Light, Mode::Dark] {
        let t = Theme::new(Style::Endfield, mode);
        let custom = t.custom(t.accent, t.secondary, 80);
        assert_eq!(custom.radius, 32.);
        assert_eq!(hex(custom.on_accent), "#000000");
        assert_eq!(hex(custom.accent), "#FFFA00");
        assert_ne!(custom.ink, custom.accent);
        assert_eq!(custom.indicator, custom.ink);
        assert_eq!(t.radius, 2.);
    }
}
