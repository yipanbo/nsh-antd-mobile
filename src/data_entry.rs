//! antd-mobile data entry: `Input`, `TextArea`, `SearchBar`, `Checkbox`,
//! `Radio`, `Switch`, `Stepper`, `Slider`, `Rate`, `Selector`, `Form` +
//! `Form.Item`, `Picker`.

use nsh_base::SliderValue;
use nsh_core::prelude::*;

use crate::tokens;

// ---------------------------------------------------------------------------
// Input / TextArea
// ---------------------------------------------------------------------------

/// Props of [`Input`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct InputProps {
    #[prop(default)]
    /// Current value.
    pub value: Prop<Option<SharedString>>,
    #[prop(default)]
    /// Placeholder text.
    pub placeholder: Prop<Option<SharedString>>,
    /// Masks the text (a password field).
    #[prop(default)]
    /// Hide the characters.
    pub masked: Prop<bool>,
    #[prop(default)]
    /// Dim to 40% and refuse input.
    pub disabled: Prop<bool>,
    /// Text alignment inside the field.
    #[prop(default)]
    pub align_right: Prop<bool>,
}

/// Events of [`Input`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InputEvent {
    /// The text changed.
    #[args(value)]
    /// Emitted when the value changes.
    Change(String),
}

/// antd-mobile `Input`: a 17pt native field, no frame of its own (a `List`
/// row or a `Form` item gives it one).
#[component]
pub fn Input(props: InputProps, cx: Scope<InputEvent>) -> impl IntoElement {
    view()
        .flex_row()
        .items_center()
        .w_full()
        .min_h(px(24.0))
        .opacity(if props.disabled.get() { 0.4 } else { 1.0 })
        .child(
            nsh_core::element::input()
                .placeholder(move || {
                    props
                        .placeholder
                        .get()
                        .map(|s| s.to_string())
                        .unwrap_or_default()
                })
                .masked(props.masked)
                .value(move || props.value.get().map(|s| s.to_string()).unwrap_or_default())
                .on_change(move |value: &str| cx.emit(InputEvent::Change(value.into())))
                .text_size(px(tokens::FONT_SIZE_9))
                .text_color(tokens::text())
                .placeholder_color(tokens::light().light)
                .bg(AdaptiveColor::TRANSPARENT)
                .flex_1(),
        )
}

/// Props of [`TextArea`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TextAreaProps {
    #[prop(default)]
    /// Current value.
    pub value: Prop<Option<SharedString>>,
    #[prop(default)]
    /// Placeholder text.
    pub placeholder: Prop<Option<SharedString>>,
    /// Visible lines (antd-mobile's `rows`).
    #[prop(default = 3)]
    /// Number of lines or rows.
    pub rows: Prop<u16>,
    /// Show the `n / max` counter under the field.
    #[prop(default)]
    pub show_count: Prop<bool>,
    #[prop(default = 140)]
    /// Maximum characters.
    pub max_length: Prop<u16>,
}

/// Events of [`TextArea`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TextAreaEvent {
    #[args(value)]
    /// Emitted when the value changes.
    Change(String),
}

/// antd-mobile `TextArea`: a 17pt multiline field with an optional counter.
#[component]
pub fn TextArea(props: TextAreaProps, cx: Scope<TextAreaEvent>) -> impl IntoElement {
    let height = 25.5 * props.rows.get() as f32;
    let mut el = view().flex_col().w_full();
    el = el.child(
        nsh_core::element::input()
            .multiline(true)
            .placeholder(move || {
                props
                    .placeholder
                    .get()
                    .map(|s| s.to_string())
                    .unwrap_or_default()
            })
            .value(move || props.value.get().map(|s| s.to_string()).unwrap_or_default())
            .on_change(move |value: &str| cx.emit(TextAreaEvent::Change(value.into())))
            .text_size(px(tokens::FONT_SIZE_9))
            .text_color(tokens::text())
            .placeholder_color(tokens::light().light)
            .h(px(height))
            .bg(AdaptiveColor::TRANSPARENT),
    );
    if props.show_count.get() {
        el = el.child(
            view()
                .text_right()
                .text_size(px(tokens::FONT_SIZE_4))
                .text_color(tokens::weak())
                .child(text(format!(
                    "{} / {}",
                    props.value.get().map(|v| v.chars().count()).unwrap_or(0),
                    props.max_length.get()
                ))),
        );
    }
    el
}

