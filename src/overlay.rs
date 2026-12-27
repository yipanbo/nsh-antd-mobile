//! antd-mobile overlays and feedback: `Mask`, `Popup`, `CenterPopup`,
//! `Modal`, `ActionSheet`, and the imperative `dialog.*` / `toast.*` hosts.
//!
//! Bottom panels use `nsh/base`'s sheet (backdrop, swipe-to-close, Escape,
//! focus), which behaves as antd-mobile's `Popup` / `ActionSheet` / `Picker`
//! do on a phone; centered dialogs are `overlay`s drawn over the root view.

use std::cell::RefCell;
use std::time::{Duration, Instant};

use nsh_core::prelude::*;

use crate::tokens;

// ---------------------------------------------------------------------------
// Mask
// ---------------------------------------------------------------------------

/// Props of [`Mask`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MaskProps {
    /// 0–1 black veil (antd-mobile's default is `rgba(0,0,0,0.55)`).
    #[prop(default = 0.55)]
    /// Veil strength from 0 to 1.
    pub opacity: Prop<f32>,
    /// Draw it on the overlay layer above the whole app (default true).
    #[prop(default = true)]
    /// Draw on the overlay layer.
    pub full_screen: Prop<bool>,
    #[prop(default)]
    /// Content.
    pub children: Prop<Children>,
}

/// Events of [`Mask`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MaskEvent {
    /// The veil was pressed.
    Press,
}

fn veil(opacity: f32) -> View {
    view()
        .absolute()
        .top(px(0.0))
        .left(px(0.0))
        .w_full()
        .h_full()
        .bg(AdaptiveColor::rgb(0x000000, 0x000000).opacity(opacity))
}

/// antd-mobile `Mask`: a 55% black veil.
#[component]
pub fn Mask(props: MaskProps, cx: Scope<MaskEvent>) -> impl IntoElement {
    let content = veil(props.opacity.get())
        .items_center()
        .justify_center()
        .on_press(move |_: &()| cx.emit(MaskEvent::Press))
        .child(props.children);
    if props.full_screen.get() {
        overlay()
            .absolute()
            .top(px(0.0))
            .left(px(0.0))
            .w_full()
            .h_full()
            .z_index(1000)
            .child(content)
            .into_element()
    } else {
        view().child(content).into_element()
    }
}

// ---------------------------------------------------------------------------
// Popup
// ---------------------------------------------------------------------------

/// Which edge a [`Popup`] slides from.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PopupPosition {
    #[default]
    Bottom,
    Top,
    Left,
    Right,
}

/// Props of [`Popup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PopupProps {
    /// Controlled visibility.
    #[prop(default)]
    /// Controlled visibility.
    pub visible: Prop<bool>,
    #[prop(default)]
    /// Edge the panel slides from.
    pub position: Prop<PopupPosition>,
    /// Corner radius in points on the side that faces the screen.
    #[prop(default = 8.0)]
    /// Corner radius in points.
    pub radius: Prop<f32>,
    /// Draw the `×` close button.
    #[prop(default)]
    /// Draw the close button.
    pub closable: Prop<bool>,
    /// A press on the veil closes it (default true).
    #[prop(default = true)]
    /// A press on the veil closes it.
    pub mask_closable: Prop<bool>,
    /// Content.
    pub children: Prop<Children>,
}

/// Events of [`Popup`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PopupEvent {
    /// The sheet asked to close (veil, swipe, Escape, close button).
    #[args(visible)]
    /// Emitted when the surface asks to open or close.
    VisibleChange(bool),
    /// The `×` was pressed.
    Close,
}

