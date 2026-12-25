use gpui::{App, BoxShadow, Global, Hsla, WindowAppearance, px, rgb};
use gpui_component::{Theme as NativeTheme, ThemeMode};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Style {
    #[default]
    Clean,
    Endfield,
    Hepo,
    HepoInterior,
    Minimal,
    Soft,
    Brutalist,
}

impl Style {
    pub const ALL: [Self; 7] = [
        Self::Clean,
        Self::Endfield,
        Self::Hepo,
        Self::HepoInterior,
        Self::Minimal,
        Self::Soft,
        Self::Brutalist,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::Clean => "clean",
            Self::Endfield => "endfield",
            Self::Hepo => "hepo",
            Self::HepoInterior => "hepo-interior",
            Self::Minimal => "minimal",
            Self::Soft => "soft",
            Self::Brutalist => "brutalist",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Clean => "Clean",
            Self::Endfield => "Endfield",
            Self::Hepo => "鹤坡",
            Self::HepoInterior => "鹤坡·室内",
            Self::Minimal => "Minimal",
            Self::Soft => "Soft",
            Self::Brutalist => "Brutalist",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Mode {
    #[default]
    Light,
    Dark,
}

impl From<WindowAppearance> for Mode {
    fn from(appearance: WindowAppearance) -> Self {
        match appearance {
            WindowAppearance::Dark | WindowAppearance::VibrantDark => Self::Dark,
            _ => Self::Light,
        }
    }
}

/// A complete style scope. Copy it to customize a subtree without changing the app.
/// `accent` is a fill; use `ink` for text and `indicator` for fine marks.
#[derive(Clone, Copy, Debug)]
pub struct Theme {
    pub style: Style,
    pub mode: Mode,
    pub surface: Hsla,
    pub subtle: Hsla,
    pub raised: Hsla,
    pub text: Hsla,
    pub muted: Hsla,
    pub border: Hsla,
    pub control_border: Hsla,
    pub accent: Hsla,
    pub hover: Hsla,
    pub on_accent: Hsla,
    pub ink: Hsla,
    pub secondary: Hsla,
    pub tonal: Hsla,
    pub on_tonal: Hsla,
    pub focus: Hsla,
    pub indicator: Hsla,
    pub error: Hsla,
    pub radius_sm: f32,
    pub radius: f32,
    pub radius_lg: f32,
    pub button_radius: f32,
    pub stroke: f32,
    pub font: &'static str,
    pub display_font: &'static str,
}

impl Global for Theme {}

fn color(hex: u32) -> Hsla {
    rgb(hex).into()
}

const MONO: &str = if cfg!(target_os = "macos") {
    "Menlo"
} else if cfg!(target_os = "windows") {
    "Consolas"
} else {
    "DejaVu Sans Mono"
};
const SONG: &str = if cfg!(target_os = "macos") {
    "Songti SC"
} else if cfg!(target_os = "windows") {
    "SimSun"
} else {
    "Noto Serif CJK SC"
};

impl Theme {
    pub fn new(style: Style, mode: Mode) -> Self {
        use Style::*;
        let dark = mode == Mode::Dark;
        let pair = |light, night| color(if dark { night } else { light });
        let (radius_sm, radius, radius_lg, button_radius) = match style {
            Clean => (8., 12., 16., 999.),
            Endfield => (2., 2., 2., 0.),
            Hepo | HepoInterior => (2., 4., 8., 4.),
            Minimal => (4., 6., 8., 6.),
            Soft => (10., 16., 20., 999.),
            Brutalist => (0., 0., 0., 0.),
        };
        let font = match style {
            Brutalist => MONO,
            Minimal | Soft if cfg!(target_os = "macos") => "Avenir Next",
            _ => ".SystemUIFont",
        };
        let base = Self {
            style,
            mode,
            radius_sm,
            radius,
            radius_lg,
            button_radius,
            font,
            display_font: if matches!(style, Hepo | HepoInterior) {
                SONG
            } else {
                font
            },
            stroke: if style == Brutalist { 2. } else { 1. },
            surface: pair(0xffffff, 0x1a211d),
            subtle: pair(0xf5f5f3, 0x242e27),
            raised: pair(0xffffff, 0x1a211d),
            text: pair(0x232725, 0xedf2ed),
            muted: pair(0x69716b, 0xa5b5a8),
            border: pair(0xd9ded9, 0x48564b),
            control_border: pair(0x7b877e, 0x82998a),
            accent: pair(0x25563f, 0xa7d8b8),
            hover: pair(0x19452f, 0xc0e9cd),
            on_accent: pair(0xffffff, 0x193124),
            ink: pair(0x25563f, 0xa7d8b8),
            secondary: pair(0xf5f5f3, 0x242e27),
            tonal: pair(0xe3ede5, 0x304b3c),
            on_tonal: pair(0x193124, 0xd9f2e1),
            focus: pair(0x2c7552, 0xb6e8c8),
            indicator: pair(0x25563f, 0xa7d8b8),
            error: pair(0xba1a1a, 0xffb4ab),
        };
        match style {
            Minimal => base,
            Clean => Self {
                surface: pair(0xfef7ff, 0x141218),
                subtle: pair(0xf2ecf4, 0x2b292f),
                raised: pair(0xffffff, 0x211f24),
                text: pair(0x1d1b20, 0xe6e0e9),
                muted: pair(0x55505c, 0xcbc4d2),
                border: pair(0xd0c9d8, 0x494551),
                control_border: pair(0x6d6875, 0xa19ba9),
                accent: color(0x8b5cf6),
                hover: color(0x9469f7),
                on_accent: color(0),
                ink: pair(0x612aca, 0xd0bcff),
                secondary: color(0xfcd34d),
                tonal: pair(0xffe086, 0xeac33e),
                on_tonal: color(0x231b00),
                focus: pair(0x612aca, 0xd0bcff),
                indicator: color(0x8b5cf6),
                ..base
            },
            Endfield => Self {
                surface: pair(0xf2f2f0, 0x191919),
                subtle: pair(0xe6e6e2, 0x30302d),
                raised: pair(0xffffff, 0x242423),
                text: pair(0x191919, 0xf2f2f0),
                muted: pair(0x5c5c56, 0xb8b8af),
                border: pair(0xcececa, 0x494944),
                control_border: pair(0x777770, 0x96968c),
                accent: color(0xfffa00),
                hover: color(0xe8e300),
                on_accent: color(0x191919),
                ink: pair(0x343430, 0xfffa00),
                secondary: pair(0x191919, 0xe6e6e2),
                tonal: pair(0xdeded8, 0x3c3c36),
                on_tonal: pair(0x191919, 0xf2f2f0),
                focus: pair(0x191919, 0xfffa00),
                indicator: pair(0x565650, 0xfffa00),
                ..base
            },
            Hepo => Self {
                surface: pair(0xf8f7f3, 0x192227),
                subtle: pair(0xeeede7, 0x253137),
                raised: pair(0xffffff, 0x202b30),
                text: pair(0x252e32, 0xe8eeec),
                muted: pair(0x5d686b, 0xb3bfbe),
                border: pair(0xd5d8d3, 0x435055),
                control_border: pair(0x7a8587, 0x8b9c9e),
                accent: pair(0x3f5662, 0xb8cccf),
                hover: pair(0x304650, 0xd0dfe0),
                on_accent: pair(0xffffff, 0x192b30),
                ink: pair(0x3f5662, 0xb8cccf),
                secondary: pair(0xc4a787, 0xd8c3aa),
                tonal: pair(0xe8dfd1, 0xd8c3aa),
                on_tonal: color(0x32291f),
                focus: pair(0x3f5662, 0xb8cccf),
                indicator: pair(0x3f5662, 0xb8cccf),
                ..base
            },
            HepoInterior => Self {
                surface: pair(0xf7f4ee, 0x242321),
                subtle: pair(0xece7dd, 0x33312d),
                raised: pair(0xfffdf8, 0x2b2926),
                text: pair(0x302b27, 0xf2ece2),
                muted: pair(0x6c6057, 0xc3b7a6),
                border: pair(0xdcd4c8, 0x514a40),
                control_border: pair(0x84766a, 0xa2937e),
                accent: pair(0x82503d, 0xe6b993),
                hover: pair(0x6e402f, 0xf1cdb0),
                on_accent: pair(0xffffff, 0x3d291b),
                ink: pair(0x82503d, 0xe6b993),
                secondary: pair(0xd8bd88, 0xddc79d),
                tonal: pair(0xeee3cc, 0xe7d7b9),
                on_tonal: color(0x352d20),
                focus: pair(0x82503d, 0xe6b993),
                indicator: pair(0x82503d, 0xe6b993),
                ..base
            },
            Soft => Self {
                surface: pair(0xfaf7ff, 0x251e30),
                subtle: pair(0xefe8f8, 0x342940),
                raised: pair(0xfaf7ff, 0x251e30),
                text: pair(0x37284a, 0xf2eafa),
                muted: pair(0x73607f, 0xc1afd1),
                border: pair(0xdfd2ed, 0x665275),
                control_border: pair(0x917da4, 0xa48cb9),
                accent: pair(0x71509a, 0xd6b7f4),
                hover: pair(0x5e3c86, 0xe5d0fa),
                on_accent: pair(0xffffff, 0x342045),
                ink: pair(0x71509a, 0xd6b7f4),
                secondary: pair(0xefe8f8, 0x342940),
                tonal: pair(0xe6d8f5, 0x4e3963),
                on_tonal: pair(0x43295e, 0xf2eafa),
                focus: pair(0x8762b4, 0xd6b7f4),
                indicator: pair(0x71509a, 0xd6b7f4),
                ..base
            },
            Brutalist => Self {
                surface: pair(0xfaf8ef, 0x24251e),
                subtle: pair(0xeeeadb, 0x303226),
                raised: pair(0xfaf8ef, 0x24251e),
                text: pair(0x24251c, 0xf2f3e7),
                muted: pair(0x66674f, 0xb8bba5),
                border: pair(0x24251c, 0xc3c6ab),
                control_border: pair(0x24251c, 0xc3c6ab),
                accent: color(0xe5f36a),
                hover: pair(0xd6e457, 0xf0fa9d),
                on_accent: color(0x24251c),
                ink: pair(0x24251c, 0xe5f36a),
                secondary: pair(0xeeeadb, 0x303226),
                tonal: pair(0xeeeadb, 0x303226),
                on_tonal: pair(0x24251c, 0xf2f3e7),
                focus: pair(0x52600c, 0xe5f36a),
                indicator: pair(0x24251c, 0xe5f36a),
                ..base
            },
        }
    }

    pub fn current(cx: &App) -> Self {
        *cx.global::<Self>()
    }

    pub fn shadow(self) -> Option<BoxShadow> {
        match self.style {
            Style::Brutalist => Some(BoxShadow::new(px(3.), px(3.), self.border)),
            Style::Soft => Some(BoxShadow {
                blur_radius: px(12.),
                ..BoxShadow::new(px(0.), px(4.), self.ink.opacity(0.14))
            }),
            _ => None,
        }
    }

    /// Set the application theme, including native text editing and portal layers.
    pub fn apply(self, cx: &mut App) {
        let mode = match self.mode {
            Mode::Light => ThemeMode::Light,
            Mode::Dark => ThemeMode::Dark,
        };
        NativeTheme::change(mode, None, cx);
        NativeTheme::update(cx, |t| {
            t.font_family = self.font.into();
            t.radius = px(self.radius);
            t.radius_lg = px(self.radius_lg);
            t.background = self.surface;
            t.foreground = self.text;
            t.popover = self.raised;
            t.popover_foreground = self.text;
            t.muted = self.subtle;
            t.muted_foreground = self.muted;
            t.border = self.border;
            t.input = self.control_border;
            t.primary = self.accent;
            t.primary_foreground = self.on_accent;
            t.primary_hover = self.hover;
            t.primary_active = self.hover;
            t.button_primary = self.accent;
            t.button_primary_foreground = self.on_accent;
            t.button_primary_hover = self.hover;
            t.button_primary_active = self.hover;
            t.secondary = self.tonal;
            t.secondary_foreground = self.on_tonal;
            t.accent = self.subtle;
            t.accent_foreground = self.text;
            t.selection = self.ink.opacity(0.22);
            t.ring = self.focus;
            t.caret = self.ink;
            t.info = self.ink;
            t.danger = self.error;
            t.link = self.ink;
            t.link_hover = self.ink;
            t.link_active = self.ink;
            t.colors.list = self.raised;
            t.list_active = self.subtle;
            t.list_active_border = self.focus;
            t.list_hover = self.subtle;
            t.list_highlight_foreground = self.ink;
            t.slider_bar = self.indicator;
            t.slider_thumb = self.indicator;
            t.progress_bar = self.indicator;
            t.skeleton = self.subtle;
            t.accordion = self.raised;
            t.tab_bar = self.surface;
            t.tab = self.subtle;
            t.tab_foreground = self.muted;
            t.tab_active = self.raised;
            t.tab_active_foreground = self.ink;
        });
        cx.set_global(self);
    }
}
