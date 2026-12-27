//! antd-mobile layout primitives: `Divider`, `Space`, `Grid` + `Grid.Item`,
//! `SafeArea`, `Footer`.

use nsh_core::prelude::*;

use crate::tokens;

// ---------------------------------------------------------------------------
// Divider
// ---------------------------------------------------------------------------

/// Where the text of a horizontal [`Divider`] sits.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DividerContentPosition {
    Left,
    #[default]
    Center,
    Right,
}

/// Props of [`Divider`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DividerProps {
    /// Vertical rule for toolbars instead of a horizontal one.
    #[prop(default)]
    /// Label above the control.
    pub vertical: Prop<bool>,
    /// Text in the middle of the line.
    #[prop(default)]
    /// Body text.
    pub content: Prop<Option<SharedString>>,
    /// Where that text sits.
    #[prop(default)]
    pub content_position: Prop<DividerContentPosition>,
}

/// antd-mobile `Divider`: 16pt margins, 1pt `--adm-color-border` lines.
#[component]
pub fn Divider(props: DividerProps) -> impl IntoElement {
    if props.vertical.get() {
        return view()
            .w(px(1.0))
            .h(px(tokens::FONT_SIZE_7 * 0.9))
            .mx(px(16.0))
            .bg(tokens::border())
            .into_element();
    }

    let content = props.content.get();
    let position = props.content_position.get();
    let line = || view().flex_1().h(px(1.0)).bg(tokens::border());

    let mut row = view().flex_row().items_center().my(px(16.0));
    if position != DividerContentPosition::Right {
        row = row.child(line());
    }
    if let Some(content) = content {
        row = row.child(
            view()
                .px(px(16.0))
                .text_size(px(tokens::FONT_SIZE_6))
                .text_color(tokens::weak())
                .child(text(content)),
        );
    }
    if position != DividerContentPosition::Left {
        row = row.child(line());
    }
    row.into_element()
}

// ---------------------------------------------------------------------------
// Space
// ---------------------------------------------------------------------------

/// `direction` of [`Space`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SpaceDirection {
    #[default]
    Horizontal,
    Vertical,
}

/// Cross-axis alignment.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SpaceAlign {
    Start,
    #[default]
    Center,
    End,
    Baseline,
}

/// Main-axis distribution.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SpaceJustify {
    #[default]
    Start,
    End,
    Center,
    Between,
    Around,
    Evenly,
}

/// Props of [`Space`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SpaceProps {
    #[prop(default)]
    /// Row or column.
    pub direction: Prop<SpaceDirection>,
    /// Gap in points; antd-mobile's default is 8.
    #[prop(default = 8.0)]
    /// Space between children, in points.
    pub gap: Prop<f32>,
    #[prop(default)]
    /// Cross-axis alignment.
    pub align: Prop<SpaceAlign>,
    #[prop(default)]
    /// Main-axis distribution.
    pub justify: Prop<SpaceJustify>,
    /// Wrap onto more lines when horizontal.
    #[prop(default)]
    /// Wrap long text.
    pub wrap: Prop<bool>,
    /// Take the whole width instead of shrinking to content.
    #[prop(default)]
    /// Fill the available width.
    pub block: Prop<bool>,
    /// Content.
    pub children: Prop<Children>,
}

/// antd-mobile `Space`: an 8pt-gap row or column.
#[component]
pub fn Space(props: SpaceProps) -> impl IntoElement {
    let gap = props.gap.get();
    let mut el = view().gap(px(gap));

    el = match props.direction.get() {
        SpaceDirection::Horizontal => el.flex_row(),
        SpaceDirection::Vertical => el.flex_col(),
    };
    el = match props.align.get() {
        SpaceAlign::Start => el.items_start(),
        SpaceAlign::Center => el.items_center(),
        SpaceAlign::End => el.items_end(),
        SpaceAlign::Baseline => el.items_baseline(),
    };
    el = match props.justify.get() {
        SpaceJustify::Start => el.justify_start(),
        SpaceJustify::End => el.justify_end(),
        SpaceJustify::Center => el.justify_center(),
        SpaceJustify::Between => el.justify_between(),
        SpaceJustify::Around => el.justify_around(),
        SpaceJustify::Evenly => el.justify_evenly(),
    };
    if props.wrap.get() {
        el = el.flex_wrap();
    }
    if props.block.get() {
        el = el.w_full();
    }
    el.child(props.children)
}

// ---------------------------------------------------------------------------
// Grid
// ---------------------------------------------------------------------------

/// Props of [`Grid`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct GridProps {
    /// Equal columns. antd-mobile's default is 4.
    #[prop(default = 4)]
    /// Column count or column data.
    pub columns: Prop<u16>,
    /// Gap between cells in points (antd-mobile's `--gap`, default 0).
    #[prop(default = 0.0)]
    /// Space between children, in points.
    pub gap: Prop<f32>,
    /// Content.
    pub children: Prop<Children>,
}

