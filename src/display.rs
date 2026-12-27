//! antd-mobile data display: `Avatar`, `Badge`, `Tag`, `Card`, `Image`,
//! `Empty`, `ErrorBlock`, `Skeleton`, `NoticeBar`, `ProgressBar`,
//! `ProgressCircle`, `SpinLoading`, `DotLoading`, `Ellipsis`, `WaterMark`.

use nsh_core::element::ImageSrc;
use nsh_core::prelude::*;

use crate::tokens;

// ---------------------------------------------------------------------------
// Avatar
// ---------------------------------------------------------------------------

/// Props of [`Avatar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AvatarProps {
    /// Picture URL, asset, data URI; the initials show until it loads.
    #[prop(default)]
    pub src: Prop<Option<SharedString>>,
    /// Name, used for the fallback initials and for screen readers.
    #[prop(default)]
    pub name: Prop<Option<SharedString>>,
    /// Box size in points (antd-mobile's default 44).
    #[prop(default = 44.0)]
    /// Size step.
    pub size: Prop<f32>,
    /// Corner radius in points (default 4).
    #[prop(default = 4.0)]
    /// Corner radius in points.
    pub radius: Prop<f32>,
    /// Content shown over the picture (a badge dot, say).
    pub children: Prop<Children>,
}

/// antd-mobile `Avatar`: a 44pt rounded square with initials as fallback.
#[component]
pub fn Avatar(props: AvatarProps) -> impl IntoElement {
    let size = props.size.get();
    let mut el = nsh_base::avatar()
        .size(px(size))
        .name(props.name)
        .image_style(move |s| s.rounded(px(props.radius.get())))
        .fallback_style(move |s| {
            s.size(px(size))
                .rounded(px(props.radius.get()))
                .bg(tokens::box_fill())
                .items_center()
                .justify_center()
                .text_size(px(size * 0.42))
                .text_color(tokens::text_secondary())
        });
    if let Some(src) = props.src.get() {
        el = el.src(ImageSrc::from(src));
    }
    el.child(props.children)
}

// ---------------------------------------------------------------------------
// Badge
// ---------------------------------------------------------------------------

/// Props of [`Badge`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BadgeProps {
    /// Text in the bubble; empty with `dot` draws a dot.
    #[prop(default)]
    /// Body text.
    pub content: Prop<Option<SharedString>>,
    /// A bare dot instead of text.
    #[prop(default)]
    pub dot: Prop<bool>,
    /// Bubble color, `#rrggbb` (default `--adm-color-highlight` = danger).
    #[prop(default)]
    /// Color role.
    pub color: Prop<Option<SharedString>>,
    /// A white ring around the bubble.
    #[prop(default)]
    pub bordered: Prop<bool>,
    /// What the badge marks; the bubble sits on its top-right corner.
    pub children: Prop<Children>,
}

fn parse_hex(value: &str) -> Option<u32> {
    let hex = value.trim().trim_start_matches('#');
    if hex.len() != 6 {
        return None;
    }
    u32::from_str_radix(hex, 16).ok()
}

fn badge_color(custom: Option<SharedString>) -> AdaptiveColor {
    custom
        .and_then(|c| parse_hex(&c))
        .map(|rgb| AdaptiveColor::rgb(rgb, rgb))
        .unwrap_or_else(tokens::danger)
}

