//! antd-mobile date & time: `DatePicker`, `TimePicker`, `Calendar`.

use chrono::{Datelike, Local, NaiveDate};
use nsh_core::prelude::*;

use crate::tokens;

fn parse_date(value: &str) -> NaiveDate {
    NaiveDate::parse_from_str(value, "%Y-%m-%d").unwrap_or_else(|_| Local::now().date_naive())
}

fn picker_column(
    options: Vec<i32>,
    selected: i32,
    suffix: &'static str,
    on_pick: std::rc::Rc<dyn Fn(i32)>,
) -> View {
    let mut column = view().flex_col().w_full().flex_1();
    for value in options {
        let is_selected = value == selected;
        column = column.child(
            view()
                .h(px(34.0))
                .w_full()
                .items_center()
                .justify_center()
                .text_size(px(tokens::FONT_SIZE_7))
                .text_color(if is_selected {
                    tokens::text()
                } else {
                    tokens::weak()
                })
                .font_weight(if is_selected {
                    FontWeight(700)
                } else {
                    FontWeight(400)
                })
                .on_press({
                    let on_pick = on_pick.clone();
                    move |_: &()| on_pick(value)
                })
                .child(text(format!("{}{}", value, suffix))),
        );
    }
    column
}

fn picker_sheet(
    visible: Prop<bool>,
    title: &'static str,
    body: impl IntoElement,
    on_cancel: impl Fn() + 'static,
    on_confirm: impl Fn() + 'static,
) -> impl IntoElement {
    nsh_base::sheet()
        .open(move || Some(visible.get()))
        .side(Placement::Bottom)
        .close_on_swipe(true)
        .popup_style(|s| {
            s.bg(tokens::background())
                .w_full()
                .rounded_t(px(tokens::RADIUS_M))
                .overflow_hidden()
        })
        .child(
            view()
                .flex_col()
                .w_full()
                .pb_safe_area()
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .h(px(44.0))
                        .px(px(12.0))
                        .border_b(px(tokens::HAIRLINE))
                        .border_color(tokens::border())
                        .child(
                            view()
                                .py(px(10.0))
                                .px(px(4.0))
                                .text_size(px(tokens::FONT_SIZE_8))
                                .text_color(tokens::text())
                                .on_press(move |_: &()| on_cancel())
                                .child(text("取消")),
                        )
                        .child(
                            view()
                                .text_size(px(tokens::FONT_SIZE_9))
                                .font_weight(FontWeight(600))
                                .text_color(tokens::text())
                                .child(text(title)),
                        )
                        .child(
                            view()
                                .py(px(10.0))
                                .px(px(4.0))
                                .text_size(px(tokens::FONT_SIZE_8))
                                .text_color(tokens::primary())
                                .on_press(move |_: &()| on_confirm())
                                .child(text("确定")),
                        ),
                )
                .child(view().flex_row().w_full().h(px(34.0 * 5.0)).child(body)),
        )
}

// ---------------------------------------------------------------------------
// DatePicker
// ---------------------------------------------------------------------------

/// Props of [`DatePicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DatePickerProps {
    #[prop(default)]
    /// Controlled visibility.
    pub visible: Prop<bool>,
    /// `YYYY-MM-DD`; today when empty.
    #[prop(default)]
    /// Current value.
    pub value: Prop<Option<SharedString>>,
    #[prop(default)]
    /// Title text.
    pub title: Prop<Option<SharedString>>,
    /// Earliest year in the year column (default 1950).
    #[prop(default = 1950)]
    /// Earliest year.
    pub min_year: Prop<i32>,
    /// Latest year in the year column (default 2050).
    #[prop(default = 2050)]
    /// Latest year.
    pub max_year: Prop<i32>,
}

/// Events of [`DatePicker`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DatePickerEvent {
    /// Visibility asked to change.
    #[args(visible)]
    /// Emitted when the surface asks to open or close.
    VisibleChange(bool),
    /// Confirmed a date, `YYYY-MM-DD`.
    #[args(value)]
    /// Emitted when the confirm key or button is used.
    Confirm(SharedString),
    /// Emitted when the cancel action is used.
    Cancel,
}

fn days_in_month(year: i32, month: u32) -> u32 {
    let (next_year, next_month) = if month == 12 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    };
    let first = NaiveDate::from_ymd_opt(year, month, 1).unwrap();
    let next_first = NaiveDate::from_ymd_opt(next_year, next_month, 1).unwrap();
    (next_first - first).num_days() as u32
}

