//! antd-mobile navigation: `NavBar`, `TabBar`, `Tabs`, `SideBar`,
//! `PageIndicator`, `Swiper`, `ImageViewer`, `PullToRefresh`,
//! `InfiniteScroll`, `Dropdown`.

use nsh_core::element::ImageSrc;
use nsh_core::prelude::*;

use crate::tokens;

// ---------------------------------------------------------------------------
// NavBar
// ---------------------------------------------------------------------------

/// Props of [`NavBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NavBarProps {
    /// Centered title.
    #[prop(default)]
    /// Title text.
    pub title: Prop<Option<SharedString>>,
    /// Draw the `‹` back control (default true).
    #[prop(default = true)]
    /// Draw the back control.
    pub back: Prop<bool>,
    /// Text after the arrow (default `返回`).
    #[prop(default)]
    /// Text after the arrow.
    pub back_text: Prop<Option<SharedString>>,
    /// Trailing text (antd-mobile's `right` slot shortcut).
    #[prop(default)]
    /// Trailing text.
    pub right: Prop<Option<SharedString>>,
}

/// Events of [`NavBar`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NavBarEvent {
    /// The back control was pressed.
    Back,
}

/// antd-mobile `NavBar`: 45pt tall, 17pt semibold title, 1pt bottom hairline.
#[component]
pub fn NavBar(props: NavBarProps, cx: Scope<NavBarEvent>) -> impl IntoElement {
    let mut bar = view()
        .relative()
        .w_full()
        .h(px(tokens::NAV_BAR_HEIGHT))
        .flex_row()
        .items_center()
        .bg(tokens::background())
        .border_b(px(tokens::HAIRLINE))
        .border_color(tokens::border())
        .text_size(px(tokens::FONT_SIZE_9));

    if props.back.get() {
        bar = bar.child(
            view()
                .flex_row()
                .items_center()
                .gap(px(4.0))
                .pl(px(12.0))
                .pr(px(12.0))
                .on_press(move |_: &()| cx.emit(NavBarEvent::Back))
                .child(
                    view()
                        .text_size(px(22.0))
                        .line_height(px(22.0))
                        .text_color(tokens::primary())
                        .child(text("‹")),
                )
                .child(
                    view()
                        .text_size(px(tokens::FONT_SIZE_9))
                        .text_color(tokens::primary())
                        .child(text(
                            props
                                .back_text
                                .get()
                                .unwrap_or_else(|| SharedString::from("返回")),
                        )),
                ),
        );
    }

    bar = bar.child(
        view()
            .flex_1()
            .text_center()
            .font_weight(FontWeight(600))
            .text_color(tokens::text())
            .child(props.title.get().map(|t| text(t).into_element())),
    );

    bar = bar.child(
        view()
            .min_w(px(60.0))
            .pr(px(12.0))
            .items_end()
            .text_size(px(tokens::FONT_SIZE_7))
            .text_color(tokens::primary())
            .child(props.right.get().map(|r| text(r).into_element())),
    );

    view().flex_col().w_full().pt_safe_area().child(bar)
}

// ---------------------------------------------------------------------------
// TabBar
// ---------------------------------------------------------------------------

/// One tab of the [`TabBar`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct TabBarItem {
    /// Stable key.
    pub key: SharedString,
    /// Title text.
    pub title: SharedString,
    /// Leading glyph standing in for antd-mobile's icon.
    #[prop(default)]
    /// Leading glyph.
    pub icon: Option<SharedString>,
    /// Red badge text (or an empty string for a dot).
    #[prop(default)]
    pub badge: Option<SharedString>,
}

/// Props of [`TabBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabBarProps {
    #[prop(default)]
    /// Rows, tabs or steps.
    pub items: Prop<Vec<TabBarItem>>,
    /// Key of the active tab.
    #[prop(default)]
    /// Key of the active item.
    pub active_key: Prop<Option<SharedString>>,
    /// Pad for the home indicator (default true).
    #[prop(default = true)]
    pub safe_area: Prop<bool>,
}

/// Events of [`TabBar`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TabBarEvent {
    /// A tab was pressed.
    #[args(key)]
    /// Emitted when the value changes.
    Change(SharedString),
}