/// antd-mobile `Badge`: a pill at the top-right corner of its child.
#[component]
pub fn Badge(props: BadgeProps) -> impl IntoElement {
    let color = badge_color(props.color.get());
    let dot = props.dot.get();
    let has_content = props.content.get().is_some();

    let bubble = view()
        .flex_row()
        .items_center()
        .justify_center()
        .min_w(px(if dot { 10.0 } else { 8.0 }))
        .h(px(if dot { 10.0 } else { 14.0 }))
        .px(px(if dot { 0.0 } else { 4.0 }))
        .rounded_full()
        .bg(color)
        .border_1()
        .border_color(if props.bordered.get() {
            tokens::solid()
        } else {
            AdaptiveColor::TRANSPARENT
        })
        .text_size(px(tokens::FONT_SIZE_1))
        .text_color(tokens::solid())
        .child(if dot {
            None
        } else {
            props.content.get().map(|c| text(c).into_element())
        });

    view().relative().child(props.children).child(
        view()
            .absolute()
            .top(px(0.0))
            .right(px(0.0))
            .translate_x(px(50.0))
            .translate_y(px(-50.0))
            .child(if dot || has_content {
                Some(bubble)
            } else {
                None
            }),
    )
}

// ---------------------------------------------------------------------------
// Tag
// ---------------------------------------------------------------------------

/// antd-mobile Tag colors.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TagColor {
    /// Grey on the box fill.
    #[default]
    Default,
    Primary,
    Success,
    Warning,
    Danger,
}

/// antd-mobile Tag fills.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TagFill {
    /// Tinted background with matching text.
    #[default]
    Solid,
    /// Transparent with a colored border.
    Outline,
}

/// Props of [`Tag`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TagProps {
    #[prop(default)]
    /// Color role.
    pub color: Prop<TagColor>,
    #[prop(default)]
    /// Solid or outline.
    pub fill: Prop<TagFill>,
    /// A pill instead of the 2pt corners.
    #[prop(default)]
    /// Fully rounded.
    pub round: Prop<bool>,
    /// Content.
    pub children: Prop<Children>,
}

/// antd-mobile `Tag`: 11pt text, 2pt/4pt padding, 2pt radius.
#[component]
pub fn Tag(props: TagProps) -> impl IntoElement {
    let color = props.color.get();
    let accent = match color {
        TagColor::Default => tokens::text_secondary(),
        TagColor::Primary => tokens::primary(),
        TagColor::Success => tokens::success(),
        TagColor::Warning => tokens::warning(),
        TagColor::Danger => tokens::danger(),
    };
    let solid = props.fill.get() == TagFill::Solid;
    view()
        .px(px(4.0))
        .py(px(2.0))
        .rounded(px(if props.round.get() { 100.0 } else { 2.0 }))
        .border_1()
        .border_color(if solid {
            AdaptiveColor::TRANSPARENT
        } else {
            accent
        })
        .bg(if solid && color != TagColor::Default {
            accent.opacity(0.1)
        } else if solid {
            tokens::box_fill()
        } else {
            AdaptiveColor::TRANSPARENT
        })
        .text_size(px(tokens::FONT_SIZE_3))
        .text_color(accent)
        .child(props.children)
}

// ---------------------------------------------------------------------------
// Card
// ---------------------------------------------------------------------------

/// Props of [`Card`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CardProps {
    #[prop(default)]
    /// Title text.
    pub title: Prop<Option<SharedString>>,
    /// Content at the end of the header row.
    #[prop(default)]
    /// Trailing text.
    pub extra: Prop<Option<SharedString>>,
    /// Draw the header's hairline separator (default true).
    #[prop(default = true)]
    pub header_divider: Prop<bool>,
    /// Content.
    pub children: Prop<Children>,
}

/// antd-mobile `Card`: a white 8pt-radius surface with a 12pt inset.
#[component]
pub fn Card(props: CardProps) -> impl IntoElement {
    let has_header = props.title.get().is_some() || props.extra.get().is_some();
    let mut el = view()
        .flex_col()
        .w_full()
        .bg(tokens::background())
        .rounded(px(tokens::RADIUS_M))
        .px(px(12.0));

    if has_header {
        let mut header = view()
            .flex_row()
            .items_center()
            .justify_between()
            .gap(px(8.0))
            .py(px(12.0));
        if props.header_divider.get() {
            header = header
                .border_b(px(tokens::HAIRLINE))
                .border_color(tokens::border());
        }
        header = header.child(
            view()
                .flex_1()
                .text_size(px(tokens::FONT_SIZE_7))
                .font_weight(FontWeight(700))
                .text_color(tokens::text())
                .child(props.title.get().map(|t| text(t).into_element())),
        );
        if let Some(extra) = props.extra.get() {
            header = header.child(
                view()
                    .text_size(px(tokens::FONT_SIZE_7))
                    .text_color(tokens::primary())
                    .child(text(extra)),
            );
        }
        el = el.child(header);
    }

    el.child(view().w_full().py(px(12.0)).child(props.children))
}

