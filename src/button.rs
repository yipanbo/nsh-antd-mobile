//! Ant Design Mobile `Button`.
//!
//! Sizes, fills and colors follow `button.less` (v5.43): 17pt text on 7pt/12pt
//! padding, 1pt border, 4pt radius; `fill="outline"` and `fill="none"` draw
//! the same text color without the solid background.

use nsh_core::prelude::*;

use crate::tokens;

/// `color` of antd-mobile's Button.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ButtonColor {
    /// Neutral surface with a border.
    #[default]
    Default,
    Primary,
    Success,
    Warning,
    Danger,
}

/// `fill` of antd-mobile's Button.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ButtonFill {
    /// Filled with `color`.
    #[default]
    Solid,
    /// Transparent with a `color` border and text.
    Outline,
    /// Transparent, no border, `color` text.
    None,
}

/// `size` of antd-mobile's Button.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ButtonSize {
    /// `mini`: 13pt text, 3pt vertical padding.
    Mini,
    /// `small`: 15pt text, 3pt vertical padding.
    Small,
    /// `middle`: 17pt text, 7pt vertical padding.
    #[default]
    Middle,
    /// `large`: 18pt text, 11pt vertical padding.
    Large,
}

/// `shape` of antd-mobile's Button.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ButtonShape {
    /// 4pt corners.
    #[default]
    Default,
    /// A pill.
    Rounded,
    /// Square corners.
    Rectangular,
}

/// Props of [`Button`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ButtonProps {
    /// `color`: default / primary / success / warning / danger.
    #[prop(default)]
    /// Color role.
    pub color: Prop<ButtonColor>,
    /// `fill`: solid / outline / none.
    #[prop(default)]
    /// Solid or outline.
    pub fill: Prop<ButtonFill>,
    /// `size`: mini / small / middle / large.
    #[prop(default)]
    /// Size step.
    pub size: Prop<ButtonSize>,
    /// `shape`: default / rounded / rectangular.
    #[prop(default)]
    /// Corner treatment.
    pub shape: Prop<ButtonShape>,
    /// Fills the available width.
    #[prop(default)]
    /// Fill the available width.
    pub block: Prop<bool>,
    /// Dims to 40% and refuses presses.
    #[prop(default)]
    /// Dim to 40% and refuse input.
    pub disabled: Prop<bool>,
    /// Shows the spinner and refuses presses.
    #[prop(default)]
    /// Show the spinner and refuse input.
    pub loading: Prop<bool>,
    /// Text shortcut; `children` wins when both are given.
    #[prop(default)]
    /// Label text.
    pub label: Prop<Option<SharedString>>,
    /// Content.
    pub children: Prop<Children>,
}

/// Events of [`Button`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ButtonEvent {
    /// The button was pressed.
    Press,
}

fn accent(color: ButtonColor) -> AdaptiveColor {
    match color {
        ButtonColor::Default => tokens::text(),
        ButtonColor::Primary => tokens::primary(),
        ButtonColor::Success => tokens::success(),
        ButtonColor::Warning => tokens::warning(),
        ButtonColor::Danger => tokens::danger(),
    }
}

impl ButtonSize {
    /// (vertical padding, font size)
    fn metrics(self) -> (f32, f32) {
        match self {
            ButtonSize::Mini => (3.0, tokens::FONT_SIZE_MAIN),
            ButtonSize::Small => (3.0, tokens::FONT_SIZE_7),
            ButtonSize::Middle => (7.0, tokens::FONT_SIZE_9),
            ButtonSize::Large => (11.0, tokens::FONT_SIZE_10),
        }
    }
}

/// A spinner at `size`, drawn as an arc that turns.
fn spinner(size: f32, color: AdaptiveColor) -> impl IntoElement {
    view()
        .size(px(size))
        .rounded_full()
        .border(px(2.0))
        .border_color(color.opacity(0.25))
        .border_t_color(color)
        .animate_spin()
}

/// Ant Design Mobile `Button`. Behavior (press, focus, disabled, a11y) comes
/// from `nsh/base`; the look is antd-mobile's.
#[component]
pub fn Button(props: ButtonProps, cx: Scope<ButtonEvent>) -> impl IntoElement {
    let inactive = move || props.disabled.get() || props.loading.get();
    let color = move || props.color.get();
    let fill = move || props.fill.get();
    let is_solid = move || fill() == ButtonFill::Solid;

    let (py, font) = props.size.get().metrics();
    let pad_x = if props.size.get() == ButtonSize::Mini && props.shape.get() == ButtonShape::Rounded
    {
        9.0
    } else {
        12.0
    };

    let mut body = view()
        .flex_row()
        .items_center()
        .justify_center()
        .gap(px(6.0))
        .py(px(py))
        .px(px(pad_x))
        .rounded(move || match props.shape.get() {
            ButtonShape::Default => px(tokens::RADIUS_S),
            ButtonShape::Rounded => px(1000.0),
            ButtonShape::Rectangular => px(0.0),
        })
        .border_1()
        .border_color(move || match (color(), fill()) {
            (ButtonColor::Default, ButtonFill::Solid) => tokens::border(),
            (ButtonColor::Default, ButtonFill::Outline) => tokens::text(),
            (ButtonColor::Default, ButtonFill::None) => AdaptiveColor::TRANSPARENT,
            (_, ButtonFill::Solid) => accent(color()),
            _ => accent(color()),
        })
        .bg(move || match (color(), fill()) {
            (ButtonColor::Default, ButtonFill::Solid) => tokens::background(),
            (_, ButtonFill::Solid) => accent(color()),
            _ => AdaptiveColor::TRANSPARENT,
        })
        .active(move |s| {
            if inactive() {
                return s;
            }
            s.opacity(0.8)
        })
        .disabled_style(|s: nsh_core::element::StyleRefinement| s.opacity(0.4));

    if props.block.get() {
        body = body.w_full();
    }

    // Content: children when given, else the label shortcut.
    let content = view()
        .flex_row()
        .items_center()
        .justify_center()
        .gap(px(6.0))
        .child(props.children)
        .child(props.label.get().map(|l| text(l).into_element()))
        .text_size(px(font))
        .text_color(move || {
            if is_solid() && color() != ButtonColor::Default {
                tokens::solid()
            } else if color() == ButtonColor::Default {
                tokens::text()
            } else {
                accent(color())
            }
        });

    body = body.child(if props.loading.get() {
        view()
            .flex_row()
            .items_center()
            .gap(px(6.0))
            .child(spinner(
                font * 0.9,
                if is_solid() && color() != ButtonColor::Default {
                    tokens::solid()
                } else {
                    accent(color())
                },
            ))
            .child(content)
            .into_element()
    } else {
        content.into_element()
    });

    nsh_base::button()
        .disabled(inactive)
        .on_press(move |_: &()| cx.emit(ButtonEvent::Press))
        .child(body)
}

/// Props of [`ButtonGroup`] (a row of buttons sharing one panel).
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ButtonGroupProps {
    /// Content.
    pub children: Prop<Children>,
}

/// A rounded container that clips a row of buttons into one control, as
/// antd-mobile's grouped buttons do.
#[component]
pub fn ButtonGroup(props: ButtonGroupProps) -> impl IntoElement {
    view()
        .flex_row()
        .items_stretch()
        .gap(px(8.0))
        .child(props.children)
}
