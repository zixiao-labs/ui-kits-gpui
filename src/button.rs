use crate::{IconName, Style, Theme, icon, native::spinner::Spinner, row};
use gpui::{prelude::*, *};
use gpui_base::A11yDisabledExt as _;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Variant {
    #[default]
    Solid,
    Tonal,
    Outline,
    Ghost,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Size {
    Small,
    #[default]
    Medium,
    Large,
}

type Click = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A controlled action. Loading replaces the icon and blocks activation just like disabled.
#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: SharedString,
    variant: Variant,
    size: Size,
    disabled: bool,
    loading: bool,
    icon: Option<IconName>,
    on_click: Option<Click>,
    theme: Option<Theme>,
    selected: Option<bool>,
}

impl Button {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            variant: Variant::Solid,
            size: Size::Medium,
            disabled: false,
            loading: false,
            icon: None,
            on_click: None,
            theme: None,
            selected: None,
        }
    }

    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    pub fn icon(mut self, name: IconName) -> Self {
        self.icon = Some(name);
        self
    }

    pub fn theme(mut self, theme: Theme) -> Self {
        self.theme = Some(theme);
        self
    }

    /// Turn this action into a toggle button. The caller owns the selected state.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = Some(selected);
        self.variant = if selected {
            Variant::Tonal
        } else {
            Variant::Outline
        };
        self
    }

    pub fn on_click(
        mut self,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(click));
        self
    }
}

impl RenderOnce for Button {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = self.theme.unwrap_or_else(|| Theme::current(cx));
        let clear = transparent_black();
        let (bg, fg, border, hover) = match self.variant {
            Variant::Solid => {
                let border = match t.style {
                    Style::Endfield => t.on_accent,
                    Style::Brutalist => t.border,
                    _ => clear,
                };
                (t.accent, t.on_accent, border, t.hover)
            }
            Variant::Tonal => (
                t.tonal,
                t.on_tonal,
                clear,
                t.tonal.blend(t.on_tonal.opacity(0.08)),
            ),
            Variant::Outline => (clear, t.text, t.control_border, t.subtle),
            Variant::Ghost => (clear, t.text, clear, t.subtle),
        };
        let tall = matches!(t.style, Style::Clean | Style::Endfield);
        let (height, padding, font) = match self.size {
            Size::Small => (44., 14., 13.),
            Size::Medium => (
                if tall { 48. } else { 44. },
                if matches!(t.style, Style::Minimal | Style::Soft | Style::Brutalist) {
                    22.
                } else {
                    24.
                },
                14.,
            ),
            Size::Large => (if tall { 56. } else { 52. }, 28., 16.),
        };
        let enabled = !self.disabled && !self.loading;
        row()
            .id(self.id)
            .debug_selector(|| self.label.to_string())
            .role(Role::Button)
            .aria_label(self.label.clone())
            .when_some(self.selected, |el, selected| {
                el.aria_toggled(if selected {
                    Toggled::True
                } else {
                    Toggled::False
                })
            })
            .justify_center()
            .flex_shrink_0()
            .h(px(height))
            .px(px(padding))
            .gap(px(8.))
            .font_family(t.font)
            .font_weight(FontWeight::SEMIBOLD)
            .text_size(px(font))
            .text_color(fg)
            .bg(bg)
            .border(px(t.stroke))
            .border_color(border)
            .rounded(px(t.button_radius))
            .when(enabled, |el| {
                el.focusable()
                    .tab_index(0)
                    .cursor_pointer()
                    .when(self.variant == Variant::Solid, |el| {
                        el.when_some(t.shadow(), |el, shadow| el.shadow(vec![shadow]))
                    })
                    .hover(|s| s.bg(hover))
                    .active(|s| s.bg(hover.blend(fg.opacity(0.1))).shadow_none())
                    .focus_visible(|s| {
                        s.shadow(vec![
                            BoxShadow::new(px(0.), px(0.), t.focus).spread_radius(px(3.)),
                        ])
                    })
                    .when_some(self.on_click, |el, click| el.on_click(click))
            })
            .when(!enabled, |el| {
                el.opacity(if self.loading { 0.7 } else { 0.45 })
                    .cursor_not_allowed()
            })
            .when(self.loading, |el| el.child(Spinner::new().color(fg)))
            .when(!self.loading, |el| {
                el.when_some(self.icon, |el, name| el.child(icon(name, font + 2.)))
            })
            .child(self.label)
            .a11y_disabled(!enabled)
    }
}