/// antd-mobile `TabBar`: 48pt minimum, 26pt icon over 10pt label, top
/// hairline.
#[component]
pub fn TabBar(props: TabBarProps, cx: Scope<TabBarEvent>) -> impl IntoElement {
    let items = props.items.get();
    let active = props.active_key.get();

    let mut bar = view()
        .flex_row()
        .items_stretch()
        .w_full()
        .min_h(px(tokens::TAB_BAR_HEIGHT))
        .bg(tokens::background())
        .border_t(px(tokens::HAIRLINE))
        .border_color(tokens::border());

    for item in items {
        let key = item.key.clone();
        let is_active = active.as_ref().map(|a| a == &key).unwrap_or(false);
        let mut cell = view()
            .flex_col()
            .items_center()
            .justify_center()
            .flex_1()
            .py(px(4.0))
            .gap(px(2.0))
            .on_press(move |_: &()| cx.emit(TabBarEvent::Change(key.clone())));

        let mut icon = view()
            .relative()
            .h(px(26.0))
            .items_center()
            .justify_center()
            .child(
                view()
                    .text_size(px(22.0))
                    .line_height(px(24.0))
                    .text_color(if is_active {
                        tokens::primary()
                    } else {
                        tokens::text_secondary()
                    })
                    .child(text(item.icon.clone().unwrap_or_else(|| "●".into()))),
            );
        if let Some(badge) = item.badge.clone() {
            icon = icon.child(
                view()
                    .absolute()
                    .top(px(0.0))
                    .right(px(-6.0))
                    .min_w(px(16.0))
                    .h(px(16.0))
                    .px(px(4.0))
                    .rounded_full()
                    .bg(tokens::danger())
                    .items_center()
                    .justify_center()
                    .text_size(px(tokens::FONT_SIZE_1))
                    .text_color(tokens::solid())
                    .child(text(badge)),
            );
        }
        cell = cell.child(icon).child(
            view()
                .text_size(px(tokens::FONT_SIZE_2))
                .text_color(if is_active {
                    tokens::primary()
                } else {
                    tokens::text_secondary()
                })
                .child(text(item.title.clone())),
        );
        bar = bar.child(cell);
    }

    if props.safe_area.get() {
        view().flex_col().w_full().child(bar).pb_safe_area()
    } else {
        bar
    }
}

// ---------------------------------------------------------------------------
// Tabs
// ---------------------------------------------------------------------------

/// One header of a [`Tabs`]; the app renders the active tab's content as
/// `Tabs` children (antd-mobile's `Tab` panes).
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct TabItem {
    /// Stable key.
    pub key: SharedString,
    /// Title text.
    pub title: SharedString,
}

/// Props of [`Tabs`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabsProps {
    #[prop(default)]
    /// Rows, tabs or steps.
    pub items: Prop<Vec<TabItem>>,
    #[prop(default)]
    /// Key of the active item.
    pub active_key: Prop<Option<SharedString>>,
    /// `line` (default) or `capsule` tabs.
    #[prop(default)]
    /// Capsule tabs.
    pub capsule: Prop<bool>,
    /// Content.
    pub children: Prop<Children>,
}

/// Events of [`Tabs`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TabsEvent {
    /// A tab was pressed.
    #[args(key)]
    /// Emitted when the value changes.
    Change(SharedString),
}

/// antd-mobile `Tabs`: a 44pt scrollable header with a 2pt primary ink bar.
#[component]
pub fn Tabs(props: TabsProps, cx: Scope<TabsEvent>) -> impl IntoElement {
    let items = props.items.get();
    let active = props.active_key.get();
    let capsule = props.capsule.get();

    let mut header = view()
        .flex_row()
        .items_center()
        .w_full()
        .h(px(44.0))
        .border_b(px(tokens::HAIRLINE))
        .border_color(tokens::border())
        .overflow_hidden();

    for item in items {
        let key = item.key.clone();
        let is_active = active.as_ref().map(|a| a == &key).unwrap_or(false);

        let label = view()
            .text_size(px(tokens::FONT_SIZE_8))
            .text_color(if is_active {
                tokens::primary()
            } else if capsule {
                tokens::background()
            } else {
                tokens::text()
            })
            .font_weight(if is_active {
                FontWeight(600)
            } else {
                FontWeight(400)
            })
            .child(text(item.title.clone()));

        let mut cell = view()
            .flex_col()
            .items_center()
            .justify_center()
            .h_full()
            .px(px(12.0))
            .on_press(move |_: &()| cx.emit(TabsEvent::Change(key.clone())));

        if capsule {
            cell = cell
                .my(px(8.0))
                .py(px(0.0))
                .rounded(px(40.0))
                .bg(if is_active {
                    tokens::primary()
                } else {
                    AdaptiveColor::TRANSPARENT
                })
                .child(label);
        } else {
            cell = cell
                .gap(px(0.0))
                .child(view().flex_1().items_center().justify_center().child(label))
                .child(
                    view()
                        .h(px(2.0))
                        .w(px(20.0))
                        .rounded(px(1.0))
                        .bg(if is_active {
                            tokens::primary()
                        } else {
                            AdaptiveColor::TRANSPARENT
                        }),
                );
        }
        header = header.child(cell);
    }

    view()
        .flex_col()
        .w_full()
        .child(header)
        .child(props.children)
}