// ---------------------------------------------------------------------------
// SearchBar
// ---------------------------------------------------------------------------

/// Props of [`SearchBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SearchBarProps {
    #[prop(default)]
    /// Current value.
    pub value: Prop<Option<SharedString>>,
    #[prop(default)]
    /// Placeholder text.
    pub placeholder: Prop<Option<SharedString>>,
    /// A `取消` button after the box.
    #[prop(default)]
    /// Draw the cancel button.
    pub show_cancel: Prop<bool>,
}

/// Events of [`SearchBar`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SearchBarEvent {
    #[args(value)]
    /// Emitted when the value changes.
    Change(String),
    /// The `取消` button was pressed.
    Cancel,
}

/// antd-mobile `SearchBar`: a 32pt grey pill with a magnifier and an input.
#[component]
pub fn SearchBar(props: SearchBarProps, cx: Scope<SearchBarEvent>) -> impl IntoElement {
    let box_el = view()
        .flex_row()
        .items_center()
        .flex_1()
        .h(px(32.0))
        .rounded(px(6.0))
        .bg(tokens::box_fill())
        .pl(px(8.0))
        .child(
            view()
                .flex_none()
                .text_size(px(tokens::FONT_SIZE_8))
                .text_color(tokens::light())
                .child(text("⌕")),
        )
        .child(
            view().flex_1().px(px(4.0)).child(
                nsh_core::element::input()
                    .placeholder(move || {
                        props
                            .placeholder
                            .get()
                            .map(|s| s.to_string())
                            .unwrap_or_else(|| "搜索".to_string())
                    })
                    .value(move || props.value.get().map(|s| s.to_string()).unwrap_or_default())
                    .on_change(move |value: &str| cx.emit(SearchBarEvent::Change(value.into())))
                    .text_size(px(tokens::FONT_SIZE_7))
                    .text_color(tokens::text())
                    .placeholder_color(tokens::weak().light)
                    .bg(AdaptiveColor::TRANSPARENT)
                    .w_full(),
            ),
        );

    let mut row = view().flex_row().items_center().w_full().child(box_el);
    if props.show_cancel.get() {
        row = row.child(
            view()
                .ml(px(4.0))
                .py(px(3.0))
                .px(px(12.0))
                .rounded(px(tokens::RADIUS_S))
                .text_size(px(tokens::FONT_SIZE_9))
                .text_color(tokens::primary())
                .on_press(move |_: &()| cx.emit(SearchBarEvent::Cancel))
                .child(text("取消")),
        );
    }
    row
}

// ---------------------------------------------------------------------------
// Checkbox / Radio / Switch
// ---------------------------------------------------------------------------

/// Props of [`Checkbox`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CheckboxProps {
    /// Text after the circle (optional; children also work).
    #[prop(default)]
    /// Label text.
    pub label: Prop<SharedString>,
    #[prop(default)]
    /// Whether it is on.
    pub checked: Prop<bool>,
    #[prop(default)]
    /// Draw the mixed state.
    pub indeterminate: Prop<bool>,
    #[prop(default)]
    /// Dim to 40% and refuse input.
    pub disabled: Prop<bool>,
    /// Fill the row (content aligned to the start).
    #[prop(default)]
    /// Fill the available width.
    pub block: Prop<bool>,
}

/// Events of [`Checkbox`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CheckboxEvent {
    #[args(checked)]
    /// Emitted when the value changes.
    Change(bool),
}

