# 组件清单 · Component list

antd-mobile **v5.43** 对照。`注册` 表示已在 `#[native_module("nsh-antd-mobile")]` 中注册、Rust 与 TSX 均可用。

## 按钮 Button

| 组件 | antd-mobile | 关键属性 | 注册 |
|---|---|---|---|
| `Button` | `Button` | `color`(default/primary/success/warning/danger) `fill`(solid/outline/none) `size`(mini/small/middle/large) `shape`(default/rounded/rectangular) `block` `disabled` `loading` `label` | ✅ |
| `ButtonGroup` | — | 横向分组容器 | ✅ |

## 布局 Layout

| 组件 | antd-mobile | 关键属性 | 注册 |
|---|---|---|---|
| `Divider` | `Divider` | `vertical` `content` `contentPosition`(left/center/right) | ✅ |
| `Space` | `Space` | `direction` `gap`(默认 8) `align` `justify` `wrap` `block` | ✅ |
| `Grid` | `Grid` | `columns`(默认 4) `gap` | ✅ |
| `GridItem` | `Grid.Item` | `span` | ✅ |
| `SafeArea` | `SafeArea` | `position`(top/bottom) `multiple` | ✅ |
| `Footer` | `Footer` | `label` `content` `chips` `links` | ✅ |

## 数据展示 Data display

| 组件 | antd-mobile | 关键属性 | 注册 |
|---|---|---|---|
| `Avatar` | `Avatar` | `src` `name` `size`(44) `radius`(4) | ✅ |
| `Badge` | `Badge` | `content` `dot` `color` `bordered` | ✅ |
| `Tag` | `Tag` | `color`(default/primary/success/warning/danger) `fill`(solid/outline) `round` | ✅ |
| `Card` | `Card` | `title` `extra` `headerDivider` | ✅ |
| `Image` | `Image` | `src` `width` `height` `radius`(8) `fit`(fill/cover/contain) | ✅ |
| `Empty` | `Empty` | `description` `image` | ✅ |
| `ErrorBlock` | `ErrorBlock` | `status`(default/disconnected/empty/busy) `title` `description` `fullPage` | ✅ |
| `Skeleton` | `Skeleton` | `title` `rows`(3) `animated` | ✅ |
| `NoticeBar` | `NoticeBar` | `color`(default/alert/error/info/success) `icon` `extra` `content` `wrap` | ✅ |
| `ProgressBar` | `ProgressBar` | `percent` `rounded` `trackWidth`(8) `text` | ✅ |
| `ProgressCircle` | `ProgressCircle` | `percent` `size`(50) | ✅ |
| `SpinLoading` | `SpinLoading` | `size`(32) `white` | ✅ |
| `DotLoading` | `DotLoading` | `color` | ✅ |
| `Ellipsis` | `Ellipsis` | `content` `rows` | ✅ |
| `WaterMark` | `WaterMark` | `content` `children` | ✅ |

## 列表 List

| 组件 | antd-mobile | 关键属性 | 注册 |
|---|---|---|---|
| `List` | `List` | `header` `mode`(default/card) | ✅ |
| `ListItem` | `List.Item` | `title` `description` `prefix` `extra` `arrow` `disabled`，事件 `Press` | ✅ |
| `CheckList` | `CheckList` | `items` `value` `single` `header`，事件 `Change(Vec)` | ✅ |

## 数据录入 Data entry

| 组件 | antd-mobile | 关键属性 | 注册 |
|---|---|---|---|
| `Input` | `Input` | `value` `placeholder` `masked` `disabled` `alignRight` | ✅ |
| `TextArea` | `TextArea` | `value` `placeholder` `rows`(3) `showCount` `maxLength`(140) | ✅ |
| `SearchBar` | `SearchBar` | `value` `placeholder` `showCancel` | ✅ |
| `Checkbox` | `Checkbox` | `label` `checked` `indeterminate` `disabled` `block` | ✅ |
| `Radio` | `Radio` | `label` `checked` `disabled` | ✅ |
| `Switch` | `Switch` | `checked` `disabled` `loading` `android` | ✅ |
| `Stepper` | `Stepper` | `value` `min` `max` `step` `digits` `disabled` | ✅ |
| `Slider` | `Slider` | `value` `min` `max` `step` `ticks` `disabled` | ✅ |
| `Rate` | `Rate` | `value` `count`(5) `readonly` `allowHalf` | ✅ |
| `Selector` | `Selector` | `options` `value` `multiple` `columns`(3) | ✅ |
| `Form` | `Form` | `layout`(horizontal/vertical) | ✅ |
| `FormItem` | `Form.Item` | `label` `required` `help` `error` `vertical` | ✅ |
| `Picker` | `Picker` | `columns` `value` `visible` `title`，事件 `VisibleChange/Confirm/Cancel` | ✅ |

## 日期时间 Date & time

| 组件 | antd-mobile | 关键属性 | 注册 |
|---|---|---|---|
| `DatePicker` | `DatePicker` | `visible` `value`(YYYY-MM-DD) `title` `minYear` `maxYear`，事件 `Confirm/VisibleChange/Cancel` | ✅ |
| `TimePicker` | `TimePicker` | `visible` `value`(HH:mm) `title` `minuteStep`，事件 `Confirm/VisibleChange/Cancel` | ✅ |
| `Calendar` | `Calendar` | `value` `month` `showHeader`，事件 `Select/MonthChange` | ✅ |

## 导航 Navigation