/// antd-mobile `Popup`: a panel at an edge over a veil, on `nsh/base`'s
/// sheet.
#[component]
pub fn Popup(props: PopupProps, cx: Scope<PopupEvent>) -> impl IntoElement {
    let radius = props.radius.get();
    let position = props.position.get();
    let side = match position {
        PopupPosition::Bottom => Placement::Bottom,
        PopupPosition::Top => Placement::Top,
        PopupPosition::Left => Placement::Left,
        PopupPosition::Right => Placement::Right,
    };

    let mut panel = view().flex_col().bg(tokens::background());
    panel = match position {
        PopupPosition::Bottom => panel.w_full().rounded_t(px(radius)).pb_safe_area(),
        PopupPosition::Top => panel.w_full().rounded_b(px(radius)).pt_safe_area(),
        PopupPosition::Left => panel.h_full().w(px(300.0)).rounded_r(px(radius)),
        PopupPosition::Right => panel.h_full().w(px(300.0)).rounded_l(px(radius)),
    };

    if props.closable.get() {
        panel = panel.child(
            view()
                .w_full()
                .items_end()
                .px(px(8.0))
                .py(px(8.0))
                .on_press(move |_: &()| cx.emit(PopupEvent::Close))
                .child(
                    view()
                        .text_size(px(18.0))
                        .text_color(tokens::weak())
                        .child(text("×")),
                ),
        );
    }
    panel = panel.child(view().flex_col().w_full().child(props.children));

    nsh_base::sheet()
        .open(move || Some(props.visible.get()))
        .side(side)
        .close_on_swipe(true)
        .close_on_backdrop_press(props.mask_closable)
        .popup_style(move |s| {
            let s = s.bg(tokens::background()).overflow_hidden();
            if matches!(
                props.position.get(),
                PopupPosition::Bottom | PopupPosition::Top
            ) {
                s.w_full()
            } else {
                s
            }
        })
        .on_open_change(move |e: &nsh_base::SheetEvent| {
            if let nsh_base::SheetEvent::OpenChange(open, _) = e {
                cx.emit(PopupEvent::VisibleChange(*open));
            }
        })
        .child(panel)
}

// ---------------------------------------------------------------------------
// CenterPopup
// ---------------------------------------------------------------------------

/// Props of [`CenterPopup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CenterPopupProps {
    #[prop(default)]
    /// Controlled visibility.
    pub visible: Prop<bool>,
    /// A press on the veil closes it (default true).
    #[prop(default = true)]
    /// A press on the veil closes it.
    pub mask_closable: Prop<bool>,
    /// Content.
    pub children: Prop<Children>,
}

/// Events of [`CenterPopup`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CenterPopupEvent {
    /// The veil was pressed.
    MaskPress,
}

/// The overlay every centered antd-mobile surface uses: veil, then the card
/// at 280pt with 75vw of maximum width.
fn center_overlay(visible: bool, card: AnyElement, on_mask: std::rc::Rc<dyn Fn()>) -> AnyElement {
    if visible {
        overlay()
            .absolute()
            .top(px(0.0))
            .left(px(0.0))
            .w_full()
            .h_full()
            .z_index(1000)
            .items_center()
            .justify_center()
            .child(veil(0.55).on_press(move |_: &()| on_mask()))
            .child(view().w_full().max_w(px(300.0)).px(px(24.0)).child(card))
            .into_element()
    } else {
        view().into_element()
    }
}

/// antd-mobile `CenterPopup`: a 75vw card centered over the veil.
#[component]
pub fn CenterPopup(props: CenterPopupProps, cx: Scope<CenterPopupEvent>) -> impl IntoElement {
    let close_on_mask = props.mask_closable.get();
    let card = view()
        .w_full()
        .rounded(px(tokens::RADIUS_M))
        .bg(tokens::background())
        .overflow_hidden()
        .child(props.children);
    center_overlay(
        props.visible.get(),
        card.into_element(),
        std::rc::Rc::new(move || {
            if close_on_mask {
                cx.emit(CenterPopupEvent::MaskPress);
            }
        }),
    )
}

// ---------------------------------------------------------------------------
// Modal
// ---------------------------------------------------------------------------

/// Props of [`Modal`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ModalProps {
    #[prop(default)]
    /// Controlled visibility.
    pub visible: Prop<bool>,
    #[prop(default)]
    /// Title text.
    pub title: Prop<Option<SharedString>>,
    /// Body text when no `children` are given.
    #[prop(default)]
    /// Body text.
    pub content: Prop<Option<SharedString>>,
    /// A single full-width `知道了` (default) instead of `取消` + `确定`.
    #[prop(default = true)]
    /// Single confirming button.
    pub simple: Prop<bool>,
    #[prop(default = true)]
    /// Draw the close cross.
    pub show_close: Prop<bool>,
    /// Content.
    pub children: Prop<Children>,
}

/// Events of [`Modal`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ModalEvent {
    /// Visibility asked to change.
    #[args(visible)]
    /// Emitted when the surface asks to open or close.
    VisibleChange(bool),
    /// The confirming button was pressed.
    Confirm,
    /// The cancel button was pressed.
    Cancel,
}

