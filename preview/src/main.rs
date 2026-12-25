mod catalog;
mod examples;
mod palette;
mod playground;
mod preferences;
#[cfg(feature = "screenshots")]
mod screenshots;
#[cfg(test)]
mod tests;

use catalog::{GROUPS, Item};
use gpui::{prelude::*, *};
use playground::Playground;
use std::sync::Arc;
use ui::{
    DropdownMenu, IconName as I, Mode, Pattern, PopupMenuItem, Style, Theme, column, icon,
    native::button::{Button as Trigger, ButtonCustomVariant, ButtonVariants as _},
    native::{
        Root, WindowExt,
        input::{Input, InputEvent, InputState},
        notification::Notification,
        tooltip::Tooltip,
    },
    row,
};

const WIDTH: f32 = 1280.;
const HEIGHT: f32 = 820.;
const SIDEBAR: f32 = 216.;

struct Preview {
    logo: Arc<RenderImage>,
    search: Entity<InputState>,
    item: Item,
    playground: Playground,
    examples: examples::Examples,
    follow_system: bool,
    custom: Option<palette::Custom>,
    preferences: Option<std::path::PathBuf>,
    content_scroll: ScrollHandle,
    nav_scroll: ScrollHandle,
    collapsed: Vec<&'static str>,
}

fn description(style: Style) -> &'static str {
    match style {
        Style::Clean => "圆角轮廓，紫霄品牌色",
        Style::Endfield => "矩形控件，信号黄操作标记",
        Style::Hepo => "石白黛青，宋体标题与木色层次",
        Style::HepoInterior => "暖石白与红木，香槟色辅助面",
        Style::Minimal => "小圆角，绿色强调",
        Style::Soft => "柔和紫色，轻量阴影",
        Style::Brutalist => "直角边界，高对比配色",
    }
}

fn control(id: impl Into<ElementId>, label: impl Into<SharedString>, t: Theme) -> Stateful<Div> {
    row()
        .id(id)
        .focusable()
        .tab_index(0)
        .role(Role::Button)
        .aria_label(label)
        .cursor_pointer()
        .justify_center()
        .gap(px(7.))
        .rounded(px(t.radius_sm))
        .hover(|s| s.bg(t.text.opacity(0.07)))
        .active(|s| s.bg(t.text.opacity(0.13)))
        .focus_visible(|s| {
            s.shadow(vec![
                BoxShadow::new(px(0.), px(0.), t.focus).spread_radius(px(2.)),
            ])
        })
}

fn copy(text: String, window: &mut Window, cx: &mut App) {
    cx.write_to_clipboard(ClipboardItem::new_string(text));
    window.push_notification(Notification::success("已复制到剪贴板"), cx);
}