/// antd-mobile `Checkbox`: a 22pt circle that fills primary when checked.
#[component]
pub fn Checkbox(props: CheckboxProps, cx: Scope<CheckboxEvent>) -> impl IntoElement {
    let accent = tokens::primary();
    let mut el = nsh_base::checkbox()
        .checked(props.checked)
        .indeterminate(props.indeterminate)
        .disabled(props.disabled)
        .indicator_style(move |s| {
            s.size(px(22.0))
                .rounded_full()
                .border_1()
                .border_color(tokens::light())
                .bg(tokens::background())
                .checked(|s| s.bg(accent).border_color(accent))
                .indeterminate(|s| s.bg(tokens::background()).border_color(accent))
        })
        .indicator(
            view()
                .items_center()
                .justify_center()
                .text_size(px(14.0))
                .text_color(tokens::solid())
                .child(text(if props.indeterminate.get() {
                    "−"
                } else {
                    "✓"
                })),
        )
        .on_change(move |checked: &bool| cx.emit(CheckboxEvent::Change(*checked)))
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .child(
            view()
                .text_size(px(tokens::FONT_SIZE_9))
                .text_color(tokens::text())
                .child(text(props.label.get())),
        );
    if props.block.get() {
        el = el.w_full();
    }
    el
}

/// Props of [`Radio`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RadioProps {
    /// Text after the circle (optional).
    #[prop(default)]
    /// Label text.
    pub label: Prop<SharedString>,
    #[prop(default)]
    /// Whether it is on.
    pub checked: Prop<bool>,
    #[prop(default)]
    /// Dim to 40% and refuse input.
    pub disabled: Prop<bool>,
}

/// Events of [`Radio`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RadioEvent {
    #[args(checked)]
    /// Emitted when the value changes.
    Change(bool),
}

/// antd-mobile `Radio`: a 22pt circle with a dot when checked.
#[component]
pub fn Radio(props: RadioProps, cx: Scope<RadioEvent>) -> impl IntoElement {
    let checked = move || props.checked.get();
    nsh_base::radio()
        .checked(props.checked)
        .disabled(props.disabled)
        .on_change(move |c: &bool| cx.emit(RadioEvent::Change(*c)))
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .child(
            view()
                .size(px(22.0))
                .rounded_full()
                .border_1()
                .border_color(move || {
                    if checked() {
                        tokens::primary()
                    } else {
                        tokens::light()
                    }
                })
                .bg(move || {
                    if checked() {
                        tokens::primary()
                    } else {
                        tokens::background()
                    }
                })
                .items_center()
                .justify_center()
                .child(view().size(px(8.0)).rounded_full().bg(move || {
                    if checked() {
                        tokens::solid()
                    } else {
                        AdaptiveColor::TRANSPARENT
                    }
                })),
        )
        .child(
            view()
                .text_size(px(tokens::FONT_SIZE_9))
                .text_color(tokens::text())
                .child(text(props.label.get())),
        )
}

/// Props of [`Switch`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SwitchProps {
    #[prop(default)]
    /// Whether it is on.
    pub checked: Prop<bool>,
    #[prop(default)]
    /// Dim to 40% and refuse input.
    pub disabled: Prop<bool>,
    #[prop(default)]
    /// Show the spinner and refuse input.
    pub loading: Prop<bool>,
    /// `iOS`-like look is the default; `android` squares the thumb.
    #[prop(default)]
    pub android: Prop<bool>,
}

/// Events of [`Switch`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SwitchEvent {
    #[args(checked)]
    /// Emitted when the value changes.
    Change(bool),
}

/// antd-mobile `Switch`: a 51×31 track with a 27pt thumb.
#[component]
pub fn Switch(props: SwitchProps, cx: Scope<SwitchEvent>) -> impl IntoElement {
    let disabled = move || props.disabled.get() || props.loading.get();
    let on = tokens::primary();
    nsh_base::switch()
        .checked(props.checked)
        .disabled(disabled)
        .on_change(move |checked: &bool| cx.emit(SwitchEvent::Change(*checked)))
        .track_style(move |s| {
            s.w(px(51.0))
                .h(px(31.0))
                .rounded_full()
                .bg(tokens::border())
                .checked(|s| s.bg(on))
        })
        .thumb_style(move |s| {
            s.size(px(27.0))
                .rounded_full()
                .bg(tokens::solid())
                .shadow_sm()
                .checked(|s| s.translate_x(px(20.0)))
        })
}