/// antd-mobile `Modal`: a centered 280pt card with a hairline footer.
#[component]
pub fn Modal(props: ModalProps, cx: Scope<ModalEvent>) -> impl IntoElement {
    let simple = props.simple.get();

    let mut footer = view()
        .flex_row()
        .items_stretch()
        .border_t(px(tokens::HAIRLINE))
        .border_color(tokens::border());

    if !simple {
        footer = footer
            .child(
                view()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .py(px(14.0))
                    .text_size(px(tokens::FONT_SIZE_10))
                    .text_color(tokens::text_secondary())
                    .on_press(move |_: &()| cx.emit(ModalEvent::Cancel))
                    .child(text("取消")),
            )
            .child(view().w(px(tokens::HAIRLINE)).bg(tokens::border()));
    }
    footer = footer.child(
        view()
            .flex_1()
            .items_center()
            .justify_center()
            .py(px(14.0))
            .text_size(px(tokens::FONT_SIZE_10))
            .text_color(tokens::primary())
            .on_press(move |_: &()| cx.emit(ModalEvent::Confirm))
            .child(text(if simple { "知道了" } else { "确定" })),
    );

    let card = view()
        .flex_col()
        .w_full()
        .pt(px(20.0))
        .rounded(px(tokens::RADIUS_M))
        .bg(tokens::background())
        .overflow_hidden()
        .child(
            view()
                .px(px(12.0))
                .text_center()
                .text_size(px(tokens::FONT_SIZE_10))
                .font_weight(FontWeight(700))
                .text_color(tokens::text())
                .child(props.title.get().map(|t| text(t).into_element())),
        )
        .child(
            view()
                .px(px(12.0))
                .pt(px(8.0))
                .pb(px(20.0))
                .text_center()
                .text_size(px(tokens::FONT_SIZE_7))
                .text_color(tokens::text())
                .child(props.children)
                .child(props.content.get().map(|c| text(c).into_element())),
        )
        .child(footer);

    center_overlay(
        props.visible.get(),
        card.into_element(),
        std::rc::Rc::new(move || cx.emit(ModalEvent::VisibleChange(false))),
    )
}

// ---------------------------------------------------------------------------
// Imperative dialog
// ---------------------------------------------------------------------------

/// Options of `dialog.show`.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct DialogOptions {
    /// Title line (default `提示`).
    #[prop(default)]
    /// Title text.
    pub title: SharedString,
    /// Body text.
    #[prop(default)]
    /// Body text.
    pub content: SharedString,
    /// Affirming button text (default `确定`).
    #[prop(default)]
    /// Text of the confirming key.
    pub confirm_text: Option<SharedString>,
    /// Dismissing button text (default `取消`).
    #[prop(default)]
    pub cancel_text: Option<SharedString>,
    /// Two buttons instead of one.
    #[prop(default)]
    pub confirm: bool,
}

#[derive(Debug, Clone, PartialEq)]
struct DialogState {
    title: SharedString,
    content: SharedString,
    confirm_text: SharedString,
    cancel_text: SharedString,
    confirm: bool,
}

thread_local! {
    static DIALOG_CURRENT: RefCell<Option<DialogState>> = const { RefCell::new(None) };
}

/// antd-mobile's imperative `dialog` API. Place a [`DialogHost`] once in the
/// tree to render what it shows.
#[allow(non_camel_case_types)]
#[module]
#[derive(Debug)]
pub struct dialog;

#[module]
impl dialog {
    /// One-button dialog: `dialog.alert("Saved")`.
    pub fn alert(content: SharedString) {
        show(
            SharedString::from("提示"),
            content,
            SharedString::from("确定"),
            SharedString::from("取消"),
            false,
        );
    }

    /// Two-button dialog: `dialog.confirm("Delete?")`.
    pub fn confirm(content: SharedString) {
        show(
            SharedString::from("提示"),
            content,
            SharedString::from("确定"),
            SharedString::from("取消"),
            true,
        );
    }

    /// Dialog with full options.
    pub fn show(options: DialogOptions) {
        show(
            options.title,
            options.content,
            options
                .confirm_text
                .unwrap_or_else(|| SharedString::from("确定")),
            options
                .cancel_text
                .unwrap_or_else(|| SharedString::from("取消")),
            options.confirm,
        );
    }

    /// Dismiss the visible dialog.
    pub fn clear() {
        DIALOG_CURRENT.with(|d| *d.borrow_mut() = None);
    }
}