impl Preview {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| InputState::new(window, cx).placeholder("搜索组件"));
        cx.subscribe(&search, |this, search, event, cx| {
            let query = search.read(cx).value().trim().to_lowercase();
            if matches!(event, InputEvent::PressEnter { .. })
                && let Some(item) = Item::search(&query)
            {
                this.select(item);
            }
            if matches!(event, InputEvent::Change) {
                this.nav_scroll.set_offset(Point::default());
            }
            cx.notify();
        })
        .detach();
        cx.observe_window_appearance(window, |this, window, cx| {
            if this.follow_system {
                this.apply_theme(Theme::current(cx).style, window.appearance().into(), cx);
            }
        })
        .detach();
        #[cfg(feature = "screenshots")]
        screenshots::start(window, cx);
        Self {
            logo: Image::from_bytes(
                ImageFormat::Svg,
                include_bytes!("../../assets/zixiao-logo-2.svg").to_vec(),
            )
            .to_image_data(cx.svg_renderer())
            .expect("decode embedded Zixiao logo"),
            search,
            item: Item::Button,
            playground: Playground::default(),
            examples: examples::Examples::new(window, cx),
            follow_system: false,
            custom: None,
            preferences: None,
            content_scroll: ScrollHandle::new(),
            nav_scroll: ScrollHandle::new(),
            collapsed: Vec::new(),
        }
    }

    fn select(&mut self, item: Item) {
        self.item = item;
        self.content_scroll.set_offset(Point::default());
    }

    fn apply_theme(&self, style: Style, mode: Mode, cx: &mut App) {
        let theme = match self.custom {
            Some(custom) => custom.resolve(style, mode),
            None => Theme::new(style, mode),
        };
        theme.apply(cx);
    }

    fn header(&self, t: Theme, narrow: bool, cx: &Context<Self>) -> Div {
        let brand = row()
            .w(px(SIDEBAR))
            .pl(px(16.))
            .gap(px(5.))
            .child(img(self.logo.clone()).size(px(44.)))
            .child(
                column()
                    .child(
                        div()
                            .text_size(px(17.))
                            .font_weight(FontWeight::BOLD)
                            .child("UI Kits"),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(t.muted)
                            .child("Zixiao Laboratories"),
                    ),
            );
        let styles = row().flex_1().gap(px(4.)).children(Style::ALL.map(|style| {
            let active = t.style == style;
            let swatch = Theme::new(style, Mode::Light);
            let mark = row()
                .child(
                    div()
                        .w(px(9.))
                        .h(px(16.))
                        .rounded_l_full()
                        .bg(swatch.accent),
                )
                .child(
                    div()
                        .w(px(7.))
                        .h(px(16.))
                        .rounded_r_full()
                        .bg(swatch.secondary),
                );
            control(style.id(), style.name(), t)
                .debug_selector(|| style.id().into())
                .h(px(36.))
                .px(px(if narrow { 8. } else { 12. }))
                .text_size(px(13.))
                .text_color(t.muted)
                .aria_selected(active)
                .when(active, |el| {
                    el.bg(t.subtle)
                        .text_color(t.text)
                        .font_weight(FontWeight::SEMIBOLD)
                })
                .child(mark)
                .when(!narrow || active, |el| el.child(style.name()))
                .tooltip(move |window, cx| Tooltip::new(style.name()).build(window, cx))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.custom = None;
                    this.apply_theme(style, t.mode, cx);
                    this.remember(cx);
                }))
        }));
        let modes = row().rounded(px(t.radius)).bg(t.subtle).p(px(3.)).children(
            [
                ("浅色", I::Sun, Some(Mode::Light)),
                ("深色", I::Moon, Some(Mode::Dark)),
                ("跟随系统", I::Monitor, None),
            ]
            .map(|(label, name, mode)| {
                let active = mode == (!self.follow_system).then_some(t.mode);
                control(label, label, t)
                    .w(px(33.))
                    .h(px(29.))
                    .text_color(t.muted)
                    .aria_selected(active)
                    .when(active, |el| el.bg(t.raised).text_color(t.ink).shadow_xs())
                    .child(icon(name, 16.))
                    .tooltip(move |window, cx| Tooltip::new(label).build(window, cx))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.follow_system = mode.is_none();
                        this.apply_theme(
                            t.style,
                            mode.unwrap_or_else(|| window.appearance().into()),
                            cx,
                        );
                        this.remember(cx);
                    }))
            }),
        );
        row()
            .h(px(72.))
            .flex_shrink_0()
            .pr(px(26.))
            .border_b_1()
            .border_color(t.border)
            .child(brand)
            .child(styles)
            .child(
                control("palette", "主题设置", t)
                    .size(px(36.))
                    .mr(px(14.))
                    .debug_selector(|| "palette".into())
                    .child(icon(I::Palette, 18.))
                    .tooltip(|window, cx| Tooltip::new("主题设置").build(window, cx))
                    .on_click(cx.listener(|_, _, window, cx| palette::Palette::open(window, cx))),
            )
            .child(modes)
    }

    fn sidebar(&self, t: Theme, cx: &Context<Self>) -> Div {
        let query = self.search.read(cx).value().trim().to_lowercase();
        let count = Item::ALL.iter().filter(|item| item.matches(&query)).count();
        let mut list = column()
            .id("navigation")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.nav_scroll)
            .px(px(14.))
            .pb(px(20.))
            .gap(px(2.));
        for &(group, glyph, items) in GROUPS {
            let mut matches = items
                .iter()
                .copied()
                .filter(|item| item.matches(&query))
                .peekable();
            if matches.peek().is_none() {
                continue;
            }
            let closed = query.is_empty() && self.collapsed.contains(&group);
            list = list.child(
                control(group, group, t)
                    .h(px(32.))
                    .flex_shrink_0()
                    .mt(px(14.))
                    .px(px(9.))
                    .text_color(t.muted)
                    .text_size(px(12.))
                    .font_weight(FontWeight::MEDIUM)
                    .aria_expanded(!closed)
                    .child(icon(glyph, 15.))
                    .child(group)
                    .child(div().flex_1())
                    .when(query.is_empty(), |el| {
                        el.child(icon(
                            if closed {
                                I::ChevronRight
                            } else {
                                I::ChevronDown
                            },
                            14.,
                        ))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if closed {
                                this.collapsed.retain(|g| *g != group);
                            } else {
                                this.collapsed.push(group);
                            }
                            cx.notify();
                        }))
                    }),
            );
            if closed {
                continue;
            }
            list = list.children(matches.map(|item| {
                let active = self.item == item;
                control(item.name(), item.name(), t)
                    .debug_selector(|| item.name().into())
                    .h(px(33.))
                    .flex_shrink_0()
                    .justify_start()
                    .pl(px(31.))
                    .text_size(px(13.))
                    .aria_selected(active)
                    .when(active, |el| {
                        el.bg(t.ink.opacity(0.09))
                            .text_color(t.ink)
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(
                                div()
                                    .absolute()
                                    .left(px(10.))
                                    .w(px(3.))
                                    .h(px(15.))
                                    .rounded(px(t.radius_sm))
                                    .bg(t.indicator),
                            )
                    })
                    .child(item.name())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.select(item);
                        cx.notify();
                    }))
            }));
        }
        column()
            .w(px(SIDEBAR))
            .flex_shrink_0()
            .py(px(22.))
            .border_r_1()
            .border_color(t.border)
            .child(
                row()
                    .px(px(22.))
                    .mb(px(14.))
                    .justify_between()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("组件目录")
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(t.muted)
                            .child(count.to_string()),
                    ),
            )
            .child(
                div().px(px(16.)).child(
                    Input::new(&self.search)
                        .aria_label("搜索组件")
                        .prefix(icon(I::Search, 15.))
                        .cleanable(true),
                ),
            )
            .child(list.when(count == 0, |el| {
                el.child(div().p_4().text_color(t.muted).child("没有匹配的组件"))
            }))
    }

    fn stage(&self, t: Theme, body: AnyElement, meta: String, cx: &Context<Self>) -> Div {
        let mono = ui::native::Theme::global(cx).mono_font_family.clone();
        let engineering = t.style == Style::Endfield;
        let bar = if engineering {
            Theme::new(Style::Endfield, Mode::Dark)
        } else {
            t
        };
        let bar_text = if engineering { bar.text } else { t.muted };
        let local = self.playground.local;
        let view = cx.weak_entity();
        let label = row()
            .gap(px(8.))
            .font_family(mono.clone())
            .text_size(px(12.))
            .text_color(bar_text)
            .when(engineering, |el| el.child(
                svg().data(br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 8 16"><path d="M0 0h8v8l-8 8Z"/></svg>"#)
                    .w(px(8.)).h(px(16.)).text_color(t.accent)
            ))
            .map(|el| {
                if self.item == Item::Button {
                    el.child(
                        Trigger::new("local-style")
                            .custom(ButtonCustomVariant::new(cx)
                                .color(transparent_black())
                                .foreground(if engineering { bar.text } else { t.ink })
                                .hover(bar.subtle)
                                .hover_foreground(bar.text)
                                .active(bar.subtle)
                                .shadow(false))
                            .label(t.style.name())
                            .icon(icon(I::ChevronDown, 14.))
                            .tooltip("只改变按钮预览风格")
                            .dropdown_menu(move |mut menu, _, _| {
                                for style in std::iter::once(None).chain(Style::ALL.map(Some)) {
                                    let view = view.clone();
                                    menu = menu.item(
                                        PopupMenuItem::new(style.map_or("跟随全局", Style::name))
                                            .checked(local == style)
                                            .on_click(move |_, _, cx| {
                                                let _ = view.update(cx, |this, cx| {
                                                    this.playground.local = style;
                                                    this.remember(cx);
                                                    cx.notify();
                                                });
                                            }),
                                    );
                                }
                                menu
                            }),
                    )
                } else {
                    el.child(t.style.name())
                }
            })
            .child("/")
            .child(self.item.name());
        let colors = row()
            .gap(px(6.))
            .children([t.accent, t.secondary, t.text, t.surface].map(|color| t.swatch(color, 16.)));
        t.card()
            .flex_1()
            .min_w_0()
            .min_h(px(392.))
            .when(!engineering, |el| el.p(px(20.)))
            .justify_between()
            .child(
                row()
                    .justify_between()
                    .when(engineering, |el| el.px(px(18.)).h(px(60.)).bg(bar.surface))
                    .child(label)
                    .child(
                        row()
                            .gap(px(7.))
                            .text_size(px(12.))
                            .text_color(bar_text)
                            .child(icon(
                                if t.mode == Mode::Dark {
                                    I::Moon
                                } else {
                                    I::Sun
                                },
                                14.,
                            ))
                            .child(if t.mode == Mode::Dark {
                                "深色"
                            } else {
                                "浅色"
                            }),
                    ),
            )
            .child(
                column()
                    .flex_1()
                    .relative()
                    .justify_center()
                    .items_center()
                    .py(px(18.))
                    .when(self.item == Item::Button, |el| match t.style {
                        Style::Hepo | Style::HepoInterior => {
                            let motif = if t.style == Style::Hepo {
                                Pattern::Yunlei
                            } else {
                                Pattern::Hui
                            };
                            let band = || {
                                motif.band(
                                    t.ink.opacity(0.16),
                                    20.,
                                    if t.style == Style::Hepo { 2 } else { 8 },
                                )
                            };
                            el.child(div().absolute().left_0().bottom(px(12.)).child(band()))
                                .child(div().absolute().right_0().top(px(12.)).child(band()))
                        }
                        Style::Minimal | Style::Endfield => el,
                        _ => el.child(dot_grid(t)),
                    })
                    .child(
                        column()
                            .w_full()
                            .items_center()
                            .when(engineering && self.item == Item::Button, |el| {
                                el.items_start().px(px(32.))
                            })
                            .child(body)
                            .with_animation(
                                self.item.name(),
                                Animation::new(std::time::Duration::from_millis(150)),
                                |el, phase| el.opacity(phase),
                            ),
                    ),
            )
            .child(
                row()
                    .justify_between()
                    .when(engineering, |el| {
                        el.px(px(18.))
                            .h(px(46.))
                            .border_t_1()
                            .border_color(t.border)
                    })
                    .text_size(px(12.))
                    .font_family(mono)
                    .text_color(t.muted)
                    .child(meta)
                    .child(colors),
            )
    }

    fn code(&self, t: Theme, source: String, cx: &Context<Self>) -> Div {
        let mono = ui::native::Theme::global(cx).mono_font_family.clone();
        let lines = column()
            .bg(t.subtle.opacity(0.48))
            .px(px(20.))
            .py(px(16.))
            .gap(px(5.))
            .text_size(px(13.))
            .font_family(mono)
            .children(source.lines().enumerate().map(|(i, line)| {
                let spans = line.match_indices('"').map(|(i, _)| i).collect::<Vec<_>>();
                let highlights = spans.as_chunks::<2>().0.iter().map(|s| {
                    (
                        s[0]..s[1] + 1,
                        HighlightStyle {
                            color: Some(t.ink),
                            ..Default::default()
                        },
                    )
                });
                row()
                    .items_start()
                    .gap(px(18.))
                    .child(div().text_color(t.muted).child(format!("{:2}", i + 1)))
                    .child(StyledText::new(line.to_owned()).with_highlights(highlights))
            }));
        t.card()
            .overflow_hidden()
            .flex_shrink_0()
            .child(
                row()
                    .h(px(48.))
                    .px(px(18.))
                    .gap(px(9.))
                    .border_b_1()
                    .border_color(t.border)
                    .child(icon(I::CodeXml, 17.))
                    .child(div().font_weight(FontWeight::SEMIBOLD).child("使用代码"))
                    .child(div().text_size(px(12.)).text_color(t.muted).child("Rust"))
                    .child(div().flex_1())
                    .child(
                        control("copy", "复制代码", t)
                            .debug_selector(|| "copy".into())
                            .text_color(t.muted)
                            .text_size(px(13.))
                            .px(px(8.))
                            .h(px(32.))
                            .child(icon(I::Copy, 15.))
                            .child("复制代码")
                            .on_click(move |_, window, cx| copy(source.clone(), window, cx)),
                    ),
            )
            .child(lines)
    }
}

