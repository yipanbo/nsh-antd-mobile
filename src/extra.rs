//! Remaining antd-mobile surfaces: `Popover`, `Segmented`, `Result`,
//! `ImageUploader`, `NumberKeyboard`, `PasscodeInput`, `IndexBar`.

use nsh_core::element::ImageSrc;
use nsh_core::prelude::*;

use crate::tokens;

// ---------------------------------------------------------------------------
// Popover
// ---------------------------------------------------------------------------

/// One row of a [`Popover`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct PopoverAction {
    /// Stable key.
    pub key: SharedString,
    /// Draw the percent text.
    pub text: SharedString,
    /// Leading glyph (antd-mobile uses an icon).
    #[prop(default)]
    /// Leading glyph.
    pub icon: Option<SharedString>,
    /// One disabled row above the rest (put it last).
    #[prop(default)]
    /// Dim to 40% and refuse input.
    pub disabled: bool,
}

/// Props of [`Popover`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PopoverProps {
    #[prop(default)]
    /// Controlled visibility.
    pub visible: Prop<bool>,
    #[prop(default)]
    /// Action rows.
    pub actions: Prop<Vec<PopoverAction>>,
    /// Which way the card hangs: `below` (default) or `above`.
    #[prop(default)]
    /// Hang the card above the trigger.
    pub above: Prop<bool>,
    /// Content.
    pub children: Prop<Children>,
}

/// Events of [`Popover`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PopoverEvent {
    /// An action was chosen.
    #[args(key)]
    /// Emitted when a row is chosen.
    Select(SharedString),
    /// The trigger was pressed; the app flips `visible`.
    Toggle,
}

/// antd-mobile `Popover`: a white 8pt-radius card with a small arrow above
/// 40pt action rows.
#[component]
pub fn Popover(props: PopoverProps, cx: Scope<PopoverEvent>) -> impl IntoElement {
    let above = props.above.get();
    let mut card = view()
        .absolute()
        .left(px(0.0))
        .min_w(px(120.0))
        .flex_col()
        .rounded(px(tokens::RADIUS_S))
        .bg(tokens::background())
        .border(px(tokens::HAIRLINE))
        .border_color(tokens::border())
        .shadow_lg()
        .overflow_hidden();

    card = if above {
        card.bottom(px(36.0))
    } else {
        card.top(px(36.0))
    };

    for action in props.actions.get() {
        let key = action.key.clone();
        let disabled = action.disabled;
        card = card.child(
            view()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .px(px(12.0))
                .h(px(40.0))
                .text_size(px(tokens::FONT_SIZE_7))
                .text_color(tokens::text())
                .when(disabled, |s| {
                    s.border_t(px(tokens::HAIRLINE))
                        .border_color(tokens::border())
                })
                .on_press(move |_: &()| {
                    if !disabled {
                        cx.emit(PopoverEvent::Select(key.clone()));
                    }
                })
                .child(action.icon.clone().map(|icon| {
                    view()
                        .text_size(px(tokens::FONT_SIZE_8))
                        .text_color(tokens::weak())
                        .child(text(icon))
                        .into_element()
                }))
                .child(text(action.text.clone())),
        );
    }

    view()
        .relative()
        .child(
            view()
                .on_press(move |_: &()| cx.emit(PopoverEvent::Toggle))
                .child(props.children),
        )
        .when(props.visible.get(), |s| s.child(card))
}

// ---------------------------------------------------------------------------
// Segmented
// ---------------------------------------------------------------------------

/// One segment.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct SegmentedOption {
    /// Current value.
    pub value: SharedString,
    /// Label text.
    pub label: SharedString,
    #[prop(default)]
    /// Dim to 40% and refuse input.
    pub disabled: bool,
}

/// Props of [`Segmented`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SegmentedProps {
    #[prop(default)]
    /// Selectable options.
    pub options: Prop<Vec<SegmentedOption>>,
    #[prop(default)]
    /// Current value.
    pub value: Prop<Option<SharedString>>,
    /// Stretch to the full width (default true).
    #[prop(default = true)]
    /// Fill the available width.
    pub block: Prop<bool>,
}

