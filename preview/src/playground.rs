use super::{I, Item, Preview, control, copy, description};
use gpui::{prelude::*, *};
use ui::{Button, Size, Style, Theme, Variant, column, icon, row};

#[derive(Default)]
pub struct Playground {
    pub local: Option<Style>,
    variant: Variant,
    size: Size,
    loading: bool,
    disabled: bool,
    with_icon: bool,
    pub(super) count: usize,
}

impl Playground {
    pub fn example(
        &self,
        t: Theme,
        custom: Option<super::palette::Custom>,
        cx: &mut Context<Preview>,
    ) -> (AnyElement, String, String) {
        let colors = custom
            .map(|c| format!("\n    {}", c.code()))
            .unwrap_or_default();
        let mut source = format!(
            "let theme = Theme::new(Style::{:?}, Mode::{:?}){colors};\nButton::new(\"action\", \"触发交互\")\n    .theme(theme)\n    .variant(Variant::{:?})\n    .size(Size::{:?})",
            t.style, t.mode, self.variant, self.size
        );
        if self.loading {
            source.push_str("\n    .loading(true)");
        }
        if self.disabled {
            source.push_str("\n    .disabled(true)");
        }
        if self.with_icon {
            source.push_str("\n    .icon(IconName::Plus)");
        }
        let mut button = Button::new("action", "触发交互")
            .theme(t)
            .variant(self.variant)
            .size(self.size)
            .loading(self.loading)
            .disabled(self.disabled)
            .on_click(cx.listener(|this, _, _, cx| {
                this.playground.count += 1;
                cx.notify();
            }));
        if self.with_icon {
            button = button.icon(I::Plus);
        }
        let body = column()
            .items_center()
            .when(t.style == Style::Endfield, |el| el.items_start())
            .gap(px(20.))
            .child(t.heading(description(t.style), 22.))
            .child(
                row().gap(px(4.)).child(button).child(
                    Button::new("reset-count", "重置计数")
                        .theme(t)
                        .size(self.size)
                        .variant(Variant::Ghost)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.playground.count = 0;
                            cx.notify();
                        })),
                ),
            )
            .child(
                div()
                    .text_color(t.muted)
                    .text_size(px(13.))
                    .child(format!("已触发 {} 次交互", self.count)),
            );
        let scale = match self.size {
            Size::Small => "sm",
            Size::Medium => "md",
            Size::Large => "lg",
        };
        (
            body.into_any_element(),
            format!("{:?} / {scale}", self.variant).to_lowercase(),
            source,
        )
    }

    pub fn settings(&self, item: Item, t: Theme, cx: &Context<Preview>) -> Div {
        let mut panel = t
            .card()
            .p(px(20.))
            .gap(px(15.))
            .flex_shrink_0()
            .text_size(px(13.));
        if item != Item::Button {
            panel = panel.child(
                row()
                    .gap(px(8.))
                    .child(icon(I::Palette, 16.))
                    .child(t.heading("主题色板", 15.)),
            );
            for (label, color) in [
                ("主色", t.accent),
                ("辅助色", t.secondary),
                ("强调文字", t.ink),
                ("正文", t.text),
                ("背景", t.surface),
                ("次级表面", t.subtle),
                ("边界", t.border),
            ] {
                let hex = ui::hex(color);
                panel = panel.child(
                    control(label, label, t)
                        .h(px(30.))
                        .child(t.swatch(color, 21.))
                        .child(label)
                        .child(div().flex_1())
                        .child(div().text_color(t.muted).child(hex.clone()))
                        .on_click(move |_, window, cx| copy(hex.clone(), window, cx)),
                );
            }
            return panel;
        }
        let choice = |id: &'static str, label: &'static str, selected: bool| {
            control(id, label, t)
                .debug_selector(|| label.to_string())
                .flex_1()
                .h(px(33.))
                .border_1()
                .border_color(t.border)
                .aria_selected(selected)
                .child(label)
                .when(selected, |el| {
                    el.bg(t.ink.opacity(0.09))
                        .text_color(t.ink)
                        .font_weight(FontWeight::SEMIBOLD)
                        .border_color(t.ink)
                })
        };
        let mut variants = column()
            .gap(px(6.))
            .child(div().text_color(t.muted).child("变体"));
        for pair in [
            [(Variant::Solid, "Filled"), (Variant::Tonal, "Tonal")],
            [(Variant::Outline, "Outlined"), (Variant::Ghost, "Text")],
        ] {
            variants = variants.child(row().gap(px(6.)).children(pair.map(|(variant, label)| {
                choice(label, label, self.variant == variant).on_click(cx.listener(
                    move |this, _, _, cx| {
                        this.playground.variant = variant;
                        cx.notify();
                    },
                ))
            })));
        }
        let sizes = row().gap(px(6.)).children(
            [
                (Size::Small, "小"),
                (Size::Medium, "中"),
                (Size::Large, "大"),
            ]
            .map(|(size, label)| {
                choice(label, label, self.size == size).on_click(cx.listener(
                    move |this, _, _, cx| {
                        this.playground.size = size;
                        cx.notify();
                    },
                ))
            }),
        );
        panel
            .child(
                row()
                    .gap(px(8.))
                    .child(icon(I::SlidersHorizontal, 16.))
                    .child(t.heading("组件配置", 15.))
                    .child(div().flex_1())
                    .child(
                        control("reset", "重置配置", t)
                            .size(px(26.))
                            .text_color(t.muted)
                            .child(icon(I::RotateCcw, 15.))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.playground = Self::default();
                                this.remember(cx);
                                cx.notify();
                            })),
                    ),
            )
            .child(variants)
            .child(
                column()
                    .gap(px(6.))
                    .child(div().text_color(t.muted).child("尺寸"))
                    .child(sizes),
            )
            .child(t.separator())
            .child(
                column()
                    .child(
                        t.switch("loading", "加载状态", self.loading)
                            .debug_selector(|| "loading".into())
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.playground.loading ^= true;
                                cx.notify();
                            })),
                    )
                    .child(
                        t.switch("disabled", "禁用状态", self.disabled)
                            .debug_selector(|| "disabled".into())
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.playground.disabled ^= true;
                                cx.notify();
                            })),
                    )
                    .child(
                        t.switch("icon", "显示图标", self.with_icon)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.playground.with_icon ^= true;
                                cx.notify();
                            })),
                    ),
            )
    }
}