fn dot_grid(t: Theme) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let width = f32::from(bounds.size.width) as usize;
            let height = f32::from(bounds.size.height) as usize;
            for y in (10..height).step_by(20) {
                for x in (10..width).step_by(20) {
                    let dx = (x as f32 - width as f32 / 2.) / 210.;
                    let dy = (y as f32 - height as f32 / 2.) / 115.;
                    let fade = (dx * dx + dy * dy - 0.65).clamp(0., 1.);
                    if fade > 0. {
                        let origin = bounds.origin + point(px(x as f32), px(y as f32));
                        window.paint_quad(fill(
                            Bounds::new(origin, size(px(1.3), px(1.3))),
                            t.muted.opacity(0.22 * fade),
                        ));
                    }
                }
            }
        },
    )
    .absolute()
    .size_full()
}

impl Render for Preview {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = Theme::current(cx);
        let width = f32::from(window.viewport_size().width);
        let narrow = width < 1150.;
        let stacked = width < 1030.;
        let item = self.item;
        let stage_theme = if item == Item::Button
            && let Some(local) = self.playground.local
            && local != t.style
        {
            Theme::new(local, t.mode)
        } else {
            t
        };
        let (body, meta, source) = if item == Item::Button {
            self.playground.example(
                stage_theme,
                self.custom.filter(|_| stage_theme.style == t.style),
                cx,
            )
        } else {
            let (body, source) = self.examples.render(item, t, cx);
            (body, item.label().to_string(), source)
        };
        let settings = self.playground.settings(item, t, cx);
        let title = column()
            .gap(px(7.))
            .child(
                row()
                    .gap(px(7.))
                    .text_size(px(13.))
                    .text_color(t.muted)
                    .child("组件")
                    .child(icon(I::ChevronRight, 13.))
                    .child(item.group()),
            )
            .child(
                row()
                    .gap(px(14.))
                    .child(t.heading(item.name(), 36.))
                    .when(item.group() != item.label(), |el| {
                        el.child(div().text_color(t.muted).child(item.label()))
                    }),
            );
        let stage = self.stage(stage_theme, body, meta, cx);
        let content = column()
            .id("content")
            .flex_1()
            .min_w_0()
            .overflow_y_scroll()
            .track_scroll(&self.content_scroll)
            .px(px(if narrow { 22. } else { 36. }))
            .py(px(26.))
            .gap(px(22.))
            .child(title.flex_shrink_0())
            .child(
                div()
                    .flex()
                    .flex_shrink_0()
                    .gap(px(20.))
                    .when(stacked, |el| el.flex_col())
                    .child(stage)
                    .child(settings.when(!stacked, |el| el.w(px(248.)))),
            )
            .child(self.code(t, source, cx));
        t.surface()
            .size_full()
            .text_size(px(14.))
            .child(self.header(t, narrow, cx))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .child(self.sidebar(t, cx))
                    .child(content),
            )
    }
}

fn main() {
    env_logger::init();
    gpui_platform::application()
        .with_assets(ui::Assets)
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx| {
            ui::init(Theme::new(Style::Clean, Mode::Light), cx);
            ui::native::set_locale("zh-CN");
            let bounds = Bounds::centered(None, size(px(WIDTH), px(HEIGHT)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    window_min_size: Some(size(px(780.), px(580.))),
                    titlebar: Some(TitlebarOptions {
                        title: Some("Zixiao Laboratories — UI Kits / GPUI".into()),
                        ..Default::default()
                    }),
                    ..Default::default()
                },
                |window, cx| {
                    let view = cx.new(|cx| {
                        let mut preview = Preview::new(window, cx);
                        if std::env::args_os().len() == 1
                            && let Some(dir) = dirs::config_dir()
                        {
                            preview.restore(
                                dir.join("zixiao-ui-kits-gpui/preview.json"),
                                window,
                                cx,
                            );
                        }
                        preview
                    });
                    cx.new(|cx| Root::new(view, window, cx))
                },
            )
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}