/// Events of [`Segmented`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SegmentedEvent {
    #[args(value)]
    /// Emitted when the value changes.
    Change(SharedString),
}

/// antd-mobile `Segmented`: a grey pill holding white 4pt-radius segments.
#[component]
pub fn Segmented(props: SegmentedProps, cx: Scope<SegmentedEvent>) -> impl IntoElement {
    let active = props.value.get();
    let mut rail = view()
        .flex_row()
        .items_center()
        .gap(px(4.0))
        .p(px(4.0))
        .rounded(px(tokens::RADIUS_S))
        .bg(tokens::box_fill());

    if props.block.get() {
        rail = rail.w_full();
    }

    for option in props.options.get() {
        let value = option.value.clone();
        let is_active = active.as_ref().map(|a| a == &value).unwrap_or(false);
        let disabled = option.disabled;
        rail = rail.child(
            view()
                .flex_1()
                .h(px(28.0))
                .items_center()
                .justify_center()
                .rounded(px(tokens::RADIUS_S))
                .bg(if is_active {
                    tokens::background()
                } else {
                    AdaptiveColor::TRANSPARENT
                })
                .when(is_active, |s| s.shadow_sm())
                .text_size(px(tokens::FONT_SIZE_5))
                .text_color(if is_active {
                    tokens::text()
                } else {
                    tokens::text_secondary()
                })
                .when(disabled, |s| s.opacity(0.4))
                .on_press(move |_: &()| {
                    if !disabled {
                        cx.emit(SegmentedEvent::Change(value.clone()));
                    }
                })
                .child(text(option.label.clone())),
        );
    }
    rail
}

// ---------------------------------------------------------------------------
// Result
// ---------------------------------------------------------------------------

/// Kind of a [`Result`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ResultStatus {
    #[default]
    Success,
    Warning,
    Info,
    Error,
    Waiting,
}

/// Props of [`Result`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ResultProps {
    #[prop(default)]
    /// Kind of result or error.
    pub status: Prop<ResultStatus>,
    #[prop(default)]
    /// Title text.
    pub title: Prop<Option<SharedString>>,
    #[prop(default)]
    /// Second line of text.
    pub description: Prop<Option<SharedString>>,
    /// Content.
    pub children: Prop<Children>,
}

fn status_glyph(status: ResultStatus) -> (&'static str, AdaptiveColor) {
    match status {
        ResultStatus::Success => ("✓", tokens::success()),
        ResultStatus::Warning => ("!", tokens::warning()),
        ResultStatus::Info => ("i", tokens::primary()),
        ResultStatus::Error => ("✕", tokens::danger()),
        ResultStatus::Waiting => ("…", tokens::weak()),
    }
}

/// antd-mobile `Result`: a 64pt tinted status disc over a 20pt title.
#[component]
pub fn Result(props: ResultProps) -> impl IntoElement {
    let (glyph, color) = status_glyph(props.status.get());
    view()
        .flex_col()
        .items_center()
        .w_full()
        .px(px(24.0))
        .py(px(32.0))
        .child(
            view()
                .size(px(64.0))
                .rounded_full()
                .bg(color.opacity(0.1))
                .items_center()
                .justify_center()
                .child(
                    view()
                        .size(px(40.0))
                        .rounded_full()
                        .bg(color)
                        .items_center()
                        .justify_center()
                        .text_size(px(22.0))
                        .text_color(tokens::solid())
                        .child(text(glyph)),
                ),
        )
        .child(
            view()
                .mt(px(16.0))
                .text_size(px(tokens::FONT_SIZE_10))
                .font_weight(FontWeight(600))
                .text_color(tokens::text())
                .child(props.title.get().map(|t| text(t).into_element())),
        )
        .child(
            view()
                .mt(px(8.0))
                .text_center()
                .text_size(px(tokens::FONT_SIZE_7))
                .text_color(tokens::text_secondary())
                .child(props.description.get().map(|d| text(d).into_element())),
        )
        .child(view().mt(px(24.0)).w_full().child(props.children))
}

// ---------------------------------------------------------------------------
// ImageUploader
// ---------------------------------------------------------------------------

