# nsh-antd-mobile

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![crates.io](https://img.shields.io/crates/v/nsh-antd-mobile.svg)](https://crates.io/crates/nsh-antd-mobile)
[![docs.rs](https://docs.rs/nsh-antd-mobile/badge.svg)](https://docs.rs/nsh-antd-mobile)
[![Native Shell](https://img.shields.io/badge/Native%20Shell-0.7.2-green.svg)](https://nsh.dev)

Ant Design **Mobile** components for [Native Shell (NSH)](https://nsh.dev) — **one Rust implementation, usable from both Rust and TSX apps**.

[中文文档](README.zh-CN.md) · [Full component list](COMPONENTS.md) · [Gallery](examples/gallery) · [Desktop sibling](https://github.com/yipanbo/nsh-antd)

---

## What this is

`nsh-antd-mobile` is the mobile half of the `nsh-antd` family: the same architecture (a single Rust nshm, `#[native_module("nsh-antd-mobile")]`, every component registered once and exported to both Rust and TypeScript), the same API habits, but the look and metrics of [`ant-design-mobile`](https://mobile.ant.design) **v5.43** instead of Ant Design 5/6 for the desktop.

**Design principle:** behavior, focus management, gestures, accessibility and platform differences come from [`nsh/base`](https://github.com/longbridge/nsh); this crate owns antd-mobile's visual layer, tokens and component API. Every size in it is measured from the antd-mobile source (`src/global/theme-default.less`, `theme-dark.less`, and each component's `.less`), not eyeballed.

### Why a Rust module instead of pure TSX

| | Pure TSX module | Rust module (this project) |
|---|---|---|
| TSX apps | ✅ | ✅ |
| Rust apps | ❌ | ✅ |
| Type declarations | Hand-maintained | Generated from Rust types |
| Reuse `nsh/base` behavior | Via TSX wrappers | Direct, same as native |
| Cost | No Rust toolchain needed | App builds need Rust (NSH handles it) |

### Status

- **69 registrations** across the component set: buttons, layout, data display, lists, data entry, date & time, navigation, panels, overlays and feedback.
- `cargo check` / `cargo test --lib`: clean, zero warnings.
- Both light and dark appearances come from one token table (`src/tokens.rs`), defaulting to antd-mobile's own values.

---

## Prerequisites

- **Rust 1.85+** — the crate uses `edition = "2024"`.
- **Native Shell CLI 0.7.2** (`nsh`) — the version this library is built against. TSX apps need it to build the native host.
- No separate install of `nsh/base` is needed; it is pulled in as a dependency.

## Installation

### TSX app

In your app's `nsh.json`:

```jsonc
{
  "dependencies": {
    "nsh-antd-mobile": "^0.1"
  },
  "theme": "<path to the fetched crate>/themes/antd-mobile.json"
}
```

Then import components by name:

```tsx
import { Button, List, ListItem, NavBar, TabBar } from "nsh-antd-mobile";

<Button color="primary" fill="solid" onClick={() => {}}>提交</Button>
```

### Rust app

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

(`#[component]` generates the snake-case constructor (`button()`) and the chainable prop setters, so nested components are written `button().label(…)`, never `Button(ButtonProps { … })`.)

## Theming

`src/tokens.rs` holds the whole antd-mobile palette and scale for both appearances:

| Token | Light | Dark |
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

Font scale 9–18pt (`FONT_SIZE_1..10`, main text 13pt = `FONT_SIZE_MAIN`), radii 4 / 8 / 12, hairline 0.5pt, `NavBar` height 45pt, `TabBar` height 48pt.

`themes/antd-mobile.json` exports the same values as cssVars for the NSH host theme, so system dialogs and default text match the components.

## Component coverage

See [COMPONENTS.md](COMPONENTS.md) for the full table (component → antd-mobile counterpart → notes). Highlights:

- **Button / Button.Group**, sizes mini…large, `color` × `fill` × `shape`, `block`, `loading`, `disabled`.
- **List / ListItem / CheckList**, card mode, hairlines, arrow, extra, prefix slots.
- **Input / TextArea / SearchBar / Stepper / Slider / Rate / Switch / Checkbox / Radio / Selector / Form / Picker**.
- **Avatar / Badge / Tag / Card / Image / Empty / ErrorBlock / Skeleton / NoticeBar / ProgressBar / ProgressCircle / SpinLoading / DotLoading / Ellipsis / WaterMark**.
- **Grid / Space / Divider / SafeArea / Footer**.
- **NavBar / TabBar / Tabs / SideBar / PageIndicator / Swiper / ImageViewer / PullToRefresh / InfiniteScroll / Dropdown**.
- **Collapse / Steps**.
- **Mask / Popup / CenterPopup / Modal / ActionSheet / dialog / toast**.
- **DatePicker / TimePicker / Calendar / Popover / Segmented / Result / ImageUploader / NumberKeyboard / PasscodeInput / IndexBar**.

### Known gaps (v0.1)

These antd-mobile components are not in v0.1 yet. Use `nsh/base` equivalents for now, or open an issue if one of them is blocking you:

`Cascader` / `CascadePicker` / `TreeSelect`, `PickerView` / `CascadePickerView` / `CalendarPicker`, `VirtualInput`, `SwipeAction`, `ScrollMask` / `AutoCenter` / `FloatingBubble` / `FloatingPanel`, `ConfigProvider`, `JumboTabs` / `CapsuleTabs` (use `Tabs` with `capsule`), `Result` page-level `ResultPage` alias, `Modal`'s `confirm`/`alert` imperative forms (use `dialog.*`).

Behaviour that is intentionally simpler than a browser:

- `PullToRefresh` shows the 60pt status row from `refreshing`; the pull gesture is the host's scroll view, so the app refreshes from its own control.
- `Swiper` takes image slides (antd-mobile's banner use). For arbitrary slide content, use `nsh/base`'s `Carousel` directly.
- `Slider` / `Rate` / `Stepper` use `nsh/base`'s input widgets, so gestures, keyboard and screen readers behave exactly as the platform expects.

## Layout of the repo

```
src/
  tokens.rs      antd-mobile palette, type scale, radii, helpers
  button.rs      Button, ButtonGroup
  layout.rs      Divider, Space, Grid, GridItem, SafeArea, Footer
  display.rs     Avatar, Badge, Tag, Card, Image, Empty, ErrorBlock, Skeleton,
                 NoticeBar, ProgressBar, ProgressCircle, SpinLoading, DotLoading,
                 Ellipsis, WaterMark
  list.rs        List, ListItem, CheckList
  data_entry.rs  Input, TextArea, SearchBar, Checkbox, Radio, Switch, Stepper,
                 Slider, Rate, Selector, Form, FormItem, Picker
  datetime.rs    DatePicker, TimePicker, Calendar
  navigation.rs  NavBar, TabBar, Tabs, SideBar, PageIndicator, Swiper,
                 ImageViewer, PullToRefresh, InfiniteScroll, Dropdown
  panel.rs       Collapse, CollapsePanel, Steps
  overlay.rs     Mask, Popup, CenterPopup, Modal, dialog.*, toast.*, ActionSheet
  extra.rs       Popover, Segmented, Result, ImageUploader, NumberKeyboard,
                 PasscodeInput, IndexBar
themes/antd-mobile.json   light/dark cssVars for the host
examples/gallery          TSX gallery app (nsh.json + App.tsx + test)
```

## Development

```sh
cargo check            # compile the module
cargo test --lib       # token unit tests
cargo fmt --check      # formatting gate (also in CI)
nsh check examples/gallery                # TSX type check of the gallery
nsh test examples/gallery                 # headless render test (nsh/test)
nsh run examples/gallery --target macos   # open the gallery
```

## License

MIT © yipanbo
