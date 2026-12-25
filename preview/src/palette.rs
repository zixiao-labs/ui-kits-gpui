use super::{I, Preview, control};
use gpui::{prelude::*, *};
use ui::{
    Button, ColorPicker, ColorPickerState, Mode, Slider, SliderState, Style, Theme, Variant,
    WindowExt, column, hex, row,
};

const PRESETS: [(&str, u32, u32); 9] = [
    ("紫霄", 0x8b5cf6, 0xfcd34d),
    ("松林", 0x28745b, 0xe8b86d),
    ("海岸", 0x3269b1, 0xedb9a2),
    ("朱砂", 0xb84842, 0xe1bb67),
    ("鹤坡", 0x3f5662, 0xc4a787),
    ("鹤坡·室内", 0x82503d, 0xd8bd88),
    ("青岛蓬仙", 0x47b79c, 0x8f1d22),
    ("霓衣云君", 0xf3a694, 0x2e59a7),
    ("丹炉飞龙", 0xe94829, 0x5aa4ae),
];

#[derive(Clone, Copy)]
pub struct Custom {
    pub primary: Hsla,
    pub secondary: Hsla,
    pub radius: u8,
}

impl Custom {
    pub fn resolve(self, style: Style, mode: Mode) -> Theme {
        Theme::new(style, mode).custom(self.primary, self.secondary, self.radius)
    }

    pub fn code(self) -> String {
        let literal = |c| hex(c).replace('#', "0x");
        format!(
            ".custom(rgb({}).into(), rgb({}).into(), {})",
            literal(self.primary),
            literal(self.secondary),
            self.radius
        )
    }
}

/// Draft state belongs to the sheet; closing it without applying discards edits.
pub struct Palette {
    owner: WeakEntity<Preview>,
    primary: Entity<ColorPickerState>,
    secondary: Entity<ColorPickerState>,
    radius: Entity<SliderState>,
}

impl Palette {
    pub fn open(window: &mut Window, cx: &mut Context<Preview>) {
        let t = Theme::current(cx);
        let owner = cx.weak_entity();
        let editor = cx.new(|cx: &mut Context<Self>| {
            let primary = cx.new(|cx| ColorPickerState::new(window, cx).default_value(t.accent));
            let secondary =
                cx.new(|cx| ColorPickerState::new(window, cx).default_value(t.secondary));
            let radius = cx.new(|_| SliderState::new().max(32.).default_value(t.radius));
            cx.observe(&primary, |_, _, cx| cx.notify()).detach();
            cx.observe(&secondary, |_, _, cx| cx.notify()).detach();
            cx.observe(&radius, |_, _, cx| cx.notify()).detach();
            Self {
                owner,
                primary,
                secondary,
                radius,
            }
        });
        window.open_sheet(cx, move |sheet, _, _| {
            sheet.title("主题设置").size(px(390.)).child(editor.clone())
        });
    }

    fn commit(&self, custom: Option<Custom>, window: &mut Window, cx: &mut Context<Self>) {
        let _ = self.owner.update(cx, |view, cx| {
            view.custom = custom;
            let theme = Theme::current(cx);
            view.apply_theme(theme.style, theme.mode, cx);
            view.remember(cx);
            cx.notify();
        });
        window.close_sheet(cx);
    }
}

impl Render for Palette {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = Theme::current(cx);
        let draft = Custom {
            primary: self.primary.read(cx).displayed_color().unwrap_or(t.accent),
            secondary: self
                .secondary
                .read(cx)
                .displayed_color()
                .unwrap_or(t.secondary),
            radius: self.radius.read(cx).value().start() as u8,
        };
        let preview = draft.resolve(t.style, t.mode);
        let mut presets = column().gap_2();
        for row_data in PRESETS.chunks(3) {
            presets =
                presets.child(row().gap_2().children(row_data.iter().map(|&(name, a, b)| {
                    control(name, name, t)
                        .debug_selector(|| name.into())
                        .flex_1()
                        .flex_col()
                        .py_2()
                        .text_size(px(12.))
                        .child(
                            row()
                                .child(div().w(px(16.)).h(px(32.)).rounded_l_full().bg(rgb(a)))
                                .child(div().w(px(16.)).h(px(32.)).rounded_r_full().bg(rgb(b))),
                        )
                        .child(name)
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.primary
                                .update(cx, |s, cx| s.set_value(rgb(a), window, cx));
                            this.secondary
                                .update(cx, |s, cx| s.set_value(rgb(b), window, cx));
                        }))
                })));
        }
        column()
            .w_full()
            .gap_4()
            .child(presets)
            .child(
                row()
                    .justify_between()
                    .child("主色")
                    .child(ColorPicker::new(&self.primary).label(hex(draft.primary))),
            )
            .child(
                row()
                    .justify_between()
                    .child("辅助色")
                    .child(ColorPicker::new(&self.secondary).label(hex(draft.secondary))),
            )
            .child(
                row()
                    .justify_between()
                    .child("圆角")
                    .child(format!("{} px", draft.radius)),
            )
            .child(Slider::new(&self.radius).accessibility_label("圆角"))
            .child(
                preview
                    .card()
                    .p_4()
                    .gap_3()
                    .child(preview.heading("预览配色", 20.))
                    .child(
                        row().gap_2().children(
                            [
                                preview.accent,
                                preview.tonal,
                                preview.ink,
                                preview.text,
                                preview.surface,
                            ]
                            .map(|v| preview.swatch(v, 32.)),
                        ),
                    ),
            )
            .child(
                row()
                    .gap_2()
                    .child(
                        Button::new("apply-theme", "应用配色")
                            .icon(I::Check)
                            .theme(preview)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.commit(Some(draft), window, cx)
                            })),
                    )
                    .child(
                        Button::new("reset-theme", "恢复默认")
                            .variant(Variant::Ghost)
                            .on_click(
                                cx.listener(|this, _, window, cx| this.commit(None, window, cx)),
                            ),
                    ),
            )
    }
}