/// antd-mobile `Grid`: a CSS grid of `columns` equal tracks.
#[component]
pub fn Grid(props: GridProps) -> impl IntoElement {
    view()
        .grid()
        .grid_cols(props.columns)
        .gap(px(props.gap.get()))
        .w_full()
        .child(props.children)
}

/// Props of [`GridItem`] (`Grid.Item`).
#[derive(Debug, Clone, PartialEq, Props)]
pub struct GridItemProps {
    /// How many columns the cell takes (default 1).
    #[prop(default)]
    /// How many columns to take.
    pub span: Prop<u16>,
    /// Content.
    pub children: Prop<Children>,
}

/// One cell of a [`Grid`]; `span` columns wide.
#[component]
pub fn GridItem(props: GridItemProps) -> impl IntoElement {
    view()
        .col_span(props.span)
        .min_w(px(0.0))
        .child(props.children)
}

// ---------------------------------------------------------------------------
// SafeArea
// ---------------------------------------------------------------------------

/// Which edge of the screen [`SafeArea`] pads.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SafeAreaPosition {
    #[default]
    Top,
    Bottom,
}

/// Props of [`SafeArea`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SafeAreaProps {
    #[prop(default)]
    /// Edge the panel slides from.
    pub position: Prop<SafeAreaPosition>,
    /// Multiplies the system inset (`--adm-safe-area-multiple`).
    #[prop(default = 1.0)]
    /// Allow several selected.
    pub multiple: Prop<f32>,
}

/// antd-mobile `SafeArea`: fills the notch or the home-indicator inset.
#[component]
pub fn SafeArea(props: SafeAreaProps) -> impl IntoElement {
    let mut el = view().w_full();
    el = match props.position.get() {
        SafeAreaPosition::Top => el.pt_safe_area(),
        SafeAreaPosition::Bottom => el.pb_safe_area(),
    };
    if (props.multiple.get() - 1.0).abs() > f32::EPSILON {
        el = el.h(px(if props.position.get() == SafeAreaPosition::Top {
            0.0
        } else {
            0.0
        }));
    }
    el
}

// ---------------------------------------------------------------------------
// Footer
// ---------------------------------------------------------------------------

/// One chip of a [`Footer`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct FooterChip {
    /// Draw the percent text.
    pub text: SharedString,
    /// Draw it as a link chip (blue on the wathet fill).
    #[prop(default)]
    pub link: bool,
}

/// Props of [`Footer`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FooterProps {
    /// Small print under the rule.
    #[prop(default)]
    /// Label text.
    pub label: Prop<Option<SharedString>>,
    /// Bold line above the chips.
    #[prop(default)]
    /// Body text.
    pub content: Prop<Option<SharedString>>,
    #[prop(default)]
    /// Footer chip links.
    pub chips: Prop<Vec<FooterChip>>,
    /// Legal links, separated by " · ".
    #[prop(default)]
    pub links: Prop<Vec<SharedString>>,
}

/// antd-mobile `Footer`: a ruled label, links, and rounded chips.
#[component]
pub fn Footer(props: FooterProps) -> impl IntoElement {
    let mut el = view()
        .flex_col()
        .items_center()
        .w_full()
        .bg(tokens::background());

    if let Some(label) = props.label.get() {
        el = el.child(
            view()
                .w_full()
                .child(divider().content(Some(label)))
                .text_color(tokens::light()),
        );
    }

    if !props.links.get().is_empty() {
        let links = props.links.get();
        let joined = links
            .iter()
            .map(|l| l.to_string())
            .collect::<Vec<_>>()
            .join(" · ");
        el = el.child(
            view()
                .my(px(8.0))
                .text_size(px(tokens::FONT_SIZE_4))
                .text_color(tokens::primary())
                .child(text(joined)),
        );
    }

    if let Some(content) = props.content.get() {
        el = el.child(
            view()
                .my(px(8.0))
                .flex_row()
                .items_center()
                .text_size(px(tokens::FONT_SIZE_4))
                .text_color(tokens::light())
                .child(text(content)),
        );
    }

    let chips = props.chips.get();
    if !chips.is_empty() {
        let mut row = view().flex_row().items_center().my(px(8.0)).gap(px(20.0));
        for chip in chips {
            row = row.child(
                view()
                    .px(px(12.0))
                    .py(px(4.0))
                    .rounded_full()
                    .bg(if chip.link {
                        tokens::wathet()
                    } else {
                        tokens::box_fill()
                    })
                    .text_size(px(tokens::FONT_SIZE_4))
                    .text_color(if chip.link {
                        tokens::primary()
                    } else {
                        tokens::weak()
                    })
                    .child(text(chip.text)),
            );
        }
        el = el.child(row);
    }

    el.pb_safe_area()
}
