//! antd-mobile `List` + `List.Item` and `CheckList`.

use nsh_core::prelude::*;

use crate::tokens;

/// Shape of a [`List`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ListMode {
    /// Full-bleed rows with hairlines above and below the block.
    #[default]
    Default,
    /// A 12pt-inset card with 8pt corners.
    Card,
}

/// Props of [`List`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ListProps {
    /// Grey caption above the rows.
    #[prop(default)]
    /// Caption above the rows.
    pub header: Prop<Option<SharedString>>,
    #[prop(default)]
    /// Default rows or a card.
    pub mode: Prop<ListMode>,
    /// Content.
    pub children: Prop<Children>,
}

/// antd-mobile `List`: a block of rows with 1pt hairlines.
#[component]
pub fn List(props: ListProps) -> impl IntoElement {
    let card = props.mode.get() == ListMode::Card;
    let mut el = view().flex_col().w_full();

    if card {
        el = el.mx(px(12.0)).my(px(12.0));
    }

    if let Some(header) = props.header.get() {
        el = el.child(
            view()
                .px(px(if card { 0.0 } else { 12.0 }))
                .py(px(8.0))
                .text_size(px(tokens::FONT_SIZE_7))
                .text_color(tokens::weak())
                .child(text(header)),
        );
    }

    let mut body = view()
        .flex_col()
        .w_full()
        .bg(tokens::background())
        .overflow_hidden();
    if card {
        body = body.rounded(px(tokens::RADIUS_M));
    } else {
        body = body
            .border_t(px(1.0))
            .border_b(px(1.0))
            .border_color(tokens::border());
    }
    // The block's own hairlines hide the first row's inner border, as
    // antd-mobile's `list-body-inner { margin-top: -1px }` does.
    let inner = view()
        .flex_col()
        .w_full()
        .mt(px(if card { 0.0 } else { -1.0 }));
    el = el.child(body.child(inner.child(props.children)));
    el
}

/// Props of [`ListItem`] (`List.Item`).
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ListItemProps {
    /// Title text.
    pub title: Prop<SharedString>,
    /// 13pt grey line under the title.
    #[prop(default)]
    /// Second line of text.
    pub description: Prop<Option<SharedString>>,
    /// Leading content (an icon, an avatar, a checkbox).
    #[prop(default)]
    /// Leading slot.
    pub prefix: Prop<Option<Slot>>,
    /// Trailing 15pt grey text.
    #[prop(default)]
    /// Trailing text.
    pub extra: Prop<Option<SharedString>>,
    /// Draw the `›` chevron.
    #[prop(default)]
    /// Draw the trailing arrow.
    pub arrow: Prop<bool>,
    /// Refuses presses and dims to 40%.
    #[prop(default)]
    /// Dim to 40% and refuse input.
    pub disabled: Prop<bool>,
    /// Trailing content after `extra`.
    #[prop(default)]
    /// Content.
    pub children: Prop<Children>,
}

/// Events of [`ListItem`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ListItemEvent {
    /// The row was pressed.
    Press,
}

/// antd-mobile `List.Item`: a 12pt-inset row with a 1pt hairline on top.
#[component]
pub fn ListItem(props: ListItemProps, cx: Scope<ListItemEvent>) -> impl IntoElement {
    let disabled = props.disabled.get();

    let mut main = view().flex_col().flex_1().py(px(12.0));
    main = main.child(
        view()
            .text_size(px(tokens::FONT_SIZE_9))
            .text_color(tokens::text())
            .child(text(props.title.get())),
    );
    if let Some(description) = props.description.get() {
        main = main.child(
            view()
                .mt(px(2.0))
                .text_size(px(tokens::FONT_SIZE_MAIN))
                .text_color(tokens::weak())
                .child(text(description)),
        );
    }

    let mut content = view()
        .flex_row()
        .items_center()
        .pl(px(12.0))
        .pr(px(12.0))
        .border_t(px(1.0))
        .border_color(tokens::border())
        .bg(tokens::background());

    if let Some(prefix) = props.prefix.get() {
        content = content.child(view().pr(px(12.0)).child(prefix.element()));
    }
    content = content.child(main);

    if let Some(extra) = props.extra.get() {
        content = content.child(
            view()
                .pl(px(12.0))
                .text_size(px(tokens::FONT_SIZE_7))
                .text_color(tokens::weak())
                .child(text(extra)),
        );
    }
    if props.arrow.get() {
        content = content.child(
            view()
                .pl(px(4.0))
                .text_size(px(19.0))
                .text_color(tokens::light())
                .child(text("›")),
        );
    }
    content = content.child(props.children);

    view()
        .flex_col()
        .w_full()
        .child(content)
        .when(disabled, |s| s.opacity(0.4))
        .on_press(move |_: &()| {
            if !disabled {
                cx.emit(ListItemEvent::Press);
            }
        })
}