/// One uploaded file.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct UploadFile {
    pub url: SharedString,
}

/// Props of [`ImageUploader`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ImageUploaderProps {
    #[prop(default)]
    /// Uploaded files.
    pub files: Prop<Vec<UploadFile>>,
    /// Tile edge in points (default 80).
    #[prop(default = 80.0)]
    /// Size step.
    pub size: Prop<f32>,
    /// Maximum tiles including the plus (default 0 = no limit).
    #[prop(default)]
    /// Maximum tiles.
    pub max_count: Prop<usize>,
}

/// Events of [`ImageUploader`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ImageUploaderEvent {
    /// The plus tile was pressed.
    Upload,
    /// The `×` on a tile was pressed.
    #[args(url)]
    /// Emitted when a tile is removed.
    Remove(SharedString),
}

/// antd-mobile `ImageUploader`: 80pt rounded tiles with a grey plus tile.
#[component]
pub fn ImageUploader(props: ImageUploaderProps, cx: Scope<ImageUploaderEvent>) -> impl IntoElement {
    let size = props.size.get();
    let files = props.files.get();
    let max_count = props.max_count.get();
    let can_add = max_count == 0 || files.len() < max_count;

    let mut grid = view().flex_row().flex_wrap().gap(px(8.0));
    for file in files {
        let url = file.url.clone();
        grid = grid.child(
            view()
                .relative()
                .size(px(size))
                .rounded(px(tokens::RADIUS_S))
                .overflow_hidden()
                .bg(tokens::box_fill())
                .child(
                    nsh_core::element::image(ImageSrc::from(file.url))
                        .w_full()
                        .h_full()
                        .object_fit(nsh_core::ResizeMode::Cover),
                )
                .child(
                    view()
                        .absolute()
                        .top(px(0.0))
                        .right(px(0.0))
                        .size(px(18.0))
                        .rounded_full()
                        .bg(tokens::text().opacity(0.5))
                        .items_center()
                        .justify_center()
                        .text_size(px(tokens::FONT_SIZE_4))
                        .text_color(tokens::solid())
                        .on_press(move |_: &()| cx.emit(ImageUploaderEvent::Remove(url.clone())))
                        .child(text("×")),
                ),
        );
    }

    if can_add {
        grid = grid.child(
            view()
                .size(px(size))
                .rounded(px(tokens::RADIUS_S))
                .bg(tokens::box_fill())
                .items_center()
                .justify_center()
                .on_press(move |_: &()| cx.emit(ImageUploaderEvent::Upload))
                .child(
                    view()
                        .text_size(px(28.0))
                        .line_height(px(28.0))
                        .text_color(tokens::light())
                        .child(text("+")),
                ),
        );
    }
    grid
}

// ---------------------------------------------------------------------------
// NumberKeyboard
// ---------------------------------------------------------------------------

/// Props of [`NumberKeyboard`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NumberKeyboardProps {
    #[prop(default)]
    /// Controlled visibility.
    pub visible: Prop<bool>,
    #[prop(default)]
    /// Title text.
    pub title: Prop<Option<SharedString>>,
    /// Decimal key instead of a blank cell (default false).
    #[prop(default)]
    /// Offer a decimal key.
    pub decimal: Prop<bool>,
    #[prop(default)]
    /// Text of the confirming key.
    pub confirm_text: Prop<Option<SharedString>>,
    /// Hide the confirm key (default false).
    #[prop(default)]
    /// Hide the confirm key.
    pub hide_confirm: Prop<bool>,
}

/// Events of [`NumberKeyboard`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NumberKeyboardEvent {
    /// A digit was pressed.
    #[args(key)]
    /// Emitted when a key is pressed.
    Input(SharedString),
    /// Emitted when the delete key is pressed.
    Delete,
    /// The confirm key was pressed.
    Confirm,
}

const KEYS: [[&str; 3]; 4] = [
    ["1", "2", "3"],
    ["4", "5", "6"],
    ["7", "8", "9"],
    ["", "0", "⌫"],
];