// ---------------------------------------------------------------------------
// SideBar
// ---------------------------------------------------------------------------

/// One entry of a [`SideBar`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct SideBarItem {
    /// Stable key.
    pub key: SharedString,
    /// Title text.
    pub title: SharedString,
    #[prop(default)]
    pub badge: Option<SharedString>,
    #[prop(default)]
    /// Dim to 40% and refuse input.
    pub disabled: bool,
}

/// Props of [`SideBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SideBarProps {
    #[prop(default)]
    /// Rows, tabs or steps.
    pub items: Prop<Vec<SideBarItem>>,
    #[prop(default)]
    /// Key of the active item.
    pub active_key: Prop<Option<SharedString>>,
}

/// Events of [`SideBar`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SideBarEvent {
    #[args(key)]
    /// Emitted when the value changes.
    Change(SharedString),
}

/// antd-mobile `SideBar`: 105pt-wide grey rail; the active row turns white
/// with a 3pt primary bar on its left.
#[component]
pub fn SideBar(props: SideBarProps, cx: Scope<SideBarEvent>) -> impl IntoElement {
    let active = props.active_key.get();
    let mut rail = view()
        .flex_col()
        .w(px(105.0))
        .h_full()
        .bg(tokens::box_fill());

    for item in props.items.get() {
        let key = item.key.clone();
        let is_active = active.as_ref().map(|a| a == &key).unwrap_or(false);
        let disabled = item.disabled;

        let mut row = view()
            .relative()
            .flex_row()
            .items_center()
            .w_full()
            .min_h(px(50.0))
            .py(px(12.0))
            .px(px(12.0))
            .gap(px(8.0))
            .bg(if is_active {
                tokens::background()
            } else {
                AdaptiveColor::TRANSPARENT
            })
            .text_size(px(tokens::FONT_SIZE_6))
            .text_color(if is_active {
                tokens::primary()
            } else {
                tokens::text_secondary()
            })
            .when(disabled, |s| s.opacity(0.4));

        if is_active {
            row = row.child(
                view()
                    .absolute()
                    .top(px(0.0))
                    .left(px(0.0))
                    .w(px(3.0))
                    .h_full()
                    .rounded_r(px(2.0))
                    .bg(tokens::primary()),
            );
        }
        row = row.child(
            view()
                .flex_1()
                .text_size(px(tokens::FONT_SIZE_9))
                .child(text(item.title.clone())),
        );
        if let Some(badge) = item.badge.clone() {
            row = row.child(
                view()
                    .flex_none()
                    .text_size(px(tokens::FONT_SIZE_2))
                    .text_color(tokens::danger())
                    .child(text(badge)),
            );
        }

        if !disabled {
            row = row.on_press(move |_: &()| cx.emit(SideBarEvent::Change(key.clone())));
        }
        rail = rail.child(row);
    }
    rail
}

// ---------------------------------------------------------------------------
// PageIndicator
// ---------------------------------------------------------------------------

/// Props of [`PageIndicator`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PageIndicatorProps {
    #[prop(default = 0)]
    /// Active index.
    pub current: Prop<u16>,
    /// Number of steps or dots.
    pub total: Prop<u16>,
}