// ---------------------------------------------------------------------------
// Image
// ---------------------------------------------------------------------------

/// How an [`Image`] fills its box.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ImageFit {
    Fill,
    #[default]
    Cover,
    Contain,
}

/// Props of [`Image`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ImageProps {
    /// URL, asset or data URI.
    pub src: Prop<SharedString>,
    #[prop(default)]
    /// Width in points.
    pub width: Prop<Option<f32>>,
    #[prop(default)]
    /// Height in points.
    pub height: Prop<Option<f32>>,
    #[prop(default = 8.0)]
    /// Corner radius in points.
    pub radius: Prop<f32>,
    #[prop(default)]
    /// How the image fills its box.
    pub fit: Prop<ImageFit>,
}

/// antd-mobile `Image`: the source drawn at its box with a radius.
#[component]
pub fn Image(props: ImageProps) -> impl IntoElement {
    let mut el = nsh_core::element::image(move || ImageSrc::from(props.src.get()))
        .rounded(px(props.radius.get()))
        .bg(tokens::box_fill())
        .overflow_hidden();
    if let Some(w) = props.width.get() {
        el = el.w(px(w));
    }
    if let Some(h) = props.height.get() {
        el = el.h(px(h));
    }
    match props.fit.get() {
        ImageFit::Fill => el.object_fit(nsh_core::ResizeMode::Stretch),
        ImageFit::Cover => el.object_fit(nsh_core::ResizeMode::Cover),
        ImageFit::Contain => el.object_fit(nsh_core::ResizeMode::Contain),
    }
}

// ---------------------------------------------------------------------------
// Empty
// ---------------------------------------------------------------------------

/// Props of [`Empty`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct EmptyProps {
    /// Caption under the picture (default "暂无数据").
    #[prop(default)]
    /// Second line of text.
    pub description: Prop<Option<SharedString>>,
    /// Replace the built-in picture.
    #[prop(default)]
    pub image: Prop<Option<Slot>>,
}

/// antd-mobile `Empty`: a 64pt illustration and a light caption.
#[component]
pub fn Empty(props: EmptyProps) -> impl IntoElement {
    let artwork = view()
        .size(px(64.0))
        .rounded(px(6.0))
        .bg(tokens::box_fill())
        .border_1()
        .border_color(tokens::border())
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(6.0))
        .children([
            view()
                .w(px(36.0))
                .h(px(4.0))
                .rounded_full()
                .bg(tokens::light()),
            view()
                .w(px(28.0))
                .h(px(4.0))
                .rounded_full()
                .bg(tokens::light()),
            view()
                .w(px(32.0))
                .h(px(4.0))
                .rounded_full()
                .bg(tokens::light()),
        ]);

    view()
        .flex_col()
        .items_center()
        .justify_center()
        .py(px(24.0))
        .w_full()
        .child(if let Some(slot) = props.image.get() {
            slot.element().into_element()
        } else {
            artwork.into_element()
        })
        .child(
            view()
                .mt(px(8.0))
                .text_size(px(tokens::FONT_SIZE_6))
                .text_color(tokens::light())
                .child(text(
                    props
                        .description
                        .get()
                        .unwrap_or_else(|| SharedString::from("暂无数据")),
                )),
        )
}

// ---------------------------------------------------------------------------
// ErrorBlock
// ---------------------------------------------------------------------------