// ---------------------------------------------------------------------------
// Stepper
// ---------------------------------------------------------------------------

/// Props of [`Stepper`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct StepperProps {
    #[prop(default)]
    /// Current value.
    pub value: Prop<Option<f64>>,
    #[prop(default = 0.0)]
    /// Lowest allowed value.
    pub min: Prop<f64>,
    #[prop(default = f64::MAX)]
    /// Highest allowed value.
    pub max: Prop<f64>,
    #[prop(default = 1.0)]
    /// Increment between values.
    pub step: Prop<f64>,
    #[prop(default)]
    /// Dim to 40% and refuse input.
    pub disabled: Prop<bool>,
    /// Digits shown (antd-mobile's `digits`).
    #[prop(default)]
    pub digits: Prop<Option<u16>>,
}

/// Events of [`Stepper`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StepperEvent {
    #[args(value)]
    /// Emitted when the value changes.
    Change(Option<f64>),
}

/// antd-mobile `Stepper`: a 28pt `− value +` control on the box fill.
#[component]
pub fn Stepper(props: StepperProps, cx: Scope<StepperEvent>) -> impl IntoElement {
    let disabled = props.disabled.get();
    nsh_base::number_input()
        .value(props.value)
        .min(move || props.min.get())
        .max(move || props.max.get())
        .step(props.step)
        .disabled(disabled)
        .controls_right(false)
        .h(px(28.0))
        .w(px(100.0))
        .rounded(px(2.0))
        .overflow_hidden()
        .bg(tokens::box_fill())
        .input_style(|s| {
            s.text_color(tokens::text())
                .text_size(px(tokens::FONT_SIZE_MAIN))
                .bg(tokens::box_fill())
        })
        .decrement_button(
            view()
                .size_full()
                .items_center()
                .justify_center()
                .text_size(px(tokens::FONT_SIZE_7))
                .text_color(if disabled {
                    tokens::weak()
                } else {
                    tokens::primary()
                })
                .child(text("−")),
        )
        .increment_button(
            view()
                .size_full()
                .items_center()
                .justify_center()
                .text_size(px(tokens::FONT_SIZE_7))
                .text_color(if disabled {
                    tokens::weak()
                } else {
                    tokens::primary()
                })
                .child(text("+")),
        )
        .decrement_button_style(|s| s.w(px(28.0)).h_full().bg(tokens::box_fill()))
        .increment_button_style(|s| s.w(px(28.0)).h_full().bg(tokens::box_fill()))
        .on_change(move |v: &Option<f64>| cx.emit(StepperEvent::Change(*v)))
}

// ---------------------------------------------------------------------------
// Slider
// ---------------------------------------------------------------------------

/// Props of [`Slider`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SliderProps {
    #[prop(default)]
    /// Current value.
    pub value: Prop<Option<f64>>,
    #[prop(default = 0.0)]
    /// Lowest allowed value.
    pub min: Prop<f64>,
    #[prop(default = 100.0)]
    /// Highest allowed value.
    pub max: Prop<f64>,
    #[prop(default = 1.0)]
    /// Increment between values.
    pub step: Prop<f64>,
    #[prop(default)]
    /// Dim to 40% and refuse input.
    pub disabled: Prop<bool>,
    /// Tick marks across the track.
    #[prop(default)]
    pub ticks: Prop<bool>,
}

/// Events of [`Slider`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SliderEvent {
    #[args(value)]
    /// Emitted when the value changes.
    Change(f64),
    /// Emitted when a drag ends.
    #[args(value)]
    ChangeEnd(f64),
}

/// antd-mobile `Slider`: a 3pt track with a 28pt white thumb.
#[component]
pub fn Slider(props: SliderProps, cx: Scope<SliderEvent>) -> impl IntoElement {
    nsh_base::slider()
        .value(move || props.value.get().map(SliderValue::from))
        .min(move || props.min.get())
        .max(move || props.max.get())
        .step(props.step)
        .disabled(props.disabled)
        .py(px(13.0))
        .px(px(14.0))
        .w_full()
        .track_style(|s| s.h(px(28.0)).items_center())
        .indicator_style(|s| s.h(px(3.0)).rounded(px(1.5)).bg(tokens::box_fill()))
        .range_style(|s| s.rounded(px(1.5)).bg(tokens::primary()))
        .thumb_style(|s| {
            s.size(px(28.0))
                .rounded_full()
                .bg(tokens::solid())
                .shadow_md()
        })
        .on_change(move |v: &SliderValue| cx.emit(SliderEvent::Change(v.end())))
        .on_change_end(move |v: &SliderValue| cx.emit(SliderEvent::ChangeEnd(v.end())))
}

