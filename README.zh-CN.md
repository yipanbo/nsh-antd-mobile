# nsh-antd-mobile

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![crates.io](https://img.shields.io/crates/v/nsh-antd-mobile.svg)](https://crates.io/crates/nsh-antd-mobile)
[![docs.rs](https://docs.rs/nsh-antd-mobile/badge.svg)](https://docs.rs/nsh-antd-mobile)
[![Native Shell](https://img.shields.io/badge/Native%20Shell-0.7.2-green.svg)](https://nsh.dev)

[Ant Design Mobile](https://mobile.ant.design) 风格的 [Native Shell（NSH）](https://nsh.dev) 组件库 —— **一套 Rust 实现，Rust 与 TSX 应用共用**。

[English](README.md) · [组件清单](COMPONENTS.md) · [示例](examples/gallery) · [桌面版姊妹项目](https://github.com/yipanbo/nsh-antd)

---

## 这是什么

`nsh-antd-mobile` 是 `nsh-antd` 家族的移动端：架构与桌面版一致（单个 Rust nshm，`#[native_module("nsh-antd-mobile")]`，组件注册一次、同时导出给 Rust 与 TypeScript），API 习惯一致，但视觉与度量取自 [`ant-design-mobile`](https://mobile.ant.design) **v5.43**，不是 Ant Design 5/6。

**设计原则**：行为、焦点、手势、无障碍与平台差异交给 [`nsh/base`](https://github.com/longbridge/nsh)；本 crate 只负责 antd-mobile 的视觉层、token 与组件 API。所有尺寸都来自 antd-mobile 源码（`src/global/theme-default.less`、`theme-dark.less` 与各组件的 `.less`），不是估的。

### 为什么是 Rust 模块而不是纯 TSX

| | 纯 TSX 模块 | Rust 模块（本项目） |
|---|---|---|
| TSX 应用 | ✅ | ✅ |
| Rust 应用 | ❌ | ✅ |
| 类型声明 | 手工维护 | 由 Rust 类型生成 |
| 复用 `nsh/base` 行为 | 需 TSX 包装 | 直接复用，与原生一致 |
| 代价 | 无需 Rust 工具链 | 构建需要 Rust（NSH 自动处理） |

### 当前状态

- **69 个注册组件**：按钮、布局、数据展示、列表、数据录入、日期时间、导航、面板、浮层与反馈。
- `cargo check` / `cargo test --lib`：零错误、零警告。
- 浅色与深色共用一张 token 表（`src/tokens.rs`），默认值即 antd-mobile 原值。

---

## 环境要求

- **Rust 1.85+** —— 使用 `edition = "2024"`。
- **Native Shell CLI 0.7.2**（`nsh`）—— 本库针对该版本编译验证。TSX 应用需要它来构建原生宿主。
- 无需单独安装 `nsh/base`，它作为依赖自动引入。

## 安装

### TSX 应用

在应用的 `nsh.json` 中：

```jsonc
{
  "dependencies": {
    "nsh-antd-mobile": "^0.1"
  },
  "theme": "<拉取到的 crate 路径>/themes/antd-mobile.json"
}
```

然后按名字导入组件：

```tsx
import { Button, List, ListItem, NavBar, TabBar } from "nsh-antd-mobile";

<Button color="primary" fill="solid" onClick={() => {}}>提交</Button>
```

### Rust 应用

```toml
[dependencies]
nsh-antd-mobile = "0.1"
```

```rust
use nsh_antd_mobile::{Button, ButtonColor, ButtonFill, ButtonProps};

button()
    .color(ButtonColor::Primary)
    .fill(ButtonFill::Solid)
    .label("提交")
    .on_press(|_: &()| { /* … */ })
```

（`#[component]` 会生成蛇形构造函数（`button()`）与链式 prop setter，所以嵌套组件写成 `button().label(…)`，不要写 `Button(ButtonProps { … })`。）

## 主题

`src/tokens.rs` 保存了 antd-mobile 的双主题色板与字号阶：

| Token | 浅色 | 深色 |
|---|---|---|
| `--adm-color-primary` | `#1677ff` | `#3086ff` |
| `--adm-color-success` | `#00b578` | `#34b368` |
| `--adm-color-warning` | `#ff8f1f` | `#ffa930` |
| `--adm-color-danger` | `#ff3141` | `#ff4a58` |
| `--adm-color-text` | `#333333` | `#e6e6e6` |
| `--adm-color-weak` | `#999999` | `#808080` |
| `--adm-color-border` | `#eeeeee` | `#2b2b2b` |
| `--adm-color-background` | `#ffffff` | `#1a1a1a` |
| `--adm-color-box` | `#f5f5f5` | `#0a0a0a` |

字号 9–18pt（`FONT_SIZE_1..10`，正文 13pt = `FONT_SIZE_MAIN`），圆角 4 / 8 / 12，发丝线 0.5pt，`NavBar` 45pt、`TabBar` 48pt。

`themes/antd-mobile.json` 把同样的值导出为 cssVars，交给 NSH 宿主主题，使系统弹窗和默认文字与组件一致。

## 组件覆盖

完整对照表见 [COMPONENTS.md](COMPONENTS.md)。要点：

- **Button / Button.Group**：mini…large 四档，`color` × `fill` × `shape`，`block`、`loading`、`disabled`。
- **List / ListItem / CheckList**：卡片模式、发丝线、箭头、`extra`、`prefix`。
- **Input / TextArea / SearchBar / Stepper / Slider / Rate / Switch / Checkbox / Radio / Selector / Form / Picker**。
- **Avatar / Badge / Tag / Card / Image / Empty / ErrorBlock / Skeleton / NoticeBar / ProgressBar / ProgressCircle / SpinLoading / DotLoading / Ellipsis / WaterMark**。
- **Grid / Space / Divider / SafeArea / Footer**。
- **NavBar / TabBar / Tabs / SideBar / PageIndicator / Swiper / ImageViewer / PullToRefresh / InfiniteScroll / Dropdown**。
- **Collapse / Steps**。
- **Mask / Popup / CenterPopup / Modal / ActionSheet / dialog / toast**。
- **DatePicker / TimePicker / Calendar / Popover / Segmented / Result / ImageUploader / NumberKeyboard / PasscodeInput / IndexBar**。

### v0.1 已知缺口

以下 antd-mobile 组件尚未实现；临时可用 `nsh/base` 的等价组件，如果某个缺口挡住你，欢迎开 issue：

`Cascader` / `CascadePicker` / `TreeSelect`、`PickerView` / `CascadePickerView` / `CalendarPicker`、`VirtualInput`、`SwipeAction`、`ScrollMask` / `AutoCenter` / `FloatingBubble` / `FloatingPanel`、`ConfigProvider`、`JumboTabs` / `CapsuleTabs`（可用带 `capsule` 的 `Tabs`）。

与浏览器版有意不同的行为：

- `PullToRefresh` 用 `refreshing` 驱动 60pt 状态行；下拉手势归宿主滚动视图，所以刷新由应用自己的控件触发。
- `Swiper` 接受图片轮播（antd-mobile 的 banner 用法）。任意内容轮播直接用 `nsh/base` 的 `Carousel`。
- `Slider` / `Rate` / `Stepper` 基于 `nsh/base` 的输入控件，手势、键盘与读屏行为与平台原生一致。

## 仓库结构

```
src/
  tokens.rs      antd-mobile 色板、字号、圆角与取值助手
  button.rs      Button、ButtonGroup
  layout.rs      Divider、Space、Grid、GridItem、SafeArea、Footer
  display.rs     Avatar、Badge、Tag、Card、Image、Empty、ErrorBlock、Skeleton、
                 NoticeBar、ProgressBar、ProgressCircle、SpinLoading、DotLoading、
                 Ellipsis、WaterMark
  list.rs        List、ListItem、CheckList
  data_entry.rs  Input、TextArea、SearchBar、Checkbox、Radio、Switch、Stepper、
                 Slider、Rate、Selector、Form、FormItem、Picker
  datetime.rs    DatePicker、TimePicker、Calendar
  navigation.rs  NavBar、TabBar、Tabs、SideBar、PageIndicator、Swiper、
                 ImageViewer、PullToRefresh、InfiniteScroll、Dropdown
  panel.rs       Collapse、CollapsePanel、Steps
  overlay.rs     Mask、Popup、CenterPopup、Modal、dialog.*、toast.*、ActionSheet
  extra.rs       Popover、Segmented、Result、ImageUploader、NumberKeyboard、
                 PasscodeInput、IndexBar
themes/antd-mobile.json   宿主用的浅/深色 cssVars
examples/gallery          TSX 示例应用（nsh.json + App.tsx + 测试）
```

## 开发

```sh
cargo check            # 编译模块
cargo test --lib       # token 单测
cargo fmt --check      # 格式门禁（CI 同款）
nsh check examples/gallery                # 示例的 TSX 类型检查
nsh test examples/gallery                 # 无头渲染测试（nsh/test）
nsh run examples/gallery --target macos   # 打开示例
```

## 许可

MIT © yipanbo