/// Which built-in picture an [`ErrorBlock`] shows.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ErrorBlockStatus {
    #[default]
    Default,
    Disconnected,
    Empty,
    Busy,
}

/// Props of [`ErrorBlock`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ErrorBlockProps {
    #[prop(default)]
    /// Kind of result or error.
    pub status: Prop<ErrorBlockStatus>,
    #[prop(default)]
    /// Title text.
    pub title: Prop<Option<SharedString>>,
    #[prop(default)]
    /// Second line of text.
    pub description: Prop<Option<SharedString>>,
    /// Fill the screen: a 200pt picture, larger type, centered.
    #[prop(default)]
    pub full_page: Prop<bool>,
    /// Action buttons under the description.
    #[prop(default)]
    /// Content.
    pub children: Prop<Children>,
}

fn error_glyph(status: ErrorBlockStatus) -> (&'static str, &'static str) {
    match status {
        ErrorBlockStatus::Default => ("⚠", "页面遇到了一点问题"),
        ErrorBlockStatus::Disconnected => ("⇄", "网络连接失败"),
        ErrorBlockStatus::Empty => ("◌", "暂无数据"),
        ErrorBlockStatus::Busy => ("◔", "服务器繁忙"),
    }
}

/// antd-mobile `ErrorBlock`: a large glyph, a 15pt title and 12pt detail.
#[component]
pub fn ErrorBlock(props: ErrorBlockProps) -> impl IntoElement {
    let (glyph, default_title) = error_glyph(props.status.get());
    let full_page = props.full_page.get();
    let title_size = if full_page { 20.0 } else { tokens::FONT_SIZE_7 };
    let desc_size = if full_page {
        tokens::FONT_SIZE_MAIN
    } else {
        tokens::FONT_SIZE_4
    };

    let mut el = view()
        .flex_col()
        .items_center()
        .w_full()
        .text_center()
        .child(
            view()
                .size(px(if full_page { 160.0 } else { 100.0 }))
                .items_center()
                .justify_center()
                .rounded(px(16.0))
                .bg(tokens::box_fill())
                .text_size(px(if full_page { 68.0 } else { 44.0 }))
                .text_color(tokens::light())
                .child(text(glyph)),
        )
        .child(
            view()
                .mt(px(if full_page { 20.0 } else { 12.0 }))
                .text_size(px(title_size))
                .text_color(if full_page {
                    tokens::text()
                } else {
                    tokens::text_secondary()
                })
                .child(text(
                    props
                        .title
                        .get()
                        .unwrap_or_else(|| SharedString::from(default_title)),
                )),
        );

    if let Some(description) = props.description.get() {
        el = el.child(
            view()
                .mt(px(8.0))
                .px(px(24.0))
                .text_size(px(desc_size))
                .text_color(tokens::weak())
                .child(text(description)),
        );
    }

    el.child(view().mt(px(12.0)).child(props.children))
}

// ---------------------------------------------------------------------------
// Skeleton
// ---------------------------------------------------------------------------

/// Props of [`Skeleton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SkeletonProps {
    /// A title block above the lines (default true).
    #[prop(default = true)]
    /// Title text.
    pub title: Prop<bool>,
    /// Number of paragraph lines (default 3).
    #[prop(default = 3)]
    /// Number of lines or rows.
    pub rows: Prop<u16>,
    /// The shimmer while it loads (default true).
    #[prop(default = true)]
    /// Pulse while loading.
    pub animated: Prop<bool>,
}

fn skeleton_block(width: Option<f32>, height: f32, animated: bool) -> impl IntoElement {
    let mut el = view()
        .h(px(height))
        .rounded(px(2.0))
        .bg(tokens::light().opacity(0.2));
    if let Some(w) = width {
        el = el.w(px(w));
    } else {
        el = el.w_full();
    }
    if animated {
        el = el.animate_pulse();
    }
    el
}

