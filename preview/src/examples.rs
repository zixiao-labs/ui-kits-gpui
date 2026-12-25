use super::{I, Item, Preview};
use gpui::{prelude::*, *};
use ui::{
    Accordion, Alert, Autocomplete, Avatar, AvatarGroup, BreadcrumbItem, Breadcrumbs, Button,
    Calendar, CalendarState, Checkbox, ColorArea, ColorPicker, ColorPickerState, ComboBox,
    ComboBoxState, DateField, DatePicker, DatePickerState, DropdownMenu, Input, InputEvent,
    InputGroup, InputGroupAddon, InputOTP, InputState, Link, ListBox, NumberField, OtpState,
    Pagination, Placement, Popover, PopupMenuItem, ProgressBar, ProgressCircle, Radio, RadioGroup,
    Select, SelectState, Skeleton, Slider, SliderState, Sort, Spinner, Style, Tab, Table, Tabs,
    TextArea, TextAreaState, TextField, Theme, TimeField, TimeFieldState, Toast, Toolbar, Variant,
    WindowExt, column, hex,
    native::{IndexPath, button::Button as Trigger},
    row,
};

const PROJECTS: [&str; 3] = ["北岸设计", "鹤坡图录", "紫霄工作台"];
const TAGS: [&str; 3] = ["界面", "插画", "排版"];

/// Editor, picker and selection state stays alive while switching styles.
pub struct Examples {
    title: Entity<InputState>,
    search: Entity<InputState>,
    pub(super) autocomplete: Autocomplete,
    number: Entity<InputState>,
    otp: Entity<OtpState>,
    notes: Entity<TextAreaState>,
    slider: Entity<SliderState>,
    range: Entity<SliderState>,
    select: Entity<SelectState<Vec<&'static str>>>,
    combo: Entity<ComboBoxState<Vec<&'static str>>>,
    calendar: Entity<CalendarState>,
    calendar_range: Entity<CalendarState>,
    date: DateField,
    time: Entity<TimeFieldState>,
    picker: Entity<DatePickerState>,
    period: Entity<DatePickerState>,
    color: Entity<ColorPickerState>,
    checks: [bool; 3],
    radio: usize,
    pin: bool,
    draft: bool,
    locked: bool,
    scheduled: bool,
    visible: bool,
    layout: usize,
    tags: [bool; 3],
    page: usize,
    tab: usize,
    open: Vec<usize>,
    sort: Sort,
    selection: usize,
}

fn message(text: &'static str) -> impl Fn(&ClickEvent, &mut Window, &mut App) {
    move |_, window, cx| window.push_notification(Toast::info(text), cx)
}

fn sample(element: impl IntoElement, source: &str) -> (AnyElement, String) {
    (element.into_any_element(), source.into())
}

fn field(label: &'static str, input: impl IntoElement) -> Div {
    column()
        .gap(px(10.))
        .w(px(305.))
        .child(div().font_weight(FontWeight::MEDIUM).child(label))
        .child(input)
}