/// antd-mobile `PageIndicator`: 6pt dots, the active one 15pt wide.
#[component]
pub fn PageIndicator(props: PageIndicatorProps) -> impl IntoElement {
    let total = props.total.get();
    let current: u16 = props.current.get();
    let mut row = view()
        .flex_row()
        .items_center()
        .justify_center()
        .gap(px(4.0));
    for index in 0..total {
        let active: bool = index == current;
        row = row.child(
            view()
                .h(px(6.0))
                .w(px(if active { 15.0 } else { 6.0 }))
                .rounded_full()
                .bg(if active {
                    tokens::primary()
                } else {
                    tokens::light().opacity(0.6)
                }),
        );
    }
    row
}

// ---------------------------------------------------------------------------
// Swiper
// ---------------------------------------------------------------------------

/// Props of [`Swiper`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SwiperProps {
    /// Slides, as images (antd-mobile's banner use).
    #[prop(default)]
    /// Image URLs.
    pub images: Prop<Vec<SharedString>>,
    /// Controlled slide.
    #[prop(default = 0)]
    /// Active slide index.
    pub index: Prop<u32>,
    /// Height in points (antd-mobile's default is 150).
    #[prop(default = 150.0)]
    /// Height in points.
    pub height: Prop<f32>,
    /// Draw the page dots (default true).
    #[prop(default = true)]
    /// Draw the page dots.
    pub indicator: Prop<bool>,
    #[prop(default)]
    /// Wrap from the last slide to the first.
    pub looping: Prop<bool>,
}

/// Events of [`Swiper`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SwiperEvent {
    #[args(index)]
    /// Emitted when the value changes.
    Change(u32),
}

/// antd-mobile `Swiper`: full-width slides that snap one per swipe.
#[component]
pub fn Swiper(props: SwiperProps, cx: Scope<SwiperEvent>) -> impl IntoElement {
    let images = props.images.get();
    let height = props.height.get();
    let current = signal(props.index.get());

    let mut content = nsh_base::carousel_content();
    if images.is_empty() {
        content = content.child(
            view()
                .h_full()
                .w_full()
                .bg(tokens::box_fill())
                .items_center()
                .justify_center()
                .text_color(tokens::weak())
                .child(text("暂无图片")),
        );
    }
    for image in images {
        content = content.child(
            nsh_base::carousel_item().child(
                nsh_core::element::image(ImageSrc::from(image))
                    .w_full()
                    .h(px(height))
                    .object_fit(nsh_core::ResizeMode::Cover),
            ),
        );
    }

    let dots = view()
        .absolute()
        .bottom(px(8.0))
        .left(px(0.0))
        .w_full()
        .items_center()
        .justify_center()
        .child(
            page_indicator()
                .current(0_u16)
                .total(props.images.get().len() as u16),
        );

    view()
        .flex_col()
        .w_full()
        .h(px(height))
        .relative()
        .overflow_hidden()
        .child(
            nsh_base::carousel()
                .index(move || props.index.get())
                .looping(props.looping)
                .on_change(move |index: &u32| {
                    current.set(*index);
                    cx.emit(SwiperEvent::Change(*index));
                })
                .child(content),
        )
        .when(props.indicator.get(), |s| s.child(dots))
}

// ---------------------------------------------------------------------------
// ImageViewer
// ---------------------------------------------------------------------------

/// Props of [`ImageViewer`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ImageViewerProps {
    #[prop(default)]
    /// Controlled visibility.
    pub visible: Prop<bool>,
    #[prop(default)]
    /// Image URLs.
    pub images: Prop<Vec<SharedString>>,
    #[prop(default)]
    /// Active slide index.
    pub index: Prop<u32>,
}

/// Events of [`ImageViewer`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ImageViewerEvent {
    /// Asked to close.
    Close,
}