/// antd-mobile `Skeleton`: 18pt lines in a 20% grey.
#[component]
pub fn Skeleton(props: SkeletonProps) -> impl IntoElement {
    let animated = props.animated.get();
    let mut el = view().flex_col().w_full();
    if props.title.get() {
        el = el.child(view().mt(px(16.0)).mb(px(16.0)).child(skeleton_block(
            Some(160.0),
            32.0,
            animated,
        )));
    }
    let rows = props.rows.get().max(1);
    for index in 0..rows {
        el = el.child(view().my(px(12.0)).w_full().child(skeleton_block(
            if index + 1 == rows { Some(200.0) } else { None },
            18.0,
            animated,
        )));
    }
    el
}

// ---------------------------------------------------------------------------
// NoticeBar
// ---------------------------------------------------------------------------

/// Tone of a [`NoticeBar`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum NoticeBarColor {
    /// Grey bar with white text.
    #[default]
    Default,
    /// Cream bar with orange text.
    Alert,
    /// Red bar with white text.
    Error,
    /// Blue tint with primary text.
    Info,
    /// Green tint with success text.
    Success,
}

/// Props of [`NoticeBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NoticeBarProps {
    #[prop(default)]
    /// Color role.
    pub color: Prop<NoticeBarColor>,
    /// Leading glyph (antd-mobile's icon slot).
    #[prop(default)]
    /// Leading glyph.
    pub icon: Prop<Option<SharedString>>,
    /// Trailing content after the text.
    #[prop(default)]
    /// Trailing text.
    pub extra: Prop<Option<SharedString>>,
    #[prop(default)]
    /// Body text.
    pub content: Prop<SharedString>,
    /// Allow multi-line text instead of a single clipped line.
    #[prop(default)]
    /// Wrap long text.
    pub wrap: Prop<bool>,
}

/// antd-mobile `NoticeBar`: a 40pt tinted bar with 15pt text.
#[component]
pub fn NoticeBar(props: NoticeBarProps) -> impl IntoElement {
    let (bg, fg, border) = match props.color.get() {
        NoticeBarColor::Default => (tokens::weak(), tokens::solid(), tokens::weak()),
        NoticeBarColor::Alert => (
            AdaptiveColor::rgb(0xfff9ed, 0x2b2115),
            tokens::orange(),
            AdaptiveColor::rgb(0xfff3e9, 0x3a2a17),
        ),
        NoticeBarColor::Error => (
            tokens::danger(),
            tokens::solid(),
            AdaptiveColor::rgb(0xd9281e, 0xd9281e),
        ),
        NoticeBarColor::Info => (
            AdaptiveColor::rgb(0xd0e4ff, 0x0d2543),
            tokens::primary(),
            AdaptiveColor::rgb(0xbcd8ff, 0x123256),
        ),
        NoticeBarColor::Success => (
            AdaptiveColor::rgb(0xd1fff0, 0x0f2b22),
            tokens::success(),
            AdaptiveColor::rgb(0xa8f0d8, 0x1a4a3a),
        ),
    };

    let mut row = view()
        .flex_row()
        .items_center()
        .justify_between()
        .w_full()
        .h(px(40.0))
        .px(px(12.0))
        .bg(bg)
        .border_y(px(1.0))
        .border_color(border)
        .text_size(px(tokens::FONT_SIZE_7))
        .text_color(fg);

    let mut inner = view().flex_row().items_center().flex_1();
    if let Some(icon) = props.icon.get() {
        inner = inner.child(
            view()
                .mr(px(8.0))
                .text_size(px(tokens::FONT_SIZE_10))
                .child(text(icon)),
        );
    }
    inner = inner.child(
        view()
            .flex_1()
            .overflow_hidden()
            .when(!props.wrap.get(), |s| s.number_of_lines(1))
            .child(text(props.content.get())),
    );
    row = row.child(inner);

    if let Some(extra) = props.extra.get() {
        row = row.child(
            view()
                .ml(px(12.0))
                .text_size(px(tokens::FONT_SIZE_7))
                .child(text(extra)),
        );
    }
    row
}

