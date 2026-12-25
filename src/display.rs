use crate::{IconName, Style, Theme};
use gpui::{prelude::*, *};

pub fn row() -> Div {
    div().flex().flex_row().items_center()
}

pub fn column() -> Div {
    div().flex().flex_col()
}

pub fn icon(name: IconName, size: f32) -> crate::native::Icon {
    crate::native::Icon::new(name).size(px(size))
}

impl Theme {
    pub fn surface(self) -> Div {
        column()
            .bg(self.surface)
            .text_color(self.text)
            .font_family(self.font)
    }

    pub fn card(self) -> Div {
        self.surface()
            .bg(self.raised)
            .border(px(self.stroke))
            .border_color(self.border)
            .rounded(px(self.radius_lg))
            .when_some(self.shadow(), |el, s| el.shadow(vec![s]))
    }

    pub fn heading(self, label: impl Into<SharedString>, size: f32) -> Div {
        div()
            .font_family(self.display_font)
            .font_weight(FontWeight::SEMIBOLD)
            .text_size(px(size))
            .text_color(self.text)
            .child(label.into())
    }

    pub fn separator(self) -> Div {
        div().w_full().h(px(1.)).flex_shrink_0().bg(self.border)
    }

    pub fn scroll_shadow(self, id: impl Into<ElementId>, height: f32) -> Stateful<Div> {
        column()
            .id(id)
            .h(px(height))
            .p(px(12.))
            .focusable()
            .tab_index(0)
            .overflow_y_scroll()
            .rounded(px(self.radius))
            .bg(self.raised)
            .shadow(vec![
                BoxShadow::new(px(0.), px(-4.), self.text.opacity(0.12))
                    .blur_radius(px(10.))
                    .inset(),
            ])
            .focus_visible(|s| s.border_1().border_color(self.focus))
    }

    pub fn badge(self, content: impl IntoElement) -> Div {
        row()
            .gap(px(6.))
            .px(px(9.))
            .h(px(24.))
            .text_size(px(12.))
            .rounded(px(self.button_radius))
            .bg(self.tonal)
            .text_color(self.on_tonal)
            .font_weight(FontWeight::MEDIUM)
            .child(content)
    }

    pub fn kbd(self, key: impl Into<SharedString>) -> Div {
        row()
            .px(px(7.))
            .h(px(24.))
            .text_size(px(12.))
            .rounded(px(self.radius_sm))
            .border_1()
            .border_b_2()
            .border_color(self.border)
            .bg(self.raised)
            .child(key.into())
    }

    pub fn swatch(self, color: Hsla, size: f32) -> Div {
        div()
            .size(px(size))
            .rounded(px(self.radius_sm))
            .bg(color)
            .border_1()
            .border_color(self.text.opacity(0.18))
    }

    pub fn meter(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        value: f32,
    ) -> Stateful<Div> {
        let value = value.clamp(0., 100.);
        div()
            .id(id)
            .role(Role::Meter)
            .aria_label(label)
            .aria_numeric_value(value as f64)
            .aria_min_numeric_value(0.)
            .aria_max_numeric_value(100.)
            .w_full()
            .h(px(10.))
            .rounded(px(self.radius_sm))
            .bg(self.subtle)
            .child(
                div()
                    .w(relative(value / 100.))
                    .h_full()
                    .rounded(px(self.radius_sm))
                    .bg(self.indicator),
            )
    }

    pub fn chip(self, id: impl Into<ElementId>, label: impl Into<SharedString>) -> Stateful<Div> {
        let label = label.into();
        row()
            .id(id)
            .role(Role::Button)
            .aria_label(format!("移除 {label}"))
            .focusable()
            .tab_index(0)
            .cursor_pointer()
            .gap(px(7.))
            .px(px(10.))
            .h(px(32.))
            .rounded(px(self.radius_sm))
            .bg(self.subtle)
            .text_color(self.text)
            .hover(|s| s.bg(self.ink.opacity(0.14)))
            .focus_visible(|s| s.bg(self.tonal).text_color(self.on_tonal))
            .child(label)
            .child(icon(IconName::X, 14.))
    }

    /// A keyboard-reachable icon action with an explicit accessibility label.
    pub fn icon_button(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        name: IconName,
    ) -> Stateful<Div> {
        row()
            .id(id)
            .focusable()
            .tab_index(0)
            .role(Role::Button)
            .aria_label(label)
            .size(px(36.))
            .rounded(px(self.radius_sm))
            .justify_center()
            .cursor_pointer()
            .text_color(self.text)
            .hover(|s| s.bg(self.subtle))
            .focus_visible(|s| s.bg(self.tonal).text_color(self.on_tonal))
            .child(icon(name, 17.))
    }

    /// A full-row switch with a visible label and keyboard activation.
    pub fn switch(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        checked: bool,
    ) -> Stateful<Div> {
        let label = label.into();
        let radius = match self.style {
            Style::Clean | Style::Minimal | Style::Soft => 999.,
            _ => self.radius,
        };
        row()
            .id(id)
            .focusable()
            .tab_index(0)
            .cursor_pointer()
            .role(Role::Switch)
            .aria_label(label.clone())
            .aria_toggled(if checked {
                Toggled::True
            } else {
                Toggled::False
            })
            .justify_between()
            .gap(px(16.))
            .h(px(40.))
            .focus_visible(|s| s.bg(self.subtle))
            .child(label)
            .child(
                row()
                    .w(px(36.))
                    .h(px(22.))
                    .px(px(3.))
                    .rounded(px(radius))
                    .border_1()
                    .border_color(if checked {
                        self.indicator
                    } else {
                        self.control_border
                    })
                    .bg(if checked { self.accent } else { self.subtle })
                    .when(checked, |el| el.justify_end())
                    .child(div().size(px(14.)).rounded(px(radius)).bg(if checked {
                        self.on_accent
                    } else {
                        self.muted
                    })),
            )
    }
}