| 组件 | antd-mobile | 关键属性 | 注册 |
|---|---|---|---|
| `NavBar` | `NavBar` | `title` `back` `backText` `right`，事件 `Back` | ✅ |
| `TabBar` | `TabBar` | `items` `activeKey` `safeArea`，事件 `Change` | ✅ |
| `Tabs` | `Tabs` / `CapsuleTabs` | `items` `activeKey` `capsule`，事件 `Change` | ✅ |
| `SideBar` | `SideBar` | `items` `activeKey`，事件 `Change` | ✅ |
| `PageIndicator` | `PageIndicator` | `total` `current` | ✅ |
| `Swiper` | `Swiper` | `images` `index` `height`(150) `indicator` `looping`，事件 `Change` | ✅ |
| `ImageViewer` | `ImageViewer` | `visible` `images` `index`，事件 `Close` | ✅ |
| `PullToRefresh` | `PullToRefresh` | `refreshing` `pullingText` | ✅ |
| `InfiniteScroll` | `InfiniteScroll` | `loading` `finished`，事件 `LoadMore` | ✅ |
| `Dropdown` | `Dropdown` | `items` `value`，事件 `Toggle/Select` | ✅ |

## 面板 Panels

| 组件 | antd-mobile | 关键属性 | 注册 |
|---|---|---|---|
| `Collapse` | `Collapse` | 子项容器 | ✅ |
| `CollapsePanel` | `Collapse.Panel` | `title` `expanded` `disabled`，事件 `Toggle` | ✅ |
| `Steps` | `Steps` | `current` `direction`(horizontal/vertical) `items` | ✅ |

## 浮层与反馈 Overlays & feedback

| 组件 | antd-mobile | 关键属性 | 注册 |
|---|---|---|---|
| `Mask` | `Mask` | `opacity`(0.55) `fullScreen`，事件 `Press` | ✅ |
| `Popup` | `Popup` | `visible` `position`(bottom/top/left/right) `radius`(8) `closable` `maskClosable`，事件 `VisibleChange/Close` | ✅ |
| `CenterPopup` | `CenterPopup` | `visible` `maskClosable`，事件 `MaskPress` | ✅ |
| `Modal` | `Modal` | `visible` `title` `content` `simple` `showClose`，事件 `VisibleChange/Confirm/Cancel` | ✅ |
| `ActionSheet` | `ActionSheet` | `visible` `extra` `actions` `cancelText`，事件 `Select/VisibleChange/Cancel` | ✅ |
| `DialogHost` + `dialog.*` | `Dialog` | `dialog.alert/confirm/show/clear`，`DialogOptions{title,content,confirmText,cancelText,confirm}` | ✅ |
| `ToastHost` + `toast.*` | `Toast` | `toast.show/success/fail/showLoading/showWith/clear`，`ToastOptions{content,icon,duration}` | ✅ |

## 其他 Extra

| 组件 | antd-mobile | 关键属性 | 注册 |
|---|---|---|---|
| `Popover` | `Popover` | `visible` `actions` `above`，事件 `Select/Toggle` | ✅ |
| `Segmented` | `Segmented` | `options` `value` `block`，事件 `Change` | ✅ |
| `Result` | `Result` | `status`(success/warning/info/error/waiting) `title` `description` | ✅ |
| `ImageUploader` | `ImageUploader` | `files` `size`(80) `maxCount`，事件 `Upload/Remove` | ✅ |
| `NumberKeyboard` | `NumberKeyboard` | `visible` `title` `decimal` `confirmText` `hideConfirm`，事件 `Input/Delete/Confirm` | ✅ |
| `PasscodeInput` | `PasscodeInput` | `length`(6) `value` `underline`，事件 `Input/Delete` | ✅ |
| `IndexBar` | `IndexBar` | `items` `active`，事件 `Select` | ✅ |

## 尚未实现 Not yet in v0.1

| antd-mobile | 说明 |
|---|---|
| `Cascader` / `CascadePicker` / `CascadePickerView` | 级联选择，可用 `Picker` 多列近似 |
| `TreeSelect` | 树形选择 |
| `PickerView` | 纯视图版滚轮选择 |
| `CalendarPicker` / `CalendarPickerView` | 日历选择（`Calendar` 已提供月网格） |
| `VirtualInput` | 虚拟键盘输入框（`NumberKeyboard` + `Input` 可组合） |
| `SwipeAction` | 滑动操作，需宿主手势支持 |
| `ScrollMask` / `AutoCenter` / `FloatingBubble` / `FloatingPanel` | 滚动与浮层辅助 |
| `ConfigProvider` | 全局配置，当前由 token 表统一 |
| `JumboTabs` / `CapsuleTabs` | 用 `Tabs` 的 `capsule` 形态 |
| `ResultPage` | `Result` 已覆盖内容部分 |
| `Modal.confirm` / `Modal.alert` | 用 `dialog.confirm` / `dialog.alert` |
| `Image` 的 `ImageViewer` 组合、`ImageViewer.Multi` | `Image` 与 `ImageViewer` 可组合使用 |

## 与 antd-mobile 有意的差异

| 位置 | 差异 | 原因 |
|---|---|---|
| `PullToRefresh` | 状态行由 `refreshing` 驱动，不拦截下拉手势 | 手势归宿主滚动视图 |
| `Swiper` | 接受图片列表 | antd-mobile 的 banner 场景；任意内容用 `nsh/base` `Carousel` |
| `ProgressCircle` | 用边框分段近似圆环 | 无 canvas，避免引入渲染器 |
| `WaterMark` | 平铺文字水印，不支持图片水印 | 同上 |
| `DatePicker` / `TimePicker` | 分列点选，非滚轮 | 滚轮需宿主滚轮吸附；交互结果一致 |
| `Tabs` | 内容由应用根据 `activeKey` 渲染 | 子组件无法在父级过滤，保持受控语义 |