// ---------------------------------------------------------------------------
// ProgressBar / ProgressCircle
// ---------------------------------------------------------------------------

/// Props of [`ProgressBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ProgressBarProps {
    /// 0–100.
    #[prop(default)]
    /// Progress from 0 to 100.
    pub percent: Prop<f32>,
    /// 8pt track with rounded ends.
    #[prop(default)]
    /// Round both ends.
    pub rounded: Prop<bool>,
    /// Track thickness in points (default 8).
    #[prop(default = 8.0)]
    /// Track thickness in points.
    pub track_width: Prop<f32>,
    /// Shows the percentage at the right.
    #[prop(default = true)]
    /// Draw the percent text.
    pub text: Prop<bool>,
}

/// antd-mobile `ProgressBar`: an 8pt track with a primary fill.
#[component]
pub fn ProgressBar(props: ProgressBarProps) -> impl IntoElement {
    let percent = props.percent.get().clamp(0.0, 100.0);
    let width = props.track_width.get();
    // The fill is a flex-grow ratio of the track: 8pt of grow per 1%.
    let mut bar = view()
        .flex_1()
        .flex_row()
        .h(px(width))
        .rounded(px(if props.rounded.get() { width } else { 0.0 }))
        .bg(tokens::border())
        .overflow_hidden();
    if percent > 0.0 {
        bar = bar.child(view().h_full().flex_grow(percent).bg(tokens::primary()));
    }
    if percent < 100.0 {
        bar = bar.child(view().h_full().flex_grow(100.0 - percent));
    }

    let mut line = view().flex_row().items_center().w_full().child(bar);
    if props.text.get() {
        line = line.child(
            view()
                .w(px(48.0))
                .pl(px(8.0))
                .text_size(px(tokens::FONT_SIZE_4))
                .text_color(tokens::weak())
                .child(text(format!("{}%", percent.round()))),
        );
    }
    line
}

/// Props of [`ProgressCircle`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ProgressCircleProps {
    /// 0–100.
    #[prop(default)]
    /// Progress from 0 to 100.
    pub percent: Prop<f32>,
    /// Diameter in points (default 50).
    #[prop(default = 50.0)]
    /// Size step.
    pub size: Prop<f32>,
}

/// antd-mobile `ProgressCircle`: a 3pt ring with the percentage inside.
///
/// NSH has no stroke dashes on a circle, so the arc is drawn by quarter
/// borders: each 25% lights one side of the ring, which reads as a sweep.
#[component]
pub fn ProgressCircle(props: ProgressCircleProps) -> impl IntoElement {
    let percent = props.percent.get().clamp(0.0, 100.0);
    let size = props.size.get();
    let accent = tokens::primary();
    let blank = AdaptiveColor::TRANSPARENT;
    let quarters = (percent / 25.0).ceil() as u8;
    let ring = view()
        .size(px(size))
        .rounded_full()
        .border(px(3.0))
        .border_color(tokens::border())
        .border_t_color(if quarters >= 1 { accent } else { blank })
        .border_r_color(if quarters >= 2 { accent } else { blank })
        .border_b_color(if quarters >= 3 { accent } else { blank })
        .border_l_color(if quarters >= 4 { accent } else { blank })
        .items_center()
        .justify_center();

    ring.child(
        view()
            .size(px(size - 6.0))
            .rounded_full()
            .bg(tokens::background())
            .items_center()
            .justify_center()
            .text_size(px(tokens::FONT_SIZE_4))
            .text_color(tokens::text())
            .child(text(format!("{}%", percent.round()))),
    )
}

// ---------------------------------------------------------------------------
// SpinLoading / DotLoading
// ---------------------------------------------------------------------------

