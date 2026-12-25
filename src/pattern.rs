use gpui::{Div, Hsla, ParentElement, Styled, div, px, svg};

/// Optional traced bands from UI Kits. Add a band to a surface, not to every control.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Pattern {
    Hui,
    Yunlei,
    Lei,
}

impl Pattern {
    pub fn band(self, color: Hsla, height: f32, repeats: usize) -> Div {
        let (svg_data, ratio): (&[u8], f32) = match self {
            Self::Hui => (include_bytes!("patterns/hui.svg"), 120. / 104.),
            Self::Yunlei => (include_bytes!("patterns/yunlei.svg"), 948. / 196.),
            Self::Lei => (include_bytes!("patterns/lei.svg"), 219. / 188.),
        };
        div()
            .flex()
            .h(px(height))
            .overflow_hidden()
            .children((0..repeats).map(|_| {
                svg()
                    .data(svg_data)
                    .text_color(color)
                    .flex_shrink_0()
                    .w(px(height * ratio))
                    .h(px(height))
            }))
    }
}