fn show(
    title: SharedString,
    content: SharedString,
    confirm_text: SharedString,
    cancel_text: SharedString,
    confirm: bool,
) {
    DIALOG_CURRENT.with(|d| {
        *d.borrow_mut() = Some(DialogState {
            title,
            content,
            confirm_text,
            cancel_text,
            confirm,
        });
    });
}

/// Props of [`DialogHost`] (no fields).
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DialogHostProps {}

/// Renders the dialog `dialog.*` shows. Place once near the app root.
#[component]
pub fn DialogHost(_props: DialogHostProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let current = signal(Option::<DialogState>::None);
    let last = RefCell::new(Option::<DialogState>::None);
    set_interval(Duration::from_millis(50), move || {
        let next = DIALOG_CURRENT.with(|d| d.borrow().clone());
        if *last.borrow() != next {
            *last.borrow_mut() = next.clone();
            current.set(next);
        }
    });

    when(
        move || current.get().is_some(),
        move || {
            let state = current.get().unwrap_or(DialogState {
                title: SharedString::default(),
                content: SharedString::default(),
                confirm_text: SharedString::from("确定"),
                cancel_text: SharedString::from("取消"),
                confirm: false,
            });
            let two_buttons = state.confirm;

            let mut footer = view()
                .flex_row()
                .items_stretch()
                .border_t(px(tokens::HAIRLINE))
                .border_color(tokens::border());

            if two_buttons {
                footer = footer
                    .child(
                        view()
                            .flex_1()
                            .items_center()
                            .justify_center()
                            .py(px(14.0))
                            .text_size(px(tokens::FONT_SIZE_10))
                            .text_color(tokens::text_secondary())
                            .on_press(move |_: &()| DIALOG_CURRENT.with(|d| *d.borrow_mut() = None))
                            .child(text(state.cancel_text.clone())),
                    )
                    .child(view().w(px(tokens::HAIRLINE)).bg(tokens::border()));
            }
            footer = footer.child(
                view()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .py(px(14.0))
                    .text_size(px(tokens::FONT_SIZE_10))
                    .text_color(tokens::primary())
                    .on_press(move |_: &()| DIALOG_CURRENT.with(|d| *d.borrow_mut() = None))
                    .child(text(state.confirm_text.clone())),
            );

            let card = view()
                .flex_col()
                .w_full()
                .pt(px(20.0))
                .bg(tokens::background())
                .rounded(px(tokens::RADIUS_M))
                .overflow_hidden()
                .child(
                    view()
                        .px(px(12.0))
                        .text_center()
                        .text_size(px(tokens::FONT_SIZE_10))
                        .font_weight(FontWeight(700))
                        .text_color(tokens::text())
                        .child(text(state.title.clone())),
                )
                .child(
                    view()
                        .px(px(12.0))
                        .pt(px(8.0))
                        .pb(px(20.0))
                        .text_center()
                        .text_size(px(tokens::FONT_SIZE_7))
                        .text_color(tokens::text())
                        .child(text(state.content.clone())),
                )
                .child(footer);

            overlay()
                .absolute()
                .top(px(0.0))
                .left(px(0.0))
                .w_full()
                .h_full()
                .z_index(1000)
                .items_center()
                .justify_center()
                .child(veil(0.55))
                .child(view().w(px(280.0)).child(card))
        },
    )
}

// ---------------------------------------------------------------------------
// Imperative toast
// ---------------------------------------------------------------------------

/// Icon of a `toast.show`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ToastIcon {
    #[default]
    None,
    Success,
    Fail,
    Loading,
}

/// Options of `toast.show_with`.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct ToastOptions {
    /// The text.
    #[prop(default)]
    /// Body text.
    pub content: SharedString,
    #[prop(default)]
    /// Leading glyph.
    pub icon: ToastIcon,
    /// Milliseconds on screen (default 2000; `loading` stays until cleared).
    #[prop(default)]
    /// Milliseconds on screen.
    pub duration: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
struct ToastState {
    content: SharedString,
    icon: ToastIcon,
    until: Option<Instant>,
}

thread_local! {
    static TOAST_CURRENT: RefCell<Option<ToastState>> = const { RefCell::new(None) };
}

/// antd-mobile's imperative `toast` API. Place a [`ToastHost`] once in the
/// tree to render it.
#[allow(non_camel_case_types)]
#[module]
#[derive(Debug)]
pub struct toast;