// ---------------------------------------------------------------------------
// Rate
// ---------------------------------------------------------------------------

/// Props of [`Rate`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RateProps {
    #[prop(default)]
    /// Current value.
    pub value: Prop<f64>,
    #[prop(default = 5)]
    /// Number of stars.
    pub count: Prop<u16>,
    #[prop(default)]
    /// Show the value without accepting input.
    pub readonly: Prop<bool>,
    /// Allow half stars.
    #[prop(default)]
    pub allow_half: Prop<bool>,
}

/// Events of [`Rate`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RateEvent {
    #[args(value)]
    /// Emitted when the value changes.
    Change(f64),
}

/// antd-mobile `Rate`: 24pt stars in `--adm-color-yellow`.
#[component]
pub fn Rate(props: RateProps, cx: Scope<RateEvent>) -> impl IntoElement {
    let count = props.count.get().max(1);
    let value = props.value.get();
    let readonly = props.readonly.get();
    let size = 24.0;

    let mut row = view().flex_row().items_center();
    for index in 0..count {
        let index_value = index as f64 + 1.0;
        let active = value >= index_value - 0.01;
        let mut star = view().text_size(px(size)).text_color(if active {
            tokens::yellow()
        } else {
            tokens::border()
        });
        if !readonly {
            star = star.on_press(move |_: &()| cx.emit(RateEvent::Change(index_value)));
        }
        row = row.child(star.child(text(if active { "★" } else { "☆" })));
    }
    row
}

// ---------------------------------------------------------------------------
// Selector
// ---------------------------------------------------------------------------

/// One option of a [`Selector`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct SelectorOption {
    /// Current value.
    pub value: SharedString,
    /// Label text.
    pub label: SharedString,
    #[prop(default)]
    /// Second line of text.
    pub description: Option<SharedString>,
    #[prop(default)]
    /// Dim to 40% and refuse input.
    pub disabled: bool,
}

/// Props of [`Selector`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SelectorProps {
    #[prop(default)]
    /// Selectable options.
    pub options: Prop<Vec<SelectorOption>>,
    /// Selected values.
    #[prop(default)]
    /// Current value.
    pub value: Prop<Vec<SharedString>>,
    /// Allow more than one checked option.
    #[prop(default)]
    /// Allow several selected.
    pub multiple: Prop<bool>,
    /// Columns of the grid (antd-mobile's `columns`, default 3).
    #[prop(default = 3)]
    /// Column count or column data.
    pub columns: Prop<u16>,
}

/// Events of [`Selector`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SelectorEvent {
    #[args(value)]
    /// Emitted when the value changes.
    Change(Vec<SharedString>),
}

/// antd-mobile `Selector`: grey tiles that turn wathet with primary text.
#[component]
pub fn Selector(props: SelectorProps, cx: Scope<SelectorEvent>) -> impl IntoElement {
    let options = props.options.get();
    let selected = props.value.get();
    let multiple = props.multiple.get();

    let mut grid = view().grid().grid_cols(props.columns).gap(px(8.0)).w_full();
    for option in options {
        let key = option.value.clone();
        let checked = selected.iter().any(|k| k == &key);
        let disabled = option.disabled;
        let mut next = selected.clone();
        if multiple {
            if checked {
                next.retain(|k| k != &key);
            } else {
                next.push(key.clone());
            }
        } else {
            next = vec![key.clone()];
        }

        let mut tile = view()
            .relative()
            .py(px(8.0))
            .px(px(16.0))
            .rounded(px(2.0))
            .bg(if checked {
                tokens::wathet()
            } else {
                tokens::box_fill()
            })
            .text_size(px(tokens::FONT_SIZE_7))
            .text_color(if checked {
                tokens::primary()
            } else {
                tokens::text()
            })
            .items_center()
            .justify_center()
            .overflow_hidden()
            .child(
                view()
                    .flex_col()
                    .items_center()
                    .child(text(option.label.clone())),
            );

        if let Some(description) = option.description.clone() {
            tile = tile.child(
                view()
                    .mt(px(2.0))
                    .text_size(px(tokens::FONT_SIZE_MAIN))
                    .text_color(tokens::weak())
                    .child(text(description)),
            );
        }

        if !disabled {
            tile = tile.on_press(move |_: &()| cx.emit(SelectorEvent::Change(next.clone())));
        }
        grid = grid.child(tile.when(disabled, |s| s.opacity(0.4)));
    }
    grid
}