/// antd-mobile `DatePicker`: year / month / day columns in a bottom sheet.
#[component]
pub fn DatePicker(props: DatePickerProps, cx: Scope<DatePickerEvent>) -> impl IntoElement {
    let initial = parse_date(&props.value.get().map(|v| v.to_string()).unwrap_or_default());
    let year = signal(initial.year());
    let month = signal(initial.month() as i32);
    let day = signal(initial.day() as i32);

    let min_year = props.min_year.get();
    let max_year = props.max_year.get();
    let years: Vec<i32> = (min_year..=max_year).collect();
    let months: Vec<i32> = (1..=12).collect();
    let days: Vec<i32> = (1..=days_in_month(year.get(), month.get() as u32) as i32).collect();

    let body = view()
        .flex_row()
        .w_full()
        .child(picker_column(
            years,
            year.get(),
            "年",
            std::rc::Rc::new(move |v: i32| {
                year.set(v);
                let cap = days_in_month(v, month.get() as u32) as i32;
                if day.get() > cap {
                    day.set(cap);
                }
            }),
        ))
        .child(picker_column(
            months,
            month.get(),
            "月",
            std::rc::Rc::new(move |v: i32| {
                month.set(v);
                let cap = days_in_month(year.get(), v as u32) as i32;
                if day.get() > cap {
                    day.set(cap);
                }
            }),
        ))
        .child(picker_column(
            days,
            day.get(),
            "日",
            std::rc::Rc::new(move |v: i32| day.set(v)),
        ));

    let title = props
        .title
        .get()
        .unwrap_or_else(|| SharedString::from("选择日期"));
    let title: &'static str = Box::leak(title.to_string().into_boxed_str());

    picker_sheet(
        props.visible,
        title,
        body,
        move || cx.emit(DatePickerEvent::Cancel),
        move || {
            let value = format!("{:04}-{:02}-{:02}", year.get(), month.get(), day.get());
            cx.emit(DatePickerEvent::Confirm(SharedString::from(value)));
        },
    )
}

// ---------------------------------------------------------------------------
// TimePicker
// ---------------------------------------------------------------------------

/// Props of [`TimePicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TimePickerProps {
    #[prop(default)]
    /// Controlled visibility.
    pub visible: Prop<bool>,
    /// `HH:mm`; now when empty.
    #[prop(default)]
    /// Current value.
    pub value: Prop<Option<SharedString>>,
    #[prop(default)]
    /// Title text.
    pub title: Prop<Option<SharedString>>,
    /// Minute step (default 1).
    #[prop(default = 1)]
    /// Minute increment.
    pub minute_step: Prop<u16>,
}

/// Events of [`TimePicker`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TimePickerEvent {
    #[args(visible)]
    /// Emitted when the surface asks to open or close.
    VisibleChange(bool),
    /// Confirmed a time, `HH:mm`.
    #[args(value)]
    /// Emitted when the confirm key or button is used.
    Confirm(SharedString),
    /// Emitted when the cancel action is used.
    Cancel,
}

/// antd-mobile `TimePicker`: hour / minute columns in a bottom sheet.
#[component]
pub fn TimePicker(props: TimePickerProps, cx: Scope<TimePickerEvent>) -> impl IntoElement {
    let initial = props
        .value
        .get()
        .unwrap_or_else(|| SharedString::from(Local::now().format("%H:%M").to_string()));
    let (h0, m0) = {
        let mut parts = initial.split(':');
        let h = parts
            .next()
            .and_then(|v| v.parse::<i32>().ok())
            .unwrap_or(0);
        let m = parts
            .next()
            .and_then(|v| v.parse::<i32>().ok())
            .unwrap_or(0);
        (h, m)
    };
    let hour = signal(h0);
    let minute = signal(m0);
    let step = props.minute_step.get().max(1) as i32;

    let hours: Vec<i32> = (0..24).collect();
    let minutes: Vec<i32> = (0..60).step_by(step as usize).map(|m| m as i32).collect();

    let body = view()
        .flex_row()
        .w_full()
        .child(picker_column(
            hours,
            hour.get(),
            "时",
            std::rc::Rc::new(move |v: i32| hour.set(v)),
        ))
        .child(picker_column(
            minutes,
            minute.get(),
            "分",
            std::rc::Rc::new(move |v: i32| minute.set(v)),
        ));

    let title = props
        .title
        .get()
        .unwrap_or_else(|| SharedString::from("选择时间"));
    let title: &'static str = Box::leak(title.to_string().into_boxed_str());

    picker_sheet(
        props.visible,
        title,
        body,
        move || cx.emit(TimePickerEvent::Cancel),
        move || {
            let value = format!("{:02}:{:02}", hour.get(), minute.get());
            cx.emit(TimePickerEvent::Confirm(SharedString::from(value)));
        },
    )
}

// ---------------------------------------------------------------------------
// Calendar
// ---------------------------------------------------------------------------

/// Props of [`Calendar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CalendarProps {
    /// Selected day, `YYYY-MM-DD`.
    #[prop(default)]
    /// Current value.
    pub value: Prop<Option<SharedString>>,
    /// Month shown, `YYYY-MM`; the selected day's month when empty.
    #[prop(default)]
    /// Month to show.
    pub month: Prop<Option<SharedString>>,
    /// Show the Today / month switch (default true).
    #[prop(default = true)]
    /// Show the month switcher.
    pub show_header: Prop<bool>,
}