#[module]
impl toast {
    /// Show text: `toast.show("Saved")`.
    pub fn show(content: SharedString) {
        push(content, ToastIcon::None, Some(2000.0));
    }

    /// Show the success check.
    pub fn success(content: SharedString) {
        push(content, ToastIcon::Success, Some(2000.0));
    }

    /// Show the failure cross.
    pub fn fail(content: SharedString) {
        push(content, ToastIcon::Fail, Some(2000.0));
    }

    /// Show the spinner; it stays until `toast.clear()`.
    pub fn show_loading(content: SharedString) {
        push(content, ToastIcon::Loading, None);
    }

    /// Show with full options.
    pub fn show_with(options: ToastOptions) {
        let duration = match options.icon {
            ToastIcon::Loading => None,
            _ => Some(options.duration.unwrap_or(2000.0)),
        };
        push(options.content, options.icon, duration);
    }

    /// Hide the toast.
    pub fn clear() {
        TOAST_CURRENT.with(|t| *t.borrow_mut() = None);
    }
}

fn push(content: SharedString, icon: ToastIcon, duration_ms: Option<f64>) {
    let until = duration_ms.and_then(|ms| {
        (ms.is_finite() && ms >= 0.0).then(|| Instant::now() + Duration::from_secs_f64(ms / 1000.0))
    });
    TOAST_CURRENT.with(|t| {
        *t.borrow_mut() = Some(ToastState {
            content,
            icon,
            until,
        });
    });
}

fn toast_icon_view(icon: ToastIcon) -> Option<AnyElement> {
    match icon {
        ToastIcon::None => None,
        ToastIcon::Success => Some(
            view()
                .text_size(px(36.0))
                .text_color(tokens::solid())
                .child(text("✓"))
                .into_element(),
        ),
        ToastIcon::Fail => Some(
            view()
                .text_size(px(36.0))
                .text_color(tokens::solid())
                .child(text("✕"))
                .into_element(),
        ),
        ToastIcon::Loading => Some(
            view()
                .size(px(36.0))
                .rounded_full()
                .border(px(3.0))
                .border_color(tokens::solid().opacity(0.3))
                .border_t_color(tokens::solid())
                .animate_spin()
                .into_element(),
        ),
    }
}

/// Props of [`ToastHost`] (no fields).
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToastHostProps {}

/// Renders the toast `toast.*` shows: a dark 70% card in the middle of the
/// screen. Place once near the app root.
#[component]
pub fn ToastHost(_props: ToastHostProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let current = signal(Option::<ToastState>::None);
    let last = RefCell::new(Option::<ToastState>::None);
    set_interval(Duration::from_millis(50), move || {
        let mut next = TOAST_CURRENT.with(|t| t.borrow().clone());
        if let Some(state) = &next {
            if let Some(until) = state.until {
                if Instant::now() >= until {
                    TOAST_CURRENT.with(|t| *t.borrow_mut() = None);
                    next = None;
                }
            }
        }
        if *last.borrow() != next {
            *last.borrow_mut() = next.clone();
            current.set(next);
        }
    });

    when(
        move || current.get().is_some(),
        move || {
            let state = current.get().unwrap_or(ToastState {
                content: SharedString::default(),
                icon: ToastIcon::None,
                until: None,
            });
            let icon = toast_icon_view(state.icon);
            let with_icon = icon.is_some();
            let mut card = view()
                .flex_col()
                .items_center()
                .justify_center()
                .max_w(px(204.0))
                .rounded(px(tokens::RADIUS_M))
                .bg(AdaptiveColor::rgb(0x000000, 0x000000).opacity(0.7))
                .px(px(12.0))
                .py(px(12.0));

            if with_icon {
                card = card.px(px(24.0)).py(px(24.0)).min_w(px(110.0));
                if let Some(icon) = icon {
                    card = card.child(icon).child(view().h(px(8.0)));
                }
            }
            card = card.child(
                view()
                    .text_size(px(tokens::FONT_SIZE_7))
                    .text_color(tokens::solid())
                    .child(text(state.content.clone())),
            );

            overlay()
                .absolute()
                .top(px(0.0))
                .left(px(0.0))
                .w_full()
                .h_full()
                .z_index(1002)
                .items_center()
                .justify_center()
                .child(card)
        },
    )
}

// ---------------------------------------------------------------------------
// ActionSheet
// ---------------------------------------------------------------------------

