# React 与 GPUI · 视觉验收

左列是 React，右列是原生 GPUI；上行为浅色，下行为深色。两端均展示默认 `Button`（solid / md，计数为 0）。
比较的是组件与风格，不要求 Chromium 和 macOS 的字体栅格或工作区宽度逐像素一致。

对两端未缩放的 PNG 取样，14 组中预览底色与实心按钮填色均相同。下表是按 RGB 像素频次得到的两种主色，不是从主题配置反推的结果。

| 风格 | 浅色：预览底 / 主操作 | 深色：预览底 / 主操作 |
| --- | --- | --- |
| Clean | `#FFFFFF` / `#8B5CF6` | `#211F24` / `#8B5CF6` |
| Endfield | `#FFFFFF` / `#FFFA00` | `#242423` / `#FFFA00` |
| 鹤坡 | `#FFFFFF` / `#3F5662` | `#202B30` / `#B8CCCF` |
| 鹤坡·室内 | `#FFFDF8` / `#82503D` | `#2B2926` / `#E6B993` |
| Minimal | `#FFFFFF` / `#25563F` | `#1A211D` / `#A7D8B8` |
| Soft | `#FAF7FF` / `#71509A` | `#251E30` / `#D6B7F4` |
| Brutalist | `#FAF8EF` / `#E5F36A` | `#24251E` / `#E5F36A` |

## 实际工作台

| [React](screenshots/react.png) | [GPUI](screenshots/gpui.png) |
| --- | --- |
| ![React 桌面工作台](screenshots/react.png) | ![GPUI 桌面工作台](screenshots/gpui.png) |

桌面版把七种全局风格直接放在顶栏；目录和内容独立滚动。属性面板保留按钮的四种变体和三种尺寸，
使用代码随状态更新。窄窗口下属性面板移到预览下方。图标从 Gravity 换成随程序打包的 Lucide SVG。

## 七套风格

### Clean

保留 `#8B5CF6`、`#FCD34D`、48 px 胶囊主操作。原生预览有低对比点阵，中心留白；字号和行高按桌面阅读调整。

![Clean 对比](screenshots/clean.png)

### Endfield

首轮截图缺少炭灰工具区。复查后恢复信号黄切角、炭灰工具条、左对齐和底部分隔，保留按钮直角与深色描边。

![Endfield 对比](screenshots/endfield.png)

### 鹤坡

石白、黛青、木色与深色的墨瓦、浅水青分开取值。标题使用宋体，控件仍用黑体；预览角落采用原矢量云雷纹，不改变普通卡片的背景。

![鹤坡对比](screenshots/hepo.png)

[查看完整深色窗口](screenshots/hepo-window.png)

### 鹤坡·室内

保留暖石白、红木、浅香槟；深色底不染褐。角落的回纹与鹤坡的云雷纹区分，不使用木纹贴图。

![室内对比](screenshots/hepo-interior.png)

### Minimal

保留深绿、小圆角、无阴影与纯色底，不加点阵。

![Minimal 对比](screenshots/minimal.png)

### Soft

保留柔紫填面、胶囊轮廓和柔和投影。原生阴影由 GPUI `BoxShadow` 绘制，边缘扩散和浏览器稍有差别。

![Soft 对比](screenshots/soft.png)

### Brutalist

保留直角、2 px 边界、3 px 硬阴影、等宽拉丁字与酸黄绿主操作。原生预览增加纸面点阵。

![Brutalist 对比](screenshots/brutalist.png)

## 取证与复查

- **React**：`@zixiao-labs/ui-kits-react` 0.5.2，`ui-kit` 提交 `37ddab2`。在临时副本运行 Nasti 工作台，Playwright Chromium，1320 × 880、2×。切换 `zx-ui-theme-v1` 的 `style` 和 `mode`，等待预览属性匹配、字体就绪后截图 `[data-testid=preview]`。未修改上游工程。
- **GPUI**：macOS arm64，GPUI 0.3.0 / Metal，窗口内容为 2560 × 1642 物理像素。截图直接读取 `Window::render_to_image()`，不截桌面或其他窗口。对照图保留双方原始比例，按 50% 显示，并排加标题。右侧裁剪范围 `1472x868+492+386` 来自此次窗口尺寸。
- **取色区域**：React 的预览元素内 `1000x330+40+250`，GPUI 的窗口内 `1350x330+546+680`。只比较覆盖操作行的这两种大面积平涂色，不把文字、阴影或边缘抗锯齿算作等效。
- **复查范围**：并排图覆盖 7 × 2 个 Button 状态；另外在 Clean 浅色窗口中逐项截取了 74 个示例。工作台测试遍历 74 项 × 7 风格 × 2 模式，在 GPUI 测试窗口中渲染并检查原生控件主色。静帧不能证明键盘、焦点、原生输入法或全部变体均等价。交互回归另见 `preview/src/tests.rs`。

![滑杆、日期、表单、表格等原生组件实拍](screenshots/catalog.png)

在支持 GPUI 场景回读的 macOS 桌面环境，运行以下命令可重新生成原生 PNG。只在启用 `screenshots` 时打开测试后端能力，关闭动效，保存后自动退出：

```sh
cargo run -p preview --features screenshots -- --capture target/themes
cargo run -p preview --features screenshots -- --catalog target/catalog
```