// ---------------------------------------------------------------------------
// Form
// ---------------------------------------------------------------------------

/// Layout of a [`Form`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FormLayout {
    /// Labels on the left, controls on the right.
    #[default]
    Horizontal,
    /// Labels above their controls.
    Vertical,
}

/// Props of [`Form`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FormProps {
    #[prop(default)]
    /// Horizontal or vertical labels.
    pub layout: Prop<FormLayout>,
    /// Content.
    pub children: Prop<Children>,
}

/// antd-mobile `Form`: a list of `Form.Item` rows 12pt apart.
#[component]
pub fn Form(props: FormProps) -> impl IntoElement {
    view()
        .flex_col()
        .w_full()
        .gap(px(12.0))
        .px(px(12.0))
        .when(props.layout.get() == FormLayout::Horizontal, |s| {
            s.child(props.children)
        })
        .when(props.layout.get() == FormLayout::Vertical, |s| {
            s.child(props.children)
        })
}

/// Props of [`FormItem`] (`Form.Item`).
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FormItemProps {
    /// Label text.
    pub label: Prop<SharedString>,
    /// Draws the red `*` before the label.
    #[prop(default)]
    /// Mark the label as required.
    pub required: Prop<bool>,
    /// Grey hint under the label.
    #[prop(default)]
    /// Grey help line.
    pub help: Prop<Option<SharedString>>,
    /// Red validation message under the control.
    #[prop(default)]
    /// Error line.
    pub error: Prop<Option<SharedString>>,
    /// Vertical keeps the label above the control.
    #[prop(default)]
    /// Label above the control.
    pub vertical: Prop<bool>,
    /// Content.
    pub children: Prop<Children>,
}

/// antd-mobile `Form.Item`: a 15pt grey label and its control.
#[component]
pub fn FormItem(props: FormItemProps) -> impl IntoElement {
    let label = view()
        .flex_row()
        .items_center()
        .text_size(px(tokens::FONT_SIZE_9))
        .text_color(tokens::text_secondary());

    let mut label_row = view().flex_row().items_center();
    if props.required.get() {
        label_row = label_row.child(
            view()
                .mr(px(4.0))
                .text_size(px(tokens::FONT_SIZE_9))
                .text_color(tokens::danger())
                .child(text("*")),
        );
    }
    label_row = label_row.child(label.child(text(props.label.get())));
    if let Some(help) = props.help.get() {
        label_row = label_row.child(
            view()
                .ml(px(4.0))
                .text_size(px(tokens::FONT_SIZE_4))
                .text_color(tokens::weak())
                .child(text(help)),
        );
    }

    let mut el = view().flex_col().w_full();
    if props.vertical.get() {
        el = el.child(label_row.mb(px(8.0))).child(props.children);
    } else {
        el = el
            .flex_row()
            .items_center()
            .gap(px(12.0))
            .child(view().w(px(88.0)).flex_none().child(label_row))
            .child(view().flex_1().min_w(px(0.0)).child(props.children));
    }
    if let Some(error) = props.error.get() {
        el = el.child(
            view()
                .mt(px(4.0))
                .text_size(px(tokens::FONT_SIZE_MAIN))
                .text_color(tokens::danger())
                .child(text(error)),
        );
    }
    el
}