/// One button of an [`ActionSheet`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct ActionSheetAction {
    /// Stable key.
    pub key: SharedString,
    /// Draw the percent text.
    pub text: SharedString,
    #[prop(default)]
    /// Second line of text.
    pub description: Option<SharedString>,
    #[prop(default)]
    /// Destructive styling.
    pub danger: bool,
    #[prop(default)]
    /// Bold text.
    pub bold: bool,
    #[prop(default)]
    /// Dim to 40% and refuse input.
    pub disabled: bool,
}

/// Props of [`ActionSheet`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ActionSheetProps {
    #[prop(default)]
    /// Controlled visibility.
    pub visible: Prop<bool>,
    /// Grey line above the buttons.
    #[prop(default)]
    /// Trailing text.
    pub extra: Prop<Option<SharedString>>,
    #[prop(default)]
    /// Action rows.
    pub actions: Prop<Vec<ActionSheetAction>>,
    /// Text of the cancel row (default `取消`).
    #[prop(default)]
    pub cancel_text: Prop<Option<SharedString>>,
    #[prop(default)]
    /// Content.
    pub children: Prop<Children>,
}

/// Events of [`ActionSheet`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ActionSheetEvent {
    /// An action was chosen.
    #[args(key)]
    /// Emitted when a row is chosen.
    Select(SharedString),
    /// Visibility asked to change.
    #[args(visible)]
    /// Emitted when the surface asks to open or close.
    VisibleChange(bool),
    /// The cancel row was pressed.
    Cancel,
}

/// antd-mobile `ActionSheet`: 18pt buttons in a bottom sheet, the cancel row
/// on the grey fill.
#[component]
pub fn ActionSheet(props: ActionSheetProps, cx: Scope<ActionSheetEvent>) -> impl IntoElement {
    let actions = props.actions.get();
    let mut panel = view().flex_col().w_full().bg(tokens::background());

    if let Some(extra) = props.extra.get() {
        panel = panel.child(
            view()
                .items_center()
                .px(px(12.0))
                .py(px(18.0))
                .border_b(px(1.0))
                .border_color(tokens::border())
                .text_size(px(tokens::FONT_SIZE_7))
                .text_color(tokens::weak())
                .child(text(extra)),
        );
    }

    for action in actions {
        let key = action.key.clone();
        let disabled = action.disabled;
        panel = panel.child(
            view()
                .flex_col()
                .items_center()
                .justify_center()
                .py(px(16.0))
                .border_b(px(1.0))
                .border_color(tokens::border())
                .when(disabled, |s| s.opacity(0.4))
                .on_press(move |_: &()| {
                    if !disabled {
                        cx.emit(ActionSheetEvent::Select(key.clone()));
                    }
                })
                .child(
                    view()
                        .text_size(px(tokens::FONT_SIZE_10))
                        .text_color(if action.danger {
                            tokens::danger()
                        } else {
                            tokens::text()
                        })
                        .font_weight(if action.bold {
                            FontWeight(700)
                        } else {
                            FontWeight(400)
                        })
                        .child(text(action.text.clone())),
                )
                .child(action.description.clone().map(|d| {
                    view()
                        .pt(px(4.0))
                        .text_size(px(tokens::FONT_SIZE_6))
                        .text_color(tokens::weak())
                        .child(text(d))
                        .into_element()
                })),
        );
    }

    panel = panel
        .child(
            view()
                .items_center()
                .justify_center()
                .py(px(16.0))
                .bg(tokens::box_fill())
                .text_size(px(tokens::FONT_SIZE_10))
                .text_color(tokens::text())
                .on_press(move |_: &()| cx.emit(ActionSheetEvent::Cancel))
                .child(text(
                    props
                        .cancel_text
                        .get()
                        .unwrap_or_else(|| SharedString::from("取消")),
                )),
        )
        .child(props.children);

    nsh_base::sheet()
        .open(move || Some(props.visible.get()))
        .side(Placement::Bottom)
        .close_on_swipe(true)
        .popup_style(|s| {
            s.bg(tokens::background())
                .w_full()
                .rounded_t(px(tokens::RADIUS_M))
                .overflow_hidden()
        })
        .on_open_change(move |e: &nsh_base::SheetEvent| {
            if let nsh_base::SheetEvent::OpenChange(open, _) = e {
                cx.emit(ActionSheetEvent::VisibleChange(*open));
            }
        })
        .child(panel)
}