/// antd-mobile `NumberKeyboard`: a grey keypad with 48pt white keys.
#[component]
pub fn NumberKeyboard(
    props: NumberKeyboardProps,
    cx: Scope<NumberKeyboardEvent>,
) -> impl IntoElement {
    if !props.visible.get() {
        return view().into_element();
    }

    let decimal = props.decimal.get();
    let hide_confirm = props.hide_confirm.get();

    let mut body = view()
        .flex_col()
        .w_full()
        .bg(tokens::box_fill())
        .p(px(8.0))
        .gap(px(6.0));

    if let Some(title) = props.title.get() {
        body = body.child(
            view()
                .h(px(28.0))
                .items_center()
                .justify_center()
                .text_size(px(tokens::FONT_SIZE_5))
                .text_color(tokens::weak())
                .child(text(title)),
        );
    }

    let mut number = view().flex_col().flex_1().gap(px(6.0));
    for line in KEYS {
        let mut row = view().flex_row().w_full().gap(px(6.0));
        for key in line {
            if key.is_empty() {
                if decimal {
                    row = row.child(
                        view()
                            .flex_1()
                            .h(px(48.0))
                            .rounded(px(tokens::RADIUS_S))
                            .bg(tokens::background())
                            .items_center()
                            .justify_center()
                            .text_size(px(20.0))
                            .text_color(tokens::text())
                            .on_press(move |_: &()| {
                                cx.emit(NumberKeyboardEvent::Input(SharedString::from(".")))
                            })
                            .child(text(".")),
                    );
                } else {
                    row = row.child(view().flex_1().h(px(48.0)));
                }
                continue;
            }
            let key = key.to_string();
            let label = key.clone();
            let is_delete = key == "⌫";
            row = row.child(
                view()
                    .flex_1()
                    .h(px(48.0))
                    .rounded(px(tokens::RADIUS_S))
                    .bg(tokens::background())
                    .items_center()
                    .justify_center()
                    .text_size(px(if is_delete { 18.0 } else { 20.0 }))
                    .text_color(tokens::text())
                    .on_press(move |_: &()| {
                        if is_delete {
                            cx.emit(NumberKeyboardEvent::Delete);
                        } else {
                            cx.emit(NumberKeyboardEvent::Input(SharedString::from(key.clone())));
                        }
                    })
                    .child(text(label.clone())),
            );
        }
        number = number.child(row);
    }

    body = body.child(
        view()
            .flex_row()
            .w_full()
            .gap(px(6.0))
            .h(px(48.0))
            .child(number)
            .when(!hide_confirm, |s| {
                s.child(
                    view()
                        .w(px(90.0))
                        .h_full()
                        .rounded(px(tokens::RADIUS_S))
                        .bg(tokens::primary())
                        .items_center()
                        .justify_center()
                        .text_size(px(tokens::FONT_SIZE_8))
                        .text_color(tokens::solid())
                        .on_press(move |_: &()| cx.emit(NumberKeyboardEvent::Confirm))
                        .child(text(
                            props
                                .confirm_text
                                .get()
                                .unwrap_or_else(|| SharedString::from("完成")),
                        )),
                )
            }),
    );

    overlay()
        .absolute()
        .bottom(px(0.0))
        .left(px(0.0))
        .w_full()
        .z_index(999)
        .child(view().w_full().pb_safe_area().child(body))
        .into_element()
}

// ---------------------------------------------------------------------------
// PasscodeInput
// ---------------------------------------------------------------------------

/// Props of [`PasscodeInput`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PasscodeInputProps {
    /// How many digits (default 6).
    #[prop(default = 6)]
    /// How many digits.
    pub length: Prop<usize>,
    /// Digits entered so far.
    #[prop(default)]
    /// Current value.
    pub value: Prop<SharedString>,
    /// Underline instead of boxes (default false).
    #[prop(default)]
    /// Draw underlines instead of cells.
    pub underline: Prop<bool>,
}

/// Events of [`PasscodeInput`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PasscodeInputEvent {
    /// A digit was pressed on the attached keypad.
    #[args(key)]
    /// Emitted when a key is pressed.
    Input(SharedString),
    /// Emitted when the delete key is pressed.
    Delete,
}

