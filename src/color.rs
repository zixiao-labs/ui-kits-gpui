use gpui::{prelude::*, *};
use material_colors::{color::Rgb, hct::Hct, palette::TonalPalette};
use std::{cell::Cell, rc::Rc};

pub fn hex(color: Hsla) -> String {
    format!("#{:06X}", to_rgb(color).as_u32())
}

fn to_rgb(color: Hsla) -> Rgb {
    // The blanket Rgba -> u32 conversion truncates floating point round-off.
    let c = color.to_rgb();
    let byte = |x: f32| (x * 255.).round() as u8;
    Rgb::new(byte(c.r), byte(c.g), byte(c.b))
}

impl crate::Theme {
    /// Derive neutral, support and readable ink tones from two opaque sRGB
    /// fills using UI Kits' HCT palette. Keep the original fonts and stroke.
    pub fn custom(mut self, primary: Hsla, secondary: Hsla, radius: u8) -> Self {
        let seed = Hct::new(to_rgb(primary));
        let neutral = TonalPalette::of(seed.get_hue(), 6.);
        let variant = TonalPalette::of(seed.get_hue(), 10.);
        let accent = TonalPalette::from_hct(seed);
        let support = TonalPalette::from_hct(Hct::new(to_rgb(secondary)));
        let dark = self.mode == crate::Mode::Dark;
        let tone = |palette: &TonalPalette, day, night| -> Hsla {
            rgb(palette.tone(if dark { night } else { day }).as_u32()).into()
        };
        // Equal WCAG contrast against white and black occurs at Y = sqrt(.0525) - .05.
        let dark_text = seed.get_tone() > 116. * (0.0525_f64.sqrt() - 0.05).cbrt() - 16.;
        self.accent = rgb(to_rgb(primary).as_u32()).into();
        self.secondary = rgb(to_rgb(secondary).as_u32()).into();
        self.on_accent = if dark_text { black() } else { white() };
        let hover = (seed.get_tone() + if dark_text { 5. } else { -5. }).clamp(0., 100.);
        self.hover = rgb(Rgb::from(accent.get_hct(hover)).as_u32()).into();
        self.ink = tone(&accent, 35, 80);
        self.indicator = self.ink;
        self.focus = tone(&accent, 40, 80);
        self.tonal = tone(&support, 90, 80);
        self.on_tonal = tone(&support, 10, 10);
        self.surface = tone(&neutral, 98, 6);
        self.subtle = tone(&neutral, 94, 17);
        self.raised = tone(&neutral, 100, 12);
        self.text = tone(&neutral, 10, 90);
        self.muted = tone(&variant, 35, 80);
        self.border = tone(&variant, 82, 30);
        self.control_border = tone(&variant, 45, 65);
        self.radius = radius.min(32) as f32;
        self.radius_sm = (self.radius - 4.).max(4.);
        self.radius_lg = self.radius + 4.;
        self.button_radius = self.radius;
        self
    }
}

type Change = Rc<dyn Fn(Hsla, &mut Window, &mut App)>;

/// Controlled HSL saturation/lightness plane, with a fixed hue and alpha.
/// Arrow keys change one percent at a time (Shift: ten percent).
#[derive(IntoElement)]
pub struct ColorArea {
    id: ElementId,
    value: Hsla,
    change: Change,
}

impl ColorArea {
    pub fn new(
        id: impl Into<ElementId>,
        value: Hsla,
        change: impl Fn(Hsla, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            value,
            change: Rc::new(change),
        }
    }
}

fn at_point(mut color: Hsla, bounds: Bounds<Pixels>, point: Point<Pixels>) -> Hsla {
    color.s = ((point.x - bounds.origin.x) / bounds.size.width).clamp(0., 1.);
    color.l = (1. - (point.y - bounds.origin.y) / bounds.size.height).clamp(0., 1.);
    color
}

impl RenderOnce for ColorArea {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let color = self.value;
        let bounds = Rc::new(Cell::new(Bounds::default()));
        let layout = bounds.clone();
        let change = self.change.clone();
        let update = Rc::new(move |point, window: &mut Window, cx: &mut App| {
            change(at_point(color, bounds.get(), point), window, cx);
        });
        let drag = update.clone();
        div()
            .id(self.id)
            .relative()
            .w_full()
            .h(px(176.))
            .focusable()
            .tab_index(0)
            .role(Role::Slider)
            .aria_label("饱和度与亮度")
            .aria_value(hex(color))
            .focus_visible(|s| {
                s.shadow(vec![
                    BoxShadow::new(px(0.), px(0.), color).spread_radius(px(2.)),
                ])
            })
            .on_mouse_down(MouseButton::Left, move |ev, window, cx| {
                update(ev.position, window, cx)
            })
            .on_mouse_move(move |ev, window, cx| {
                if ev.pressed_button == Some(MouseButton::Left) {
                    drag(ev.position, window, cx);
                }
            })
            .on_key_down(move |ev, window, cx| {
                let mut value = color;
                let step = if ev.keystroke.modifiers.shift {
                    0.1
                } else {
                    0.01
                };
                match ev.keystroke.key.as_str() {
                    "left" => value.s -= step,
                    "right" => value.s += step,
                    "up" => value.l += step,
                    "down" => value.l -= step,
                    _ => return,
                }
                value.s = value.s.clamp(0., 1.);
                value.l = value.l.clamp(0., 1.);
                (self.change)(value, window, cx);
                cx.stop_propagation();
            })
            .child(
                canvas(
                    |_, _, _| (),
                    move |b, _, window, _| {
                        layout.set(b);
                        // HSL is linear in saturation along each horizontal scanline.
                        let lines = f32::from(b.size.height).ceil() as usize;
                        for y in 0..lines {
                            let l = 1. - y as f32 / lines as f32;
                            let line = Bounds::new(
                                b.origin + point(px(0.), px(y as f32)),
                                size(b.size.width, px(1.)),
                            );
                            window.paint_quad(fill(
                                line,
                                linear_gradient(
                                    90.,
                                    linear_color_stop(hsla(color.h, 0., l, 1.), 0.),
                                    linear_color_stop(hsla(color.h, 1., l, 1.), 1.),
                                ),
                            ));
                        }
                    },
                )
                .size_full(),
            )
            .child(
                div()
                    .absolute()
                    .left(relative(color.s))
                    .top(relative(1. - color.l))
                    .ml(px(-7.))
                    .mt(px(-7.))
                    .size(px(14.))
                    .rounded_full()
                    .border_2()
                    .border_color(white())
                    .shadow_sm()
                    .bg(color),
            )
    }
}