impl Examples {
    pub fn new(window: &mut Window, cx: &mut Context<Preview>) -> Self {
        let slider = cx.new(|_| SliderState::new().default_value(68.));
        let range = cx.new(|_| SliderState::new().default_value((20., 75.)));
        let title = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(PROJECTS[0])
                .placeholder("输入项目名")
        });
        let search = cx.new(|cx| InputState::new(window, cx).placeholder("搜索项目"));
        let color =
            cx.new(|cx| ColorPickerState::new(window, cx).default_value(Theme::current(cx).accent));
        color.update(cx, |state, cx| state.sync_pending_value(window, cx));
        let date = DateField::new(window, cx);
        for input in [&title, &search, &date.state] {
            cx.subscribe(input, |_, _, event, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            })
            .detach();
        }
        cx.observe(&slider, |_, _, cx| cx.notify()).detach();
        cx.observe(&range, |_, _, cx| cx.notify()).detach();
        cx.observe(&color, |_, _, cx| cx.notify()).detach();
        Self {
            title,
            search,
            color,
            date,
            slider,
            range,
            autocomplete: Autocomplete::new(PROJECTS, window, cx),
            number: cx.new(|cx| {
                InputState::new(window, cx)
                    .min(1.)
                    .max(24.)
                    .step(1.)
                    .default_value("8")
            }),
            otp: cx.new(|cx| OtpState::new(6, window, cx)),
            notes: cx.new(|cx| {
                TextAreaState::new(window, cx)
                    .rows(4)
                    .placeholder("写下本次评审的修改意见…")
            }),
            select: cx.new(|cx| {
                SelectState::new(PROJECTS.to_vec(), Some(IndexPath::default()), window, cx)
            }),
            combo: cx.new(|cx| {
                ComboBoxState::new(PROJECTS.to_vec(), vec![], window, cx).searchable(true)
            }),
            calendar: cx.new(|cx| CalendarState::new(window, cx)),
            calendar_range: cx.new(|cx| ui::range_calendar(window, cx)),
            time: cx.new(|cx| TimeFieldState::new(window, cx)),
            picker: cx.new(|cx| DatePickerState::new(window, cx)),
            period: cx.new(|cx| DatePickerState::range(window, cx)),
            checks: [true, false, true],
            radio: 0,
            pin: false,
            draft: true,
            locked: false,
            scheduled: false,
            visible: true,
            layout: 0,
            tags: [true; 3],
            page: 3,
            tab: 0,
            open: vec![0],
            sort: Sort::default(),
            selection: 0,
        }
    }

    pub fn render(&self, item: Item, t: Theme, cx: &Context<Preview>) -> (AnyElement, String) {
        let value = self.slider.read(cx).value().start();
        let query = self.search.read(cx).value();
        let title = self.title.read(cx).value();
        let invalid = title.trim().is_empty();
        let color = self.color.read(cx).displayed_color().unwrap_or(t.accent);
        let palette = Style::ALL.map(|style| Theme::new(style, t.mode).accent);
        let toggle = cx.listener(|this, _: &ClickEvent, _, cx| {
            this.examples.pin ^= true;
            cx.notify();
        });
        match item {
            Item::Button => unreachable!("Button has its own configurable playground"),
            Item::ButtonGroup => sample(
                row()
                    .gap(px(10.))
                    .child(
                        Button::new("save", "保存草稿")
                            .variant(Variant::Tonal)
                            .on_click(message("已保存草稿")),
                    )
                    .child(
                        Button::new("send", "提交评审")
                            .icon(I::Send)
                            .on_click(message("已提交评审")),
                    ),
                "row().gap(px(10.))\n    .child(Button::new(\"save\", \"保存草稿\").variant(Variant::Tonal))\n    .child(Button::new(\"send\", \"提交评审\").icon(IconName::Send))",
            ),
            Item::CloseButton => {
                let change = cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.examples.visible ^= true;
                    cx.notify();
                });
                if self.visible {
                    sample(
                        t.card().p_2().child(
                            row()
                                .gap_4()
                                .pl_3()
                                .child("已开启更改通知")
                                .child(t.icon_button("close", "关闭", I::X).on_click(change)),
                        ),
                        "theme.icon_button(\"close\", \"关闭\", IconName::X).on_click(close)",
                    )
                } else {
                    sample(
                        Button::new("show", "重新显示").on_click(change),
                        "Button::new(\"show\", \"重新显示\").on_click(show)",
                    )
                }
            }
            Item::ToggleButton => sample(
                Button::new(
                    "pin",
                    if self.pin {
                        "已置顶"
                    } else {
                        "置顶项目"
                    },
                )
                .icon(I::Pin)
                .selected(self.pin)
                .on_click(toggle),
                "Button::new(\"pin\", \"置顶项目\").icon(IconName::Pin)\n    .selected(pinned).on_click(toggle)",
            ),
            Item::ToggleButtonGroup => {
                sample(
                    row()
                        .gap_2()
                        .children(["列表", "网格", "画廊"].into_iter().enumerate().map(
                            |(i, name)| {
                                Button::new(name, name).selected(i == self.layout).on_click(
                                    cx.listener(move |this, _, _, cx| {
                                        this.examples.layout = i;
                                        cx.notify();
                                    }),
                                )
                            },
                        )),
                    "row().gap_2().children(layouts.iter().enumerate().map(|(i, label)|\n    Button::new((\"layout\", i), *label).selected(i == selected)))",
                )
            }
            Item::Switch => sample(
                t.switch("draft", "保留本地草稿", self.draft)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.examples.draft ^= true;
                        cx.notify();
                    })),
                "theme.switch(\"draft\", \"保留本地草稿\", enabled).on_click(toggle)",
            ),
            Item::Checkbox | Item::CheckboxGroup => {
                let group = item == Item::CheckboxGroup;
                sample(
                    column().gap_4().children(
                        ["更改通知", "评论回复", "每周摘要"]
                            .into_iter()
                            .take(if group { 3 } else { 1 })
                            .enumerate()
                            .map(|(i, label)| {
                                Checkbox::new(label)
                                    .label(label)
                                    .checked(self.checks[i])
                                    .on_change(cx.listener(move |this, v: &bool, _, cx| {
                                        this.examples.checks[i] = *v;
                                        cx.notify();
                                    }))
                            }),
                    ),
                    if group {
                        "column().gap_4().children(options.into_iter().map(|label|\n    Checkbox::new(label).label(label).on_change(update)))"
                    } else {
                        "Checkbox::new(\"notify\").label(\"更改通知\")\n    .checked(enabled).on_change(update)"
                    },
                )
            }
            Item::Radio => sample(
                row()
                    .gap_4()
                    .children(["私有链接", "公开链接"].into_iter().enumerate().map(
                        |(i, label)| {
                            Radio::new(label)
                                .label(label)
                                .checked(i == self.radio)
                                .on_change(cx.listener(move |this, _: &bool, _, cx| {
                                    this.examples.radio = i;
                                    cx.notify();
                                }))
                        },
                    )),
                "Radio::new(\"public\").label(\"公开链接\").checked(public).on_change(update)",
            ),
            Item::RadioGroup => sample(
                RadioGroup::new("scope")
                    .selected_index(Some(self.radio))
                    .children(
                        ["仅自己", "团队成员", "所有人"]
                            .map(|label| Radio::new(label).label(label)),
                    )
                    .on_change(cx.listener(|this, v: &usize, _, cx| {
                        this.examples.radio = *v;
                        cx.notify();
                    })),
                "RadioGroup::new(\"scope\").selected_index(Some(0))\n    .child(Radio::new(\"me\").label(\"仅自己\"))\n    .child(Radio::new(\"team\").label(\"团队成员\"))",
            ),
            Item::Slider => {
                let range = self.range.read(cx).value();
                sample(
                    column()
                        .w(px(300.))
                        .gap_4()
                        .child(format!("不透明度  {value:.0}%"))
                        .child(Slider::new(&self.slider).accessibility_label("不透明度"))
                        .child(format!(
                            "显示区间  {:.0} – {:.0}",
                            range.start(),
                            range.end()
                        ))
                        .child(Slider::new(&self.range).accessibility_label("显示区间")),
                    "let range = cx.new(|_| SliderState::new().default_value((20., 75.)));\nSlider::new(&range).accessibility_label(\"显示区间\")",
                )
            }
            Item::TextField
            | Item::Description
            | Item::Label
            | Item::FieldError
            | Item::ErrorMessage => {
                let hint = matches!(item, Item::TextField | Item::Description);
                let error = item == Item::ErrorMessage
                    || (item == Item::FieldError && title.chars().count() < 5);
                let mut input = TextField::new("项目名称", &self.title);
                let mut code = "TextField::new(\"项目名称\", &title)".to_string();
                if hint {
                    input = input.description("同步显示在团队的项目列表中。");
                    code.push_str("\n    .description(\"同步显示在团队的项目列表中。\")");
                }
                if error {
                    let msg = if item == Item::ErrorMessage {
                        "项目名称已存在。"
                    } else {
                        "名称至少需要 5 个字符。"
                    };
                    input = input.error(msg);
                    code.push_str(&format!("\n    .error(\"{msg}\")"));
                }
                sample(div().w(px(304.)).child(input), &code)
            }
            Item::Input => sample(
                div()
                    .w(px(300.))
                    .child(Input::new(&self.title).aria_label("项目名称")),
                "Input::new(&title).aria_label(\"项目名称\")",
            ),
            Item::InputGroup => sample(
                field(
                    "项目路径",
                    InputGroup::new("path")
                        .addon(InputGroupAddon::new("prefix").child("kits /"))
                        .input(Input::new(&self.title).aria_label("项目路径")),
                ),
                "InputGroup::new(\"path\")\n    .addon(InputGroupAddon::new(\"prefix\").child(\"kits /\"))\n    .input(Input::new(&title))",
            ),
            Item::TextArea => sample(
                field(
                    "评审意见",
                    TextArea::new(&self.notes).aria_label("评审意见"),
                ),
                "let notes = cx.new(|cx| TextAreaState::new(window, cx).rows(4));\nTextArea::new(&notes).aria_label(\"评审意见\")",
            ),
            Item::Autocomplete => sample(
                field("搜索项目", self.autocomplete.input("搜索项目")),
                "let projects = Autocomplete::new(items, window, cx);\nprojects.input(\"搜索项目\")",
            ),
            Item::SearchField => {
                let count = PROJECTS
                    .iter()
                    .filter(|p| p.contains(query.as_ref()))
                    .count();
                sample(
                    column()
                        .w(px(303.))
                        .gap_2()
                        .child(ui::search_field(&self.search, "搜索项目"))
                        .child(
                            div()
                                .text_color(t.muted)
                                .child(format!("找到 {count} 个项目")),
                        ),
                    "search_field(&query, \"搜索项目\")",
                )
            }
            Item::ListBox => {
                let select = cx.listener(|this, i: &usize, _, cx| {
                    this.examples.selection = *i;
                    cx.notify();
                });
                let list = ListBox::new(
                    "projects",
                    PROJECTS,
                    Some(self.selection),
                    move |i, window, cx| select(&i, window, cx),
                );
                sample(
                    div().w(px(303.)).child(list),
                    "ListBox::new(\"projects\", projects, Some(index), select)",
                )
            }
            Item::NumberField => sample(
                field(
                    "每页条数",
                    NumberField::new(&self.number).accessibility_label("每页条数"),
                ),
                "let n = cx.new(|cx| InputState::new(window, cx).min(1.).max(24.));\nNumberField::new(&n).accessibility_label(\"每页条数\")",
            ),
            Item::InputOTP => sample(
                field("六位验证码", InputOTP::new(&self.otp).groups(2)),
                "let code = cx.new(|cx| OtpState::new(6, window, cx));\nInputOTP::new(&code).groups(2)",
            ),
            Item::Form | Item::Fieldset => {
                let form = item == Item::Form;
                let mut input = TextField::new("项目名称", &self.title);
                if invalid {
                    input = input.error("请填写项目名称。");
                }
                sample(
                    column()
                        .w(px(304.))
                        .gap_3()
                        .child(t.heading("项目设置", 18.))
                        .child(input.disabled(!form && self.locked))
                        .when(form, |el| {
                            el.child(Button::new("save", "保存设置").disabled(invalid).on_click(
                                move |_, window, cx| {
                                    window.push_notification(
                                        Toast::success(format!("已保存「{title}」")),
                                        cx,
                                    )
                                },
                            ))
                        })
                        .when(!form, |el| {
                            el.child(t.switch("disable", "禁用整组", self.locked).on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.examples.locked ^= true;
                                    cx.notify();
                                }),
                            ))
                        }),
                    if form {
                        "column().gap_3()\n    .child(TextField::new(\"项目名称\", &title))\n    .child(Button::new(\"save\", \"保存设置\").disabled(invalid).on_click(save))"
                    } else {
                        "column().child(theme.heading(\"项目设置\", 18.))\n    .child(TextField::new(\"项目名称\", &title).disabled(locked))"
                    },
                )
            }
            Item::Select => sample(
                field(
                    "所属项目",
                    Select::new(&self.select).accessibility_label("所属项目"),
                ),
                "let projects = cx.new(|cx| SelectState::new(items, None, window, cx));\nSelect::new(&projects).accessibility_label(\"所属项目\")",
            ),
            Item::ComboBox => sample(
                field(
                    "选择项目",
                    ComboBox::new(&self.combo).placeholder("查找项目…"),
                ),
                "let state = cx.new(|cx| ComboBoxState::new(items, vec![], window, cx)\n    .searchable(true));\nComboBox::new(&state).placeholder(\"查找项目…\")",
            ),
            Item::Calendar => sample(
                Calendar::new(&self.calendar),
                "let calendar = cx.new(|cx| CalendarState::new(window, cx));\nCalendar::new(&calendar)",
            ),
            Item::RangeCalendar => sample(
                Calendar::new(&self.calendar_range),
                "let range = cx.new(|cx| range_calendar(window, cx));\nCalendar::new(&range)",
            ),
            Item::DateField => sample(
                div().w(px(305.)).child(self.date.input("评审日期", cx)),
                "let date = DateField::new(window, cx);\ndate.input(\"评审日期\", cx)",
            ),
            Item::TimeField => sample(
                field("开始时间", TimeField::new(&self.time)),
                "let time = cx.new(|cx| TimeFieldState::new(window, cx));\nTimeField::new(&time)",
            ),
            Item::DatePicker => sample(
                field(
                    "评审日期",
                    DatePicker::new(&self.picker).placeholder("选择日期"),
                ),
                "let date = cx.new(|cx| DatePickerState::new(window, cx));\nDatePicker::new(&date).placeholder(\"选择日期\")",
            ),
            Item::DateRangePicker => sample(
                field(
                    "项目周期",
                    DatePicker::new(&self.period).placeholder("选择起止日期"),
                ),
                "let period = cx.new(|cx| DatePickerState::range(window, cx));\nDatePicker::new(&period).placeholder(\"选择起止日期\")",
            ),
            Item::ColorPicker => sample(
                ColorPicker::new(&self.color)
                    .label("标记颜色")
                    .featured_colors(palette.to_vec()),
                "let color = cx.new(|cx| ColorPickerState::new(window, cx));\nColorPicker::new(&color).label(\"标记颜色\")",
            ),
            Item::ColorArea => {
                let state = self.color.clone();
                sample(
                    field(
                        "饱和度 / 亮度",
                        ColorArea::new("area", color, move |color, window, cx| {
                            state.update(cx, |s, cx| s.set_value(color, window, cx));
                        }),
                    )
                    .child(hex(color)),
                    "ColorArea::new(\"area\", color, move |value, window, cx| {\n    state.update(cx, |s, cx| s.set_value(value, window, cx));\n})",
                )
            }
            Item::ColorField => sample(
                field(
                    "十六进制色值",
                    Input::new(self.color.read(cx).hex_input())
                        .aria_label("十六进制色值")
                        .prefix(t.swatch(color, 18.)),
                ),
                "Input::new(color.read(cx).hex_input()).aria_label(\"十六进制色值\")",
            ),
            Item::ColorSlider => sample(
                field(
                    "色相",
                    Slider::new(self.color.read(cx).sliders().hue()).accessibility_label("色相"),
                )
                .child(row().gap_2().child(t.swatch(color, 28.)).child(hex(color))),
                "Slider::new(color.read(cx).sliders().hue()).accessibility_label(\"色相\")",
            ),
            Item::ColorSwatch => sample(
                row().gap_3().child(t.swatch(color, 56.)).child(hex(color)),
                "theme.swatch(color, 56.)",
            ),
            Item::ColorSwatchPicker => sample(
                column()
                    .items_center()
                    .gap_3()
                    .child(row().gap_2().children(palette.into_iter().enumerate().map(
                        |(i, swatch)| {
                            let state = self.color.clone();
                            super::control(("swatch", i), hex(swatch), t)
                                .p(px(3.))
                                .border_2()
                                .border_color(if swatch == color {
                                    t.ink
                                } else {
                                    transparent_black()
                                })
                                .child(t.swatch(swatch, 28.))
                                .on_click(move |_, window, cx| {
                                    state.update(cx, |s, cx| s.set_value(swatch, window, cx))
                                })
                        },
                    )))
                    .child(hex(color)),
                "ColorPicker::new(&color).featured_colors(palette.to_vec())",
            ),
            Item::Badge => sample(
                row().gap_3().child("待评审").child(t.badge("12")),
                "row().gap_3().child(\"待评审\").child(theme.badge(\"12\"))",
            ),
            Item::Chip | Item::TagGroup => {
                let count = if item == Item::Chip { 1 } else { 3 };
                sample(
                    row()
                        .gap_2()
                        .children(
                            TAGS.into_iter()
                                .enumerate()
                                .take(count)
                                .filter(|(i, _)| self.tags[*i])
                                .map(|(i, label)| {
                                    t.chip(label, label).on_click(cx.listener(
                                        move |this, _, _, cx| {
                                            this.examples.tags[i] = false;
                                            cx.notify();
                                        },
                                    ))
                                }),
                        )
                        .when(self.tags[..count].contains(&false), |el| {
                            el.child(t.icon_button("restore", "恢复标签", I::RotateCcw).on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.examples.tags.fill(true);
                                    cx.notify();
                                }),
                            ))
                        }),
                    if count == 1 {
                        "theme.chip(\"ui\", \"界面\").on_click(remove)"
                    } else {
                        "row().gap_2().children(tags.into_iter().map(|tag|\n    theme.chip(tag, tag).on_click(remove)))"
                    },
                )
            }
            Item::Table => {
                let sort = cx.listener(|this, i: &usize, _, cx| {
                    this.examples.sort = this.examples.sort.toggle(*i);
                    cx.notify();
                });
                sample(
                    div().w_full().max_w(px(448.)).child(
                        Table::new("table", ["项目", "负责人", "进度"])
                            .row(["北岸设计", "林舒", "68%"])
                            .row(["鹤坡图录", "陈予安", "82%"])
                            .row(["紫霄工作台", "周枫", "35%"])
                            .sortable(self.sort, move |i, window, cx| sort(&i, window, cx)),
                    ),
                    "Table::new(\"table\", [\"项目\", \"负责人\", \"进度\"])\n    .row([\"北岸设计\", \"林舒\", \"68%\"])\n    .sortable(sort, on_column)",
                )
            }
            Item::Alert => sample(
                div()
                    .max_w(px(360.))
                    .w_full()
                    .child(Alert::info("notice", "请在周五前提交修改意见。").title("设计评审")),
                "Alert::info(\"notice\", \"请在周五前提交修改意见。\").title(\"设计评审\")",
            ),
            Item::Meter | Item::ProgressBar | Item::ProgressCircle => {
                let (progress, code) = match item {
                    Item::Meter => sample(
                        t.meter("meter", "已用空间", value),
                        "theme.meter(\"meter\", \"已用空间\", 68.)",
                    ),
                    Item::ProgressBar => sample(
                        ProgressBar::new("progress")
                            .value(value)
                            .accessibility_label("上传进度"),
                        "ProgressBar::new(\"progress\").value(68.).accessibility_label(\"上传进度\")",
                    ),
                    _ => sample(
                        ProgressCircle::new("circle")
                            .value(value)
                            .accessibility_label("上传进度"),
                        "ProgressCircle::new(\"circle\").value(68.).accessibility_label(\"上传进度\")",
                    ),
                };
                sample(
                    column()
                        .gap_4()
                        .w(px(296.))
                        .child(format!(
                            "{}  {value:.0}%",
                            if item == Item::Meter {
                                "已用空间"
                            } else {
                                "上传进度"
                            }
                        ))
                        .child(progress)
                        .child(Slider::new(&self.slider).accessibility_label("调整数值")),
                    &code,
                )
            }
            Item::Skeleton => sample(
                column()
                    .w(px(280.))
                    .gap_3()
                    .child(Skeleton::new().h(px(26.)).w(px(160.)))
                    .child(Skeleton::new().h(px(16.)))
                    .child(Skeleton::new().h(px(16.))),
                "Skeleton::new().h(px(26.)).w(px(160.))",
            ),
            Item::Spinner => sample(
                row()
                    .gap_2()
                    .child(Spinner::new().color(t.indicator))
                    .child("加载中…"),
                "Spinner::new().color(theme.indicator)",
            ),
            Item::Card => sample(
                t.card()
                    .w(px(320.))
                    .p_5()
                    .gap_3()
                    .child(t.heading("北岸设计评审", 20.))
                    .child(
                        div()
                            .text_color(t.muted)
                            .child("周五 14:30，与林舒讨论品牌规范。"),
                    )
                    .child(
                        row().child(
                            Button::new(
                                "schedule",
                                if self.scheduled {
                                    "已加入日程"
                                } else {
                                    "加入日程"
                                },
                            )
                            .selected(self.scheduled)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.examples.scheduled ^= true;
                                cx.notify();
                            })),
                        ),
                    ),
                "theme.card().p_5().gap_3()\n    .child(theme.heading(\"北岸设计评审\", 20.))\n    .child(\"周五 14:30，与林舒讨论品牌规范。\")",
            ),
            Item::Separator => sample(
                column()
                    .gap_4()
                    .w(px(276.))
                    .child("项目设置")
                    .child(t.separator())
                    .child("团队成员"),
                "column().gap_4().child(\"项目设置\").child(theme.separator()).child(\"团队成员\")",
            ),
            Item::Surface => sample(
                column()
                    .w(px(284.))
                    .gap_2()
                    .child(t.surface().p_4().child("基础表面"))
                    .child(
                        t.surface()
                            .bg(t.tonal)
                            .text_color(t.on_tonal)
                            .p_4()
                            .child("色调表面"),
                    )
                    .child(t.card().p_4().child("描边表面")),
                "theme.surface().bg(theme.tonal).text_color(theme.on_tonal)\n    .p_4().child(\"色调表面\")",
            ),
            Item::Toolbar => {
                sample(
                    Toolbar::new("toolbar")
                        .child(Trigger::new("copy-title").label("复制项目名").on_click(
                            move |_, window, cx| super::copy(title.to_string(), window, cx),
                        ))
                        .child(
                            Trigger::new("pin")
                                .label(if self.pin { "取消置顶" } else { "置顶" })
                                .on_click(toggle),
                        ),
                    "Toolbar::new(\"toolbar\").child(native::button::Button::new(\"pin\")\n    .label(\"置顶\").on_click(toggle))",
                )
            }
            Item::Avatar => sample(Avatar::new().name("林舒"), "Avatar::new().name(\"林舒\")"),
            Item::AvatarGroup => sample(
                AvatarGroup::new()
                    .children(["林舒", "陈予安", "周枫"].map(|name| Avatar::new().name(name))),
                "AvatarGroup::new().children(names.map(|name| Avatar::new().name(name)))",
            ),
            Item::Typography => sample(
                column()
                    .gap_3()
                    .child(t.heading("山水与居所", 30.))
                    .child("鹤坡图录 · 建筑篇")
                    .child(
                        div()
                            .text_color(t.muted)
                            .text_size(px(13.))
                            .child("石白墙面、墨瓦与木作的明暗关系。"),
                    ),
                "column().gap_3().child(theme.heading(\"山水与居所\", 30.))\n    .child(\"鹤坡图录 · 建筑篇\")",
            ),
            Item::Kbd => sample(
                row()
                    .gap_2()
                    .child("复制")
                    .child(t.kbd("⌘"))
                    .child(t.kbd("C")),
                "row().gap_2().child(theme.kbd(\"⌘\")).child(theme.kbd(\"C\"))",
            ),
            Item::ScrollShadow => sample(
                t.scroll_shadow("scroll", 176.).w(px(270.)).children(
                    Item::ALL
                        .iter()
                        .map(|item| div().h(px(34.)).flex_shrink_0().child(item.name())),
                ),
                "theme.scroll_shadow(\"scroll\", 176.).children(items)",
            ),
            Item::Accordion | Item::DisclosureGroup | Item::Disclosure => {
                let single = item == Item::Disclosure;
                let multiple = item == Item::DisclosureGroup;
                let mut accordion = Accordion::new("faq")
                    .multiple(multiple)
                    .bordered(true)
                    .item(|el| {
                        el.title("如何选择风格？")
                            .open(self.open.contains(&0))
                            .child("点击顶部的风格名称。")
                    });
                if !single {
                    accordion = accordion.item(|el| {
                        el.title("能跟随系统切换吗？")
                            .open(self.open.contains(&1))
                            .child("点击右上角的显示器图标。")
                    });
                }
                sample(
                    div()
                        .w(px(328.))
                        .child(accordion.on_toggle_click(cx.listener(
                            |this, indices: &[usize], _, cx| {
                                this.examples.open = indices.to_vec();
                                cx.notify();
                            },
                        ))),
                    &format!(
                        "Accordion::new(\"faq\").multiple({multiple})\n    .item(|el| el.title(\"如何选择风格？\").open(open).child(\"点击顶部的风格名称。\"))\n    .on_toggle_click(update)"
                    ),
                )
            }
            Item::Breadcrumbs => sample(
                Breadcrumbs::new()
                    .child(
                        BreadcrumbItem::new("组件").on_click(cx.listener(|this, _, _, cx| {
                            this.select(Item::Button);
                            cx.notify();
                        })),
                    )
                    .child(
                        BreadcrumbItem::new("导航").on_click(cx.listener(|this, _, _, cx| {
                            this.select(Item::Tabs);
                            cx.notify();
                        })),
                    )
                    .child("面包屑"),
                "Breadcrumbs::new().child(\"组件\").child(\"导航\").child(\"面包屑\")",
            ),
            Item::Link => sample(
                Link::new("repo")
                    .href("https://github.com/zixiao-labs/ui-kits-gpui")
                    .child("打开项目仓库"),
                "Link::new(\"repo\").href(\"https://github.com/zixiao-labs/ui-kits-gpui\")\n    .child(\"打开项目仓库\")",
            ),
            Item::Pagination => sample(
                Pagination::new("pages")
                    .total_pages(24)
                    .current_page(self.page)
                    .visible_pages(5)
                    .on_click(cx.listener(|this, page: &usize, _, cx| {
                        this.examples.page = *page;
                        cx.notify();
                    })),
                "Pagination::new(\"pages\").total_pages(24).current_page(page)\n    .visible_pages(5).on_click(update)",
            ),
            Item::Tabs => sample(
                column()
                    .w(px(300.))
                    .gap_4()
                    .child(
                        Tabs::new("tabs")
                            .underline()
                            .selected_index(self.tab)
                            .children(["概览", "成员", "设置"].map(|name| Tab::new().label(name)))
                            .on_click(cx.listener(|this, index: &usize, _, cx| {
                                this.examples.tab = *index;
                                cx.notify();
                            })),
                    )
                    .child(
                        [
                            "北岸设计 · 品牌与视觉",
                            "林舒、陈予安、周枫",
                            "仅团队成员可见",
                        ][self.tab],
                    ),
                "Tabs::new(\"tabs\").underline().selected_index(index)\n    .children([\"概览\", \"成员\", \"设置\"].map(|name| Tab::new().label(name)))\n    .on_click(update)",
            ),
            Item::Dropdown => sample(
                Trigger::new("menu")
                    .label("项目操作")
                    .dropdown_menu(move |menu, _, _| {
                        let title = title.clone();
                        menu.item(
                            PopupMenuItem::new("复制名称").on_click(move |_, window, cx| {
                                super::copy(title.to_string(), window, cx)
                            }),
                        )
                        .item(PopupMenuItem::new("复制链接").on_click(|_, window, cx| {
                            super::copy(
                                "https://github.com/zixiao-labs/ui-kits-gpui".into(),
                                window,
                                cx,
                            )
                        }))
                    }),
                "native::button::Button::new(\"menu\").label(\"项目操作\")\n    .dropdown_menu(|menu, _, _| menu.item(PopupMenuItem::new(\"复制\").on_click(copy)))",
            ),
            Item::Toast => sample(
                Button::new("toast", "发送通知").on_click(message("林舒邀请你参加设计评审。")),
                "window.push_notification(Toast::info(\"林舒邀请你参加设计评审。\"), cx);",
            ),
            Item::Tooltip => sample(
                Trigger::new("tip")
                    .label("邀请成员")
                    .tooltip("创建一个团队邀请链接")
                    .on_click(message("邀请链接已创建")),
                "native::button::Button::new(\"tip\").label(\"邀请成员\")\n    .tooltip(\"创建一个团队邀请链接\")",
            ),
            Item::Popover => sample(
                Popover::new("popover")
                    .trigger(Trigger::new("trigger").label("项目详情"))
                    .content(|_, _, _| {
                        column()
                            .gap_2()
                            .p_3()
                            .child("北岸设计")
                            .child("负责人：林舒")
                    }),
                "Popover::new(\"popover\").trigger(trigger)\n    .content(|_, _, _| div().child(\"负责人：林舒\"))",
            ),
            Item::Drawer | Item::Sheet => {
                let placement = if item == Item::Sheet {
                    Placement::Bottom
                } else {
                    Placement::Right
                };
                sample(
                    Button::new("sheet", "查看团队").on_click(move |_, window, cx| {
                        window.open_sheet_at(placement, cx, |sheet, _, _| {
                            sheet.title("团队成员").child("林舒、陈予安、周枫")
                        });
                    }),
                    &format!(
                        "window.open_sheet_at(Placement::{placement:?}, cx, |sheet, _, _|\n    sheet.title(\"团队成员\").child(\"林舒、陈予安、周枫\"));"
                    ),
                )
            }
            Item::Modal => {
                let input = self.title.clone();
                sample(
                    Button::new("modal", "编辑项目").on_click(move |_, window, cx| {
                        let input = input.clone();
                        window.open_dialog(cx, move |dialog, _, _| {
                            dialog
                                .title("编辑项目")
                                .child(TextField::new("项目名称", &input))
                        });
                    }),
                    "window.open_dialog(cx, move |dialog, _, _|\n    dialog.title(\"编辑项目\").child(TextField::new(\"项目名称\", &title)));",
                )
            }
            Item::AlertDialog => sample(
                Button::new("dialog", "归档草稿").on_click(|_, window, cx| {
                    window.open_alert_dialog(cx, |dialog, _, _| {
                        dialog
                            .confirm()
                            .title("归档草稿？")
                            .description("之后可从归档列表恢复。")
                            .ok_text("归档")
                            .cancel_text("取消")
                            .on_ok(|_, window, cx| {
                                window.push_notification(Toast::success("草稿已归档"), cx);
                                true
                            })
                    });
                }),
                "window.open_alert_dialog(cx, |dialog, _, _| dialog.confirm()\n    .title(\"归档草稿？\").ok_text(\"归档\").cancel_text(\"取消\").on_ok(archive));",
            ),
        }
    }
}