/// antd-mobile `PasscodeInput`: 40pt cells, the current one with a primary
/// caret; the numeric keypad is drawn beneath it.
#[component]
pub fn PasscodeInput(props: PasscodeInputProps, cx: Scope<PasscodeInputEvent>) -> impl IntoElement {
    let length = props.length.get();
    let value = props.value.get();
    let digits: Vec<char> = value.chars().collect();
    let underline = props.underline.get();

    let mut cells = view().flex_row().w_full().justify_between();
    for index in 0..length {
        let filled = digits.get(index).copied();
        let is_current = index == digits.len();
        let cell = view()
            .h(px(40.0))
            .flex_1()
            .items_center()
            .justify_center()
            .text_size(px(tokens::FONT_SIZE_10))
            .text_color(tokens::text());

        let cell = if underline {
            cell.border_b(px(1.0)).border_color(if is_current {
                tokens::primary()
            } else {
                tokens::border()
            })
        } else {
            cell.rounded(px(tokens::RADIUS_S))
                .bg(tokens::box_fill())
                .m(px(2.0))
        };

        cells = cells.child(cell.child(match filled {
            Some(digit) => text(format!("{}", digit)),
            None => {
                if is_current {
                    text("|")
                } else {
                    text("")
                }
            }
        }));
    }

    let mut keypad = view().flex_col().w_full().mt(px(24.0)).gap(px(6.0));
    for line in KEYS {
        let mut row = view().flex_row().w_full().gap(px(6.0));
        for key in line {
            if key.is_empty() {
                row = row.child(view().flex_1().h(px(48.0)));
                continue;
            }
            let key = key.to_string();
            let label = key.clone();
            let is_delete = key == "⌫";
            row = row.child(
                view()
                    .flex_1()
                    .h(px(48.0))
                    .rounded(px(tokens::RADIUS_S))
                    .bg(tokens::box_fill())
                    .items_center()
                    .justify_center()
                    .text_size(px(20.0))
                    .text_color(tokens::text())
                    .on_press(move |_: &()| {
                        if is_delete {
                            cx.emit(PasscodeInputEvent::Delete);
                        } else {
                            cx.emit(PasscodeInputEvent::Input(SharedString::from(key.clone())));
                        }
                    })
                    .child(text(label.clone())),
            );
        }
        keypad = keypad.child(row);
    }

    view()
        .flex_col()
        .w_full()
        .px(px(24.0))
        .py(px(24.0))
        .child(cells)
        .child(keypad)
}

// ---------------------------------------------------------------------------
// IndexBar
// ---------------------------------------------------------------------------

/// One letter of an [`IndexBar`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct IndexBarItem {
    /// Active slide index.
    pub index: SharedString,
}

/// Props of [`IndexBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct IndexBarProps {
    #[prop(default)]
    /// Rows, tabs or steps.
    pub items: Prop<Vec<IndexBarItem>>,
    /// Highlighted letter.
    #[prop(default)]
    /// Highlighted entry.
    pub active: Prop<Option<SharedString>>,
}

/// Events of [`IndexBar`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum IndexBarEvent {
    #[args(index)]
    /// Emitted when a row is chosen.
    Select(SharedString),
}

/// antd-mobile `IndexBar`: a right-hand rail of 10pt letters.
#[component]
pub fn IndexBar(props: IndexBarProps, cx: Scope<IndexBarEvent>) -> impl IntoElement {
    let active = props.active.get();
    let mut rail = view()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(2.0))
        .py(px(8.0))
        .px(px(4.0));

    for item in props.items.get() {
        let index = item.index.clone();
        let is_active = active.as_ref().map(|a| a == &index).unwrap_or(false);
        rail = rail.child(
            view()
                .size(px(16.0))
                .rounded_full()
                .items_center()
                .justify_center()
                .bg(if is_active {
                    tokens::primary()
                } else {
                    AdaptiveColor::TRANSPARENT
                })
                .text_size(px(tokens::FONT_SIZE_2))
                .text_color(if is_active {
                    tokens::solid()
                } else {
                    tokens::text_secondary()
                })
                .on_press(move |_: &()| cx.emit(IndexBarEvent::Select(index.clone())))
                .child(text(item.index.clone())),
        );
    }
    rail
}