/// Events of [`Calendar`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CalendarEvent {
    /// A day was picked, `YYYY-MM-DD`.
    #[args(value)]
    /// Emitted when a row is chosen.
    Select(SharedString),
    /// The shown month changed, `YYYY-MM`.
    #[args(month)]
    /// Emitted when the shown month changes.
    MonthChange(SharedString),
}

/// antd-mobile `Calendar`: a month grid, 日一二三四五六 header, 45pt cells,
/// the selected day on the primary circle.
#[component]
pub fn Calendar(props: CalendarProps, cx: Scope<CalendarEvent>) -> impl IntoElement {
    let today = Local::now().date_naive();
    let selected = props.value.get().map(|v| v.to_string());
    let start = props
        .month
        .get()
        .map(|m| m.to_string())
        .or_else(|| selected.clone().map(|v| v[..7].to_string()))
        .unwrap_or_else(|| today.format("%Y-%m").to_string());
    let shown = signal(parse_date(&format!("{}-01", start)));

    let month_start = shown.get();
    let year = month_start.year();
    let month = month_start.month();
    let first_weekday = month_start.weekday().num_days_from_sunday() as usize;
    let total_days = days_in_month(year, month) as usize;
    let rows = (first_weekday + total_days).div_ceil(7);

    let mut grid = view().flex_col().w_full().bg(tokens::background());
    for row in 0..rows {
        let mut line = view().flex_row().w_full();
        for col in 0..7 {
            let index = row * 7 + col;
            let day_number = index as i64 - first_weekday as i64 + 1;
            if day_number < 1 || day_number > total_days as i64 {
                line = line.child(view().flex_1().h(px(45.0)));
                continue;
            }
            let date = NaiveDate::from_ymd_opt(year, month, day_number as u32).unwrap();
            let iso = date.format("%Y-%m-%d").to_string();
            let is_selected = selected.as_deref() == Some(iso.as_str());
            let is_today = date == today;

            line = line.child(
                view()
                    .flex_1()
                    .h(px(45.0))
                    .items_center()
                    .justify_center()
                    .child(
                        view()
                            .size(px(28.0))
                            .rounded_full()
                            .items_center()
                            .justify_center()
                            .bg(if is_selected {
                                tokens::primary()
                            } else {
                                AdaptiveColor::TRANSPARENT
                            })
                            .text_size(px(tokens::FONT_SIZE_6))
                            .text_color(if is_selected {
                                tokens::solid()
                            } else if is_today {
                                tokens::primary()
                            } else {
                                tokens::text()
                            })
                            .child(text(format!("{}", day_number))),
                    )
                    .on_press(move |_: &()| {
                        cx.emit(CalendarEvent::Select(SharedString::from(iso.clone())))
                    }),
            );
        }
        grid = grid.child(line);
    }

    let weekday_header = view().flex_row().w_full().py(px(8.0)).children(
        ["日", "一", "二", "三", "四", "五", "六"].map(|label| {
            view()
                .flex_1()
                .items_center()
                .text_size(px(tokens::FONT_SIZE_5))
                .text_color(tokens::weak())
                .child(text(label))
        }),
    );

    let prev = month_start
        .checked_sub_months(chrono::Months::new(1))
        .unwrap_or(month_start);
    let next = month_start
        .checked_add_months(chrono::Months::new(1))
        .unwrap_or(month_start);

    let switch_header = when(props.show_header, move || {
        view()
            .flex_row()
            .items_center()
            .justify_between()
            .w_full()
            .px(px(12.0))
            .py(px(10.0))
            .border_b(px(tokens::HAIRLINE))
            .border_color(tokens::border())
            .child(
                view()
                    .text_size(px(18.0))
                    .text_color(tokens::light())
                    .on_press(move |_: &()| {
                        shown.set(prev);
                        cx.emit(CalendarEvent::MonthChange(SharedString::from(
                            prev.format("%Y-%m").to_string(),
                        )));
                    })
                    .child(text("‹")),
            )
            .child(
                view()
                    .text_size(px(tokens::FONT_SIZE_7))
                    .text_color(tokens::text())
                    .child(text(format!("{}年{}月", year, month))),
            )
            .child(
                view()
                    .text_size(px(18.0))
                    .text_color(tokens::light())
                    .on_press(move |_: &()| {
                        shown.set(next);
                        cx.emit(CalendarEvent::MonthChange(SharedString::from(
                            next.format("%Y-%m").to_string(),
                        )));
                    })
                    .child(text("›")),
            )
    });

    view()
        .flex_col()
        .w_full()
        .border_b(px(tokens::HAIRLINE))
        .border_color(tokens::border())
        .child(switch_header)
        .child(weekday_header)
        .child(grid)
}