// ---------------------------------------------------------------------------
// CheckList
// ---------------------------------------------------------------------------

/// One row of a [`CheckList`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct CheckListItem {
    /// Stable key.
    pub key: SharedString,
    /// Title text.
    pub title: SharedString,
    #[prop(default)]
    /// Second line of text.
    pub description: Option<SharedString>,
    #[prop(default)]
    /// Dim to 40% and refuse input.
    pub disabled: bool,
}

/// Props of [`CheckList`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CheckListProps {
    #[prop(default)]
    /// Rows, tabs or steps.
    pub items: Prop<Vec<CheckListItem>>,
    /// Checked keys.
    #[prop(default)]
    /// Current value.
    pub value: Prop<Vec<SharedString>>,
    /// Only one row checked at a time (radio look).
    #[prop(default)]
    /// Only one row checked.
    pub single: Prop<bool>,
    /// Grey caption above the rows.
    #[prop(default)]
    /// Caption above the rows.
    pub header: Prop<Option<SharedString>>,
}

/// Events of [`CheckList`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CheckListEvent {
    /// The new checked keys.
    #[args(value)]
    /// Emitted when the value changes.
    Change(Vec<SharedString>),
}

/// antd-mobile `CheckList`: a `List` whose rows carry a checkbox (or a radio
/// when `single`).
#[component]
pub fn CheckList(props: CheckListProps, cx: Scope<CheckListEvent>) -> impl IntoElement {
    let items = props.items.get();
    let selected = props.value.get();
    let single = props.single.get();

    let mut outer = view().flex_col().w_full();

    let mut rows = view().flex_col().w_full();
    for item in items {
        let key = item.key.clone();
        let checked = selected.iter().any(|k| k == &key);
        let disabled = item.disabled;
        let mut next = selected.clone();
        if single {
            next = vec![key.clone()];
        } else if checked {
            next.retain(|k| k != &key);
        } else {
            next.push(key.clone());
        }

        let mut row = view()
            .flex_row()
            .items_center()
            .w_full()
            .pl(px(12.0))
            .pr(px(12.0))
            .border_t(px(1.0))
            .border_color(tokens::border())
            .py(px(12.0))
            .gap(px(8.0));

        row = row.child(
            view()
                .size(px(22.0))
                .rounded(px(if single { 22.0 } else { 22.0 }))
                .border_1()
                .border_color(if checked {
                    tokens::primary()
                } else {
                    tokens::light()
                })
                .bg(if checked {
                    tokens::primary()
                } else {
                    tokens::background()
                })
                .items_center()
                .justify_center()
                .text_size(px(12.0))
                .text_color(tokens::solid())
                .child(if checked {
                    Some(text(if single { "●" } else { "✓" }).into_element())
                } else {
                    None
                }),
        );

        let mut main = view().flex_col().flex_1();
        main = main.child(
            view()
                .text_size(px(tokens::FONT_SIZE_9))
                .text_color(tokens::text())
                .child(text(item.title.clone())),
        );
        if let Some(description) = item.description.clone() {
            main = main.child(
                view()
                    .mt(px(2.0))
                    .text_size(px(tokens::FONT_SIZE_MAIN))
                    .text_color(tokens::weak())
                    .child(text(description)),
            );
        }
        row = row.child(main);

        if !disabled {
            row = row.on_press(move |_: &()| cx.emit(CheckListEvent::Change(next.clone())));
        }
        rows = rows.child(row.when(disabled, |s| s.opacity(0.4)));
    }

    if let Some(header) = props.header.get() {
        outer = outer.child(
            view()
                .px(px(12.0))
                .py(px(8.0))
                .text_size(px(tokens::FONT_SIZE_7))
                .text_color(tokens::weak())
                .child(text(header)),
        );
    }
    outer.child(rows)
}
