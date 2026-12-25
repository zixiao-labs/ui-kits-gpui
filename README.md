# Zixiao Laboratories UI Kits · GPUI

Rust 原生桌面组件库。七套风格共享同一套操作和状态，每套都有独立的浅色与深色配色。
不嵌 WebView，不运行 JavaScript，也不需要另一份 UI Kits 源码。

[预览窗口](https://github.com/zixiao-labs/ui-kits-gpui/blob/main/docs/screenshots/gpui.png) ·
[七套风格与 React 实拍对比](https://github.com/zixiao-labs/ui-kits-gpui/blob/main/docs/comparison.md)

## 运行工作台

```sh
cargo run -p preview
```

使用 Rust 1.100.1、GPUI 0.3。首次安装工具链由 rustup 按 `rust-toolchain.toml` 处理。
macOS 需要 Xcode 和 Metal Toolchain；如未安装 Metal，可用
`xcodebuild -downloadComponent MetalToolchain`。其他平台参见 [GPUI 的构建要求](https://gpui.rs/)。

- 左侧目录有 74 个条目。输入中英文名称，按回车打开精确匹配或唯一结果。预览、代码与目录分别响应当前选项。
- 顶部切换全局风格、浅色、深色或跟随系统。调色盘提供九组种子色，也可以改主色、辅助色和圆角。选择新的全局风格会恢复其原始配色。
- Button 预览左上角可独立切换风格。调整变体、尺寸、加载、禁用、图标后，下面的 Rust 片段同步变化。其他条目的色板可点击复制色值。
- 工作台把主题偏好保存在系统配置目录内的 `zixiao-ui-kits-gpui/preview.json`。截图模式不读取或改动它。示例中的项目、成员、归档与保存仅演示客户端交互，不连接业务服务。

## 独立接入

根包 `zixiao-ui-kits-gpui` 是库；`preview` 是 `publish = false` 的独立二进制包，不会进入库的发行包。
在本地开发时可用 `path` 指向此仓库根目录。发布到注册表后，把 `path` 替换为 `version = "0.1"`。

```toml
[dependencies]
gpui = "0.3"
gpui_platform = { version = "0.3", features = ["font-kit", "wayland", "x11"] }
ui = { package = "zixiao-ui-kits-gpui", path = "../ui-kits-gpui" }
```

```rust
use gpui::{prelude::*, App, Context, QuitMode, TaskExt, Window, WindowOptions};
use ui::{Button, IconName, Mode, Root, Style, Theme};

struct Counter(usize);

impl Render for Counter {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::current(cx);
        theme.surface().size_full().items_center().justify_center().gap_4()
            .child(theme.heading(format!("已触发 {} 次交互", self.0), 24.))
            .child(Button::new("add", "触发交互").icon(IconName::Plus)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.0 += 1;
                    cx.notify();
                })))
    }
}

fn main() {
    gpui_platform::application().with_assets(ui::Assets)
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            ui::init(Theme::new(Style::Hepo, Mode::Light), cx);
            cx.open_window(WindowOptions::default(), |window, cx| {
                let counter = cx.new(|_| Counter(0));
                cx.new(|cx| Root::new(counter, window, cx))
            }).detach_and_log_err(cx);
            cx.activate(true);
        });
}
```

`ui::init` 在每个应用中调用一次，`Root` 在每个窗口挂载一次。macOS 的 `font-kit`
特性要在 **`gpui_platform`** 上开启。`ui::Assets` 提供离线 Lucide SVG；自有资源加载器可将
`icons/` 路径交给它。工作台的彩色 Logo 只在预览程序中嵌入。

## 主题与组件

| `Style` | 表现 |
| --- | --- |
| `Clean` | 紫霄紫与暖黄、分层表面、胶囊主操作 |
| `Endfield` | 炭灰与信号黄、矩形按钮、浅底深色细指示 |
| `Hepo` | 石白、黛青、浅木，深色转墨瓦和浅水青 |
| `HepoInterior` | 暖石白、红木、香槟，深色转暖炭灰和浅木 |
| `Minimal` | 白底深绿、小圆角、无装饰阴影 |
| `Soft` | 柔紫、圆润轮廓、轻阴影 |
| `Brutalist` | 暖纸色、酸黄绿、等宽字、直角粗边和硬偏移阴影 |

`Theme::new(style, mode).apply(cx)` 同步应用、编辑器和原生浮层。`Theme::custom` 接受两个不透明色和
0–32 的圆角值，使用 HCT 生成明暗语义色。`accent` 用于填色，`ink` 用于小文字，`indicator` 用于细标记。
鹤坡两款的标题与控件分别使用宋体与无衬线字体；不下载字体，可覆盖 `font` 和 `display_font`。

目录按使用场景计数，**不是 74 个互不相关的 Rust 类型**。原生能力由 `gpui-component` 和
`gpui-base` 提供，库在此基础上实现主题、按钮、表面、表格、选项列表、字段、自动补全、颜色区域与纹样。

| 用途 | Rust API |
| --- | --- |
| 操作与分组 | `Button`、`Variant`、`Size`、`.selected()`、`theme.icon_button()`、`row()`、`Toolbar` |
| 表单与选择 | `TextField`、`Input`、`InputGroup`、`TextArea`、`search_field`、`NumberField`、`InputOTP`、`Form`、`Field`、`Label`、`Checkbox`、`RadioGroup`、`Radio`、`theme.switch()`、`Slider` |
| 集合 | `ListBox`、`Select`、`ComboBox`、`Autocomplete`、`DropdownMenu`、`theme.chip()` |
| 日期与颜色 | `Calendar`、`range_calendar`、`DateField`、`TimeField`、`DatePickerState::range`、`DatePicker`、`ColorArea`、`ColorPickerState`、`ColorPicker`、`theme.swatch()` |
| 反馈与展示 | `Table`、`Sort`、`theme.badge()`、`Alert`、`theme.meter()`、`ProgressBar`、`ProgressCircle`、`Spinner`、`Skeleton`、`Avatar`、`AvatarGroup` |
| 排版与容器 | `theme.surface()`、`theme.card()`、`theme.separator()`、`theme.heading()`、`theme.kbd()`、`theme.scroll_shadow()`、`Pattern::band` |
| 导航与浮层 | `Accordion`、`Breadcrumbs`、`Tabs`、`Pagination`、`Link`、`WindowExt`、`Modal`、`AlertDialog`、`Sheet`、`Popover`、`Tooltip`、`Toast` |

输入框、日期、选择器等状态用 `cx.new` 创建并保存在视图中，不在 `render` 中反复初始化。
`Button::theme` 和显式接收 `Theme` 的组件支持局部混用。底层原生控件和浮层使用应用级主题，
不提供 React DOM 子树、Portal 的任意嵌套隔离。日期字段使用 ISO 掩码及公历校验；不复刻浏览器分段输入。
WebGPU 阴影、Glisse 折射和 CSS 导出不在本版范围内。

## 检查和打包

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo package -p zixiao-ui-kits-gpui
```

截图命令及差异记录见仓库 `docs/comparison.md`。发布包只包含库源码、纹样、README、许可证和 Cargo 元数据。

MIT © 2026 Zixiao Laboratories。Lucide / Feather 图标的许可见 `LICENSE-LUCIDE`。