/// Props of [`SpinLoading`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SpinLoadingProps {
    /// Diameter in points (default 32; Toast uses 48).
    #[prop(default = 32.0)]
    /// Size step.
    pub size: Prop<f32>,
    /// Draw white (for a Toast) instead of `--adm-color-weak`.
    #[prop(default)]
    /// White on dark backgrounds.
    pub white: Prop<bool>,
}

/// antd-mobile `SpinLoading`: a turning 0.8s arc.
#[component]
pub fn SpinLoading(props: SpinLoadingProps) -> impl IntoElement {
    let color = if props.white.get() {
        tokens::solid()
    } else {
        tokens::weak()
    };
    view()
        .size(px(props.size.get()))
        .rounded_full()
        .border(px(3.0))
        .border_color(color.opacity(0.2))
        .border_t_color(color)
        .animate_spin()
}

/// Props of [`DotLoading`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DotLoadingProps {
    /// Dot color; defaults to the text color.
    #[prop(default)]
    /// Color role.
    pub color: Prop<Option<SharedString>>,
}

/// antd-mobile `DotLoading`: three pulsing dots.
#[component]
pub fn DotLoading(props: DotLoadingProps) -> impl IntoElement {
    let color = props
        .color
        .get()
        .and_then(|c| parse_hex(&c))
        .map(|rgb| AdaptiveColor::rgb(rgb, rgb))
        .unwrap_or_else(tokens::weak);
    let mut row = view().flex_row().items_center().gap(px(4.0));
    for _ in 0..3 {
        row = row.child(
            view()
                .size(px(6.0))
                .rounded_full()
                .bg(color)
                .animate_pulse(),
        );
    }
    row
}

// ---------------------------------------------------------------------------
// Ellipsis
// ---------------------------------------------------------------------------

/// Props of [`Ellipsis`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct EllipsisProps {
    /// Body text.
    pub content: Prop<SharedString>,
    /// Lines kept before clipping (default 1).
    #[prop(default = 1)]
    /// Number of lines or rows.
    pub rows: Prop<u16>,
}

/// antd-mobile `Ellipsis`: 1.5 line height, clipped after `rows` lines.
#[component]
pub fn Ellipsis(props: EllipsisProps) -> impl IntoElement {
    view()
        .w_full()
        .overflow_hidden()
        .number_of_lines(props.rows.get().max(1) as u32)
        .text_size(px(tokens::FONT_SIZE_7))
        .text_color(tokens::text())
        .child(text(props.content.get()))
}

// ---------------------------------------------------------------------------
// WaterMark
// ---------------------------------------------------------------------------

/// Props of [`WaterMark`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct WaterMarkProps {
    /// Text repeated over the content.
    pub content: Prop<SharedString>,
    /// Extra classes are not needed: the layer is absolute, non-interactive.
    pub children: Prop<Children>,
}

/// antd-mobile `WaterMark`: diagonal text tiled over its content.
#[component]
pub fn WaterMark(props: WaterMarkProps) -> impl IntoElement {
    let text_value = props.content.get();
    let mut backdrop = view()
        .absolute()
        .top(px(0.0))
        .left(px(0.0))
        .w_full()
        .h_full()
        .pointer_events(nsh_core::PointerEvents::None)
        .overflow_hidden()
        .flex_col()
        .gap(px(48.0))
        .p(px(12.0));
    for _ in 0..12 {
        let mut row = view().flex_row().gap(px(48.0));
        for _ in 0..4 {
            row = row.child(
                text(text_value.clone())
                    .text_size(px(tokens::FONT_SIZE_4))
                    .text_color(tokens::text().opacity(0.08))
                    .rotate(nsh_core::geometry::Radians(-20.0_f32.to_radians())),
            );
        }
        backdrop = backdrop.child(row);
    }
    view()
        .relative()
        .w_full()
        .child(backdrop)
        .child(props.children)
}