/// antd-mobile `ImageViewer`: a black full-screen view with a counter and a
/// close cross.
#[component]
pub fn ImageViewer(props: ImageViewerProps, cx: Scope<ImageViewerEvent>) -> impl IntoElement {
    let images = props.images.get();
    let index = props.index.get() as usize;
    let current = images.get(index).cloned();

    when(
        move || props.visible.get(),
        move || {
            overlay()
                .absolute()
                .top(px(0.0))
                .left(px(0.0))
                .w_full()
                .h_full()
                .z_index(1001)
                .bg(AdaptiveColor::rgb(0x000000, 0x000000))
                .items_center()
                .justify_center()
                .child(
                    view().w_full().h(px(300.0)).child(
                        nsh_core::element::image(match current.clone() {
                            Some(src) => ImageSrc::from(src),
                            None => ImageSrc::from(SharedString::from("")),
                        })
                        .w_full()
                        .h_full()
                        .object_fit(nsh_core::ResizeMode::Contain),
                    ),
                )
                .child(
                    view()
                        .absolute()
                        .top(px(0.0))
                        .right(px(0.0))
                        .p(px(16.0))
                        .text_size(px(24.0))
                        .text_color(tokens::solid())
                        .on_press(move |_: &()| cx.emit(ImageViewerEvent::Close))
                        .child(text("×")),
                )
                .child(
                    view()
                        .absolute()
                        .bottom(px(32.0))
                        .left(px(0.0))
                        .w_full()
                        .text_center()
                        .text_size(px(tokens::FONT_SIZE_7))
                        .text_color(tokens::solid())
                        .child(text(format!("{} / {}", index + 1, images.len()))),
                )
        },
    )
}

// ---------------------------------------------------------------------------
// PullToRefresh
// ---------------------------------------------------------------------------

/// Props of [`PullToRefresh`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PullToRefreshProps {
    /// Shows the spinner row while true.
    #[prop(default)]
    /// Show the spinner row.
    pub refreshing: Prop<bool>,
    /// Hint text while idle (default `下拉刷新`).
    #[prop(default)]
    /// Hint while idle.
    pub pulling_text: Prop<Option<SharedString>>,
    /// Content.
    pub children: Prop<Children>,
}

/// antd-mobile `PullToRefresh`: a 60pt status row above the content.
///
/// The row is driven by `refreshing`; a pull gesture is not implemented in
/// this version, so an app refreshes from its own control.
#[component]
pub fn PullToRefresh(props: PullToRefreshProps) -> impl IntoElement {
    let row = view().h(px(60.0)).w_full().items_center().justify_center();

    view()
        .flex_col()
        .w_full()
        .child(if props.refreshing.get() {
            row.child(
                view()
                    .flex_row()
                    .items_center()
                    .gap(px(8.0))
                    .text_size(px(tokens::FONT_SIZE_6))
                    .text_color(tokens::weak())
                    .child(
                        view()
                            .size(px(16.0))
                            .rounded_full()
                            .border(px(2.0))
                            .border_color(tokens::weak().opacity(0.25))
                            .border_t_color(tokens::weak())
                            .animate_spin(),
                    )
                    .child(text("加载中…")),
            )
        } else {
            row.child(
                view()
                    .text_size(px(tokens::FONT_SIZE_6))
                    .text_color(tokens::weak())
                    .child(text(
                        props
                            .pulling_text
                            .get()
                            .unwrap_or_else(|| SharedString::from("下拉刷新")),
                    )),
            )
        })
        .child(props.children)
}

// ---------------------------------------------------------------------------
// InfiniteScroll
// ---------------------------------------------------------------------------

/// Props of [`InfiniteScroll`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct InfiniteScrollProps {
    /// More rows are on the way.
    #[prop(default)]
    /// Show the spinner and refuse input.
    pub loading: Prop<bool>,
    /// No more rows.
    #[prop(default)]
    /// No more rows.
    pub finished: Prop<bool>,
    /// Content.
    pub children: Prop<Children>,
}

/// Events of [`InfiniteScroll`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InfiniteScrollEvent {
    /// Ask for the next page.
    LoadMore,
}

/// antd-mobile `InfiniteScroll`: a 50pt footer that reads 加载中 / 没有更多了
/// and asks for the next page when pressed.
#[component]
pub fn InfiniteScroll(
    props: InfiniteScrollProps,
    cx: Scope<InfiniteScrollEvent>,
) -> impl IntoElement {
    let loading = props.loading.get();
    let finished = props.finished.get();
    let label = if loading {
        "加载中…".to_string()
    } else if finished {
        "没有更多了".to_string()
    } else {
        "上拉加载更多".to_string()
    };

    view().flex_col().w_full().child(props.children).child(
        view()
            .h(px(50.0))
            .w_full()
            .items_center()
            .justify_center()
            .text_size(px(tokens::FONT_SIZE_6))
            .text_color(tokens::weak())
            .when(!loading && !finished, |s| {
                s.on_press(move |_: &()| cx.emit(InfiniteScrollEvent::LoadMore))
            })
            .child(text(label)),
    )
}