// ---------------------------------------------------------------------------
// Picker
// ---------------------------------------------------------------------------

/// One option of one [`Picker`] column.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct PickerOption {
    /// Current value.
    pub value: SharedString,
    /// Label text.
    pub label: SharedString,
}

/// Props of [`Picker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PickerProps {
    /// Columns of options (antd-mobile takes an array of columns).
    #[prop(default)]
    /// Column count or column data.
    pub columns: Prop<Vec<Vec<PickerOption>>>,
    /// Chosen value per column.
    #[prop(default)]
    /// Current value.
    pub value: Prop<Vec<SharedString>>,
    #[prop(default)]
    /// Controlled visibility.
    pub visible: Prop<bool>,
    #[prop(default)]
    /// Title text.
    pub title: Prop<Option<SharedString>>,
}

/// Events of [`Picker`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PickerEvent {
    /// The sheet asked to close.
    #[args(visible)]
    /// Emitted when the surface asks to open or close.
    VisibleChange(bool),
    /// `确定` was pressed with these values.
    #[args(value)]
    /// Emitted when the confirm key or button is used.
    Confirm(Vec<SharedString>),
    /// `取消` was pressed.
    Cancel,
}

/// antd-mobile `Picker`: a 300pt bottom sheet with cancel/title/confirm and
/// one list per column.
#[component]
pub fn Picker(props: PickerProps, cx: Scope<PickerEvent>) -> impl IntoElement {
    let columns = props.columns.get();
    let selected = props.value.get();
    let confirmed = selected.clone();

    let header = view()
        .flex_row()
        .items_center()
        .justify_between()
        .px(px(4.0))
        .py(px(4.0))
        .border_b(px(1.0))
        .border_color(tokens::border())
        .child(
            view()
                .px(px(8.0))
                .py(px(8.0))
                .text_size(px(tokens::FONT_SIZE_7))
                .text_color(tokens::primary())
                .on_press(move |_: &()| cx.emit(PickerEvent::Cancel))
                .child(text("取消")),
        )
        .child(
            view()
                .flex_1()
                .text_center()
                .text_size(px(tokens::FONT_SIZE_7))
                .text_color(tokens::text())
                .child(text(props.title.get().unwrap_or_else(|| "请选择".into()))),
        )
        .child(
            view()
                .px(px(8.0))
                .py(px(8.0))
                .text_size(px(tokens::FONT_SIZE_7))
                .text_color(tokens::primary())
                .on_press(move |_: &()| cx.emit(PickerEvent::Confirm(confirmed.clone())))
                .child(text("确定")),
        );

    let mut body = view().flex_row().w_full().h(px(260.0)).overflow_hidden();
    if columns.is_empty() {
        body = body.child(
            view()
                .flex_1()
                .items_center()
                .justify_center()
                .text_color(tokens::weak())
                .child(text("暂无选项")),
        );
    }
    for column in columns {
        let mut list = view().flex_col().flex_1().overflow_hidden();
        for option in column {
            let checked = selected.iter().any(|v| v == &option.value);
            list = list.child(
                view()
                    .h(px(34.0))
                    .items_center()
                    .justify_center()
                    .text_size(px(tokens::FONT_SIZE_8))
                    .text_color(if checked {
                        tokens::primary()
                    } else {
                        tokens::text()
                    })
                    .font_weight(if checked {
                        FontWeight(600)
                    } else {
                        FontWeight(400)
                    })
                    .child(text(option.label.clone())),
            );
        }
        body = body.child(list);
    }

    nsh_base::sheet()
        .open(move || Some(props.visible.get()))
        .side(Placement::Bottom)
        .close_on_swipe(true)
        .popup_style(|s| {
            s.bg(tokens::background())
                .rounded_t(px(tokens::RADIUS_M))
                .overflow_hidden()
        })
        .on_open_change(move |e: &nsh_base::SheetEvent| {
            if let nsh_base::SheetEvent::OpenChange(open, _) = e {
                cx.emit(PickerEvent::VisibleChange(*open));
            }
        })
        .child(view().flex_col().w_full().child(header).child(body))
}
