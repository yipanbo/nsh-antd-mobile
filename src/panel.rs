//! antd-mobile `Collapse` + `Collapse.Panel` and `Steps`.

use nsh_core::prelude::*;

use crate::tokens;

// ---------------------------------------------------------------------------
// Collapse
// ---------------------------------------------------------------------------

/// Props of [`Collapse`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CollapseProps {
    /// Content.
    pub children: Prop<Children>,
}

/// antd-mobile `Collapse`: a rounded panel of rows with hairlines.
#[component]
pub fn Collapse(props: CollapseProps) -> impl IntoElement {
    view()
        .flex_col()
        .w_full()
        .rounded(px(tokens::RADIUS_M))
        .bg(tokens::background())
        .overflow_hidden()
        .child(props.children)
}

/// Props of [`CollapsePanel`] (`Collapse.Panel`).
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CollapsePanelProps {
    /// Title text.
    pub title: Prop<SharedString>,
    /// Open on first render.
    #[prop(default)]
    pub expanded: Prop<bool>,
    #[prop(default)]
    /// Dim to 40% and refuse input.
    pub disabled: Prop<bool>,
    /// Content.
    pub children: Prop<Children>,
}

/// Events of [`CollapsePanel`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CollapsePanelEvent {
    /// The panel opened or closed.
    #[args(expanded)]
    /// Emitted when the trigger is pressed.
    Toggle(bool),
}

/// antd-mobile `Collapse.Panel`: a 48pt header with a turning chevron.
#[component]
pub fn CollapsePanel(props: CollapsePanelProps, cx: Scope<CollapsePanelEvent>) -> impl IntoElement {
    let open = signal(props.expanded.get());
    let disabled = props.disabled.get();

    view()
        .flex_col()
        .w_full()
        .border_b(px(tokens::HAIRLINE))
        .border_color(tokens::border())
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .px(px(12.0))
                .py(px(12.0))
                .when(disabled, |s| s.opacity(0.4))
                .on_press(move |_: &()| {
                    if !disabled {
                        let next = !open.get();
                        open.set(next);
                        cx.emit(CollapsePanelEvent::Toggle(next));
                    }
                })
                .child(
                    view()
                        .text_size(px(tokens::FONT_SIZE_9))
                        .text_color(tokens::text())
                        .child(text(props.title.get())),
                )
                .child(
                    view()
                        .text_size(px(tokens::FONT_SIZE_8))
                        .text_color(tokens::light())
                        .rotate(if open.get() {
                            nsh_core::geometry::Radians(90.0_f32.to_radians())
                        } else {
                            nsh_core::geometry::Radians(0.0)
                        })
                        .child(text("›")),
                ),
        )
        .when(open.get(), |s| {
            s.child(
                view()
                    .px(px(12.0))
                    .pb(px(12.0))
                    .text_size(px(tokens::FONT_SIZE_7))
                    .text_color(tokens::text_secondary())
                    .child(props.children),
            )
        })
}

// ---------------------------------------------------------------------------
// Steps
// ---------------------------------------------------------------------------

/// One step of a [`Steps`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct StepItem {
    /// Title text.
    pub title: SharedString,
    #[prop(default)]
    /// Second line of text.
    pub description: Option<SharedString>,
}

/// Layout of a [`Steps`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StepsDirection {
    #[default]
    Horizontal,
    Vertical,
}

/// Props of [`Steps`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct StepsProps {
    /// Index of the active step; earlier steps read as done.
    #[prop(default)]
    /// Active index.
    pub current: Prop<usize>,
    #[prop(default)]
    /// Row or column.
    pub direction: Prop<StepsDirection>,
    #[prop(default)]
    /// Rows, tabs or steps.
    pub items: Prop<Vec<StepItem>>,
}

fn step_badge(index: usize, current: usize, horizontal: bool) -> impl IntoElement {
    let done = index < current;
    let active = index == current;
    view()
        .size(px(22.0))
        .rounded_full()
        .items_center()
        .justify_center()
        .bg(if done || active {
            tokens::primary()
        } else {
            tokens::border()
        })
        .when(active && horizontal, |s| {
            s.border_2().border_color(tokens::primary().opacity(0.2))
        })
        .text_size(px(tokens::FONT_SIZE_4))
        .text_color(tokens::solid())
        .child(text(if done {
            "✓".to_string()
        } else {
            format!("{}", index + 1)
        }))
}

/// antd-mobile `Steps`: 22pt numbered circles joined by 1pt rules.
#[component]
pub fn Steps(props: StepsProps) -> impl IntoElement {
    let items = props.items.get();
    let current = props.current.get();
    let vertical = props.direction.get() == StepsDirection::Vertical;
    let count = items.len();

    if vertical {
        let mut column = view().flex_col().w_full();
        for (index, item) in items.into_iter().enumerate() {
            let is_last = index + 1 == count;
            let mut row = view().flex_row().gap(px(8.0)).w_full();
            let mut rail = view()
                .flex_col()
                .items_center()
                .child(step_badge(index, current, false));
            if !is_last {
                rail = rail.child(view().w(px(1.0)).h(px(40.0)).bg(if index < current {
                    tokens::primary()
                } else {
                    tokens::border()
                }));
            }
            row = row.child(rail).child(
                view()
                    .flex_col()
                    .pb(px(16.0))
                    .child(
                        view()
                            .text_size(px(tokens::FONT_SIZE_7))
                            .text_color(if index <= current {
                                tokens::text()
                            } else {
                                tokens::weak()
                            })
                            .child(text(item.title.clone())),
                    )
                    .child(item.description.clone().map(|d| {
                        view()
                            .mt(px(4.0))
                            .text_size(px(tokens::FONT_SIZE_4))
                            .text_color(tokens::weak())
                            .child(text(d))
                            .into_element()
                    })),
            );
            column = column.child(row);
        }
        return column;
    }

    let mut row = view().flex_row().items_start().w_full();
    for (index, item) in items.into_iter().enumerate() {
        let is_first = index == 0;
        let is_last = index + 1 == count;
        let left_color = if is_first {
            AdaptiveColor::TRANSPARENT
        } else if index <= current {
            tokens::primary()
        } else {
            tokens::border()
        };
        let right_color = if is_last {
            AdaptiveColor::TRANSPARENT
        } else if index < current {
            tokens::primary()
        } else {
            tokens::border()
        };

        let header = view()
            .flex_row()
            .items_center()
            .w_full()
            .child(view().flex_1().h(px(1.0)).bg(left_color))
            .child(step_badge(index, current, true))
            .child(view().flex_1().h(px(1.0)).bg(right_color));

        let cell = view()
            .flex_col()
            .items_center()
            .flex_1()
            .min_w(px(0.0))
            .gap(px(2.0))
            .child(header)
            .child(
                view()
                    .text_size(px(tokens::FONT_SIZE_4))
                    .text_color(if index <= current {
                        tokens::text()
                    } else {
                        tokens::weak()
                    })
                    .child(text(item.title.clone())),
            )
            .child(item.description.clone().map(|d| {
                view()
                    .text_size(px(tokens::FONT_SIZE_3))
                    .text_color(tokens::weak())
                    .child(text(d))
                    .into_element()
            }));
        row = row.child(cell);
    }
    row
}
