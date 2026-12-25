use ui::IconName;

macro_rules! catalog {
    ($($section:literal, $icon:ident => { $($item:ident: $label:literal),+ $(,)? }),+ $(,)?) => {
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub enum Item { $($($item),+),+ }

        pub const GROUPS: &[(&str, IconName, &[Item])] = &[
            $(($section, IconName::$icon, &[$(Item::$item),+])),+
        ];

        impl Item {
            pub const ALL: &[Self] = &[$($(Self::$item),+),+];
            pub fn name(self) -> &'static str {
                match self { $($(Self::$item => stringify!($item)),+),+ }
            }
            pub fn label(self) -> &'static str {
                match self { $($(Self::$item => $label),+),+ }
            }
            pub fn group(self) -> &'static str {
                match self { $($(Self::$item)|+ => $section),+ }
            }
        }
    };
}

catalog! {
    "按钮", MousePointerClick => {
        Button: "按钮", ButtonGroup: "按钮组", CloseButton: "关闭按钮",
        ToggleButton: "切换按钮", ToggleButtonGroup: "切换按钮组",
    },
    "控件", SlidersHorizontal => {
        Checkbox: "复选框", CheckboxGroup: "复选框组", Radio: "单选按钮",
        RadioGroup: "单选组", Slider: "滑杆", Switch: "开关",
    },
    "表单", TextCursorInput => {
        TextField: "文本字段", Input: "输入框", InputGroup: "组合输入框", TextArea: "多行文本",
        SearchField: "搜索框", NumberField: "数字输入框", InputOTP: "验证码", Form: "表单",
        Fieldset: "字段组", Label: "标签", Description: "辅助说明",
        ErrorMessage: "错误消息", FieldError: "字段校验",
    },
    "选择器", ListFilter => { Select: "选择器", ComboBox: "组合选择", Autocomplete: "自动补全" },
    "集合", List => { Dropdown: "下拉菜单", ListBox: "列表框", TagGroup: "标签组" },
    "日期与时间", CalendarDays => {
        Calendar: "日历", RangeCalendar: "区间日历", DateField: "日期输入",
        TimeField: "时间输入", DatePicker: "日期选择", DateRangePicker: "日期区间选择",
    },
    "颜色", Palette => {
        ColorArea: "颜色区域", ColorField: "色值输入", ColorPicker: "取色器",
        ColorSlider: "色相滑杆", ColorSwatch: "色样", ColorSwatchPicker: "色样选择",
    },
    "数据展示", Table => { Badge: "徽标", Chip: "标签块", Table: "表格" },
    "反馈", CircleCheck => {
        Alert: "提示", Meter: "计量条", ProgressBar: "进度条", ProgressCircle: "环形进度",
        Skeleton: "骨架屏", Spinner: "加载指示",
    },
    "布局", PanelsTopLeft => {
        Card: "卡片", Separator: "分隔线", Surface: "表面", Toolbar: "工具栏",
    },
    "媒体", Image => { Avatar: "头像", AvatarGroup: "头像组" },
    "导航", Compass => {
        Accordion: "手风琴", Breadcrumbs: "面包屑", Disclosure: "折叠面板",
        DisclosureGroup: "折叠组", Link: "链接", Pagination: "分页", Tabs: "选项卡",
    },
    "浮层", Layers => {
        AlertDialog: "确认对话框", Drawer: "抽屉", Modal: "模态框", Popover: "气泡面板",
        Sheet: "底部面板", Toast: "通知", Tooltip: "工具提示",
    },
    "排版", Type => { Kbd: "快捷键", Typography: "文字层级" },
    "工具", PanelTop => { ScrollShadow: "滚动阴影" },
}

impl Item {
    pub fn search(query: &str) -> Option<Self> {
        if query.is_empty() {
            return None;
        }
        let results: Vec<_> = Self::ALL
            .iter()
            .copied()
            .filter(|item| item.matches(query))
            .collect();
        if let [only] = results.as_slice() {
            return Some(*only);
        }
        results
            .into_iter()
            .find(|item| item.name().eq_ignore_ascii_case(query))
    }

    pub fn matches(self, query: &str) -> bool {
        self.name().to_lowercase().contains(query)
            || self.label().contains(query)
            || self.group().contains(query)
    }
}