// ---------------------------------------------------------------------------
// Dropdown
// ---------------------------------------------------------------------------

/// One option of a [`Dropdown`] menu.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct DropdownOption {
    /// Stable key.
    pub key: SharedString,
    /// Draw the percent text.
    pub text: SharedString,
}

/// One menu of a [`Dropdown`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct DropdownItem {
    /// Stable key.
    pub key: SharedString,
    /// Title text.
    pub title: SharedString,
    #[prop(default)]
    /// Selectable options.
    pub options: Vec<DropdownOption>,
}

/// Props of [`Dropdown`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownProps {
    #[prop(default)]
    /// Rows, tabs or steps.
    pub items: Prop<Vec<DropdownItem>>,
    /// Chosen option per menu key.
    #[prop(default)]
    /// Current value.
    pub value: Prop<Vec<SharedString>>,
}

/// Events of [`Dropdown`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DropdownEvent {
    /// A menu was opened or closed.
    #[args(key)]
    /// Emitted when the trigger is pressed.
    Toggle(SharedString),
    /// An option was chosen.
    #[args(menu, value)]
    /// Emitted when a row is chosen.
    Select(SharedString, SharedString),
}

/// antd-mobile `Dropdown`: 48pt titles over a white option panel.
#[component]
pub fn Dropdown(props: DropdownProps, cx: Scope<DropdownEvent>) -> impl IntoElement {
    let items = props.items.get();
    let chosen = props.value.get();
    let open = signal(Option::<SharedString>::None);

    let mut header = view()
        .flex_row()
        .items_center()
        .w_full()
        .h(px(48.0))
        .bg(tokens::background())
        .border_b(px(tokens::HAIRLINE))
        .border_color(tokens::border());

    for item in items.clone() {
        let key = item.key.clone();
        let is_open = open.get().as_ref().map(|k| k == &key).unwrap_or(false);
        header = header.child(
            view()
                .flex_row()
                .items_center()
                .justify_center()
                .flex_1()
                .h_full()
                .gap(px(4.0))
                .on_press(move |_: &()| {
                    let next = if is_open { None } else { Some(key.clone()) };
                    open.set(next);
                    cx.emit(DropdownEvent::Toggle(key.clone()));
                })
                .child(
                    view()
                        .text_size(px(tokens::FONT_SIZE_7))
                        .text_color(if is_open {
                            tokens::primary()
                        } else {
                            tokens::text()
                        })
                        .child(text(item.title.clone())),
                )
                .child(
                    view()
                        .text_size(px(tokens::FONT_SIZE_3))
                        .text_color(tokens::light())
                        .child(text(if is_open { "▴" } else { "▾" })),
                ),
        );
    }

    let panel = when(
        move || open.get().is_some(),
        move || {
            let menu_key = open.get().unwrap_or_default();
            let options = items
                .iter()
                .find(|i| i.key == menu_key)
                .map(|i| i.options.clone())
                .unwrap_or_default();
            let mut panel = view()
                .flex_col()
                .w_full()
                .bg(tokens::background())
                .border_b(px(tokens::HAIRLINE))
                .border_color(tokens::border());
            let chosen_for_menu = chosen.clone();
            for option in options {
                let option_key = option.key.clone();
                let menu = menu_key.clone();
                let checked = chosen_for_menu.iter().any(|c| c == &option_key);
                panel = panel.child(
                    view()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .px(px(12.0))
                        .py(px(12.0))
                        .text_size(px(tokens::FONT_SIZE_7))
                        .text_color(if checked {
                            tokens::primary()
                        } else {
                            tokens::text()
                        })
                        .on_press(move |_: &()| {
                            open.set(None);
                            cx.emit(DropdownEvent::Select(menu.clone(), option_key.clone()));
                        })
                        .child(text(option.text.clone()))
                        .child(
                            view()
                                .text_size(px(tokens::FONT_SIZE_7))
                                .text_color(tokens::primary())
                                .child(if checked {
                                    Some(text("✓").into_element())
                                } else {
                                    None
                                }),
                        ),
                );
            }
            panel
        },
    );

    view().flex_col().w_full().child(header).child(panel)
}
