//! Ant Design Mobile design tokens, in NSH's adaptive colors.
//!
//! Values are copied from `ant-design-mobile`'s `theme-default.less` and
//! `theme-dark.less` (v5.43), so a component drawn with them matches the
//! web library pixel for pixel on a phone-sized screen. TSX apps get the
//! same values as classes through `themes/antd-mobile.json`.
//!
//! ```text
//! --adm-color-primary:#1677ff  --adm-color-success:#00b578
//! --adm-color-warning:#ff8f1f  --adm-color-danger:#ff3141
//! --adm-radius-s:4px --adm-radius-m:8px --adm-radius-l:12px
//! --adm-font-size-1..10: 9 10 11 12 13 14 15 16 17 18
//! ```

use nsh_core::prelude::AdaptiveColor;

// ---------------------------------------------------------------------------
// Colors (light / dark)
// ---------------------------------------------------------------------------

/// `--adm-color-primary`.
pub const PRIMARY_LIGHT: u32 = 0x1677ff;
pub const PRIMARY_DARK: u32 = 0x3086ff;
/// `--adm-color-success`.
pub const SUCCESS_LIGHT: u32 = 0x00b578;
pub const SUCCESS_DARK: u32 = 0x34b368;
/// `--adm-color-warning`.
pub const WARNING_LIGHT: u32 = 0xff8f1f;
pub const WARNING_DARK: u32 = 0xffa930;
/// `--adm-color-danger`.
pub const DANGER_LIGHT: u32 = 0xff3141;
pub const DANGER_DARK: u32 = 0xff4a58;
/// `--adm-color-yellow` (Rate stars).
pub const YELLOW_LIGHT: u32 = 0xff9f18;
pub const YELLOW_DARK: u32 = 0xffa930;
/// `--adm-color-orange` (NoticeBar `alert`).
pub const ORANGE_LIGHT: u32 = 0xff6430;
pub const ORANGE_DARK: u32 = 0xe65a2b;
/// `--adm-color-wathet` (Selector's checked fill).
pub const WATHET_LIGHT: u32 = 0xe7f1ff;
pub const WATHET_DARK: u32 = 0x0d2543;

/// `--adm-color-text`.
pub const TEXT_LIGHT: u32 = 0x333333;
pub const TEXT_DARK: u32 = 0xe6e6e6;
/// `--adm-color-text-secondary`.
pub const TEXT_SECONDARY_LIGHT: u32 = 0x666666;
pub const TEXT_SECONDARY_DARK: u32 = 0xb3b3b3;
/// `--adm-color-weak`.
pub const WEAK_LIGHT: u32 = 0x999999;
pub const WEAK_DARK: u32 = 0x808080;
/// `--adm-color-light`.
pub const LIGHT_LIGHT: u32 = 0xcccccc;
pub const LIGHT_DARK: u32 = 0x4d4d4d;
/// `--adm-color-border`.
pub const BORDER_LIGHT: u32 = 0xeeeeee;
pub const BORDER_DARK: u32 = 0x2b2b2b;
/// `--adm-color-background`.
pub const BACKGROUND_LIGHT: u32 = 0xffffff;
pub const BACKGROUND_DARK: u32 = 0x1a1a1a;
/// `--adm-color-box` / `--adm-color-fill-content`.
pub const BOX_LIGHT: u32 = 0xf5f5f5;
pub const BOX_DARK: u32 = 0x0a0a0a;
/// `--adm-color-text-light-solid` (text on a filled control).
pub const SOLID_LIGHT: u32 = 0xffffff;
pub const SOLID_DARK: u32 = 0xffffff;
/// `--adm-color-text-dark-solid` (Toast's backdrop ink).
pub const INK_LIGHT: u32 = 0x000000;
pub const INK_DARK: u32 = 0x000000;

// ---------------------------------------------------------------------------
// Type scale (`--adm-font-size-1` … `--adm-font-size-10`)
// ---------------------------------------------------------------------------

pub const FONT_SIZE_1: f32 = 9.0;
pub const FONT_SIZE_2: f32 = 10.0;
pub const FONT_SIZE_3: f32 = 11.0;
pub const FONT_SIZE_4: f32 = 12.0;
pub const FONT_SIZE_5: f32 = 13.0;
pub const FONT_SIZE_6: f32 = 14.0;
pub const FONT_SIZE_7: f32 = 15.0;
pub const FONT_SIZE_8: f32 = 16.0;
pub const FONT_SIZE_9: f32 = 17.0;
pub const FONT_SIZE_10: f32 = 18.0;

/// `--adm-font-size-main` (`--adm-font-size-5`).
pub const FONT_SIZE_MAIN: f32 = FONT_SIZE_5;

// ---------------------------------------------------------------------------
// Radii and shared metrics
// ---------------------------------------------------------------------------

pub const RADIUS_S: f32 = 4.0;
pub const RADIUS_M: f32 = 8.0;
pub const RADIUS_L: f32 = 12.0;

/// `--adm-font-family`, as families NSH can ask the platform for.
pub const FONT_FAMILY: &str =
    "-apple-system, BlinkMacSystemFont, Helvetica Neue, PingFang SC, Microsoft YaHei, sans-serif";

/// The hairline antd-mobile draws with `0.5px` borders.
pub const HAIRLINE: f32 = 0.5;

/// NavBar height (`--height: 45px`).
pub const NAV_BAR_HEIGHT: f32 = 45.0;
/// TabBar minimum height.
pub const TAB_BAR_HEIGHT: f32 = 48.0;
/// List row vertical padding.
pub const LIST_ROW_PADDING: f32 = 12.0;

// ---------------------------------------------------------------------------
// Adaptive color helpers
// ---------------------------------------------------------------------------

pub fn primary() -> AdaptiveColor {
    AdaptiveColor::rgb(PRIMARY_LIGHT, PRIMARY_DARK)
}
pub fn success() -> AdaptiveColor {
    AdaptiveColor::rgb(SUCCESS_LIGHT, SUCCESS_DARK)
}
pub fn warning() -> AdaptiveColor {
    AdaptiveColor::rgb(WARNING_LIGHT, WARNING_DARK)
}
pub fn danger() -> AdaptiveColor {
    AdaptiveColor::rgb(DANGER_LIGHT, DANGER_DARK)
}
pub fn yellow() -> AdaptiveColor {
    AdaptiveColor::rgb(YELLOW_LIGHT, YELLOW_DARK)
}
pub fn orange() -> AdaptiveColor {
    AdaptiveColor::rgb(ORANGE_LIGHT, ORANGE_DARK)
}
pub fn wathet() -> AdaptiveColor {
    AdaptiveColor::rgb(WATHET_LIGHT, WATHET_DARK)
}

pub fn text() -> AdaptiveColor {
    AdaptiveColor::rgb(TEXT_LIGHT, TEXT_DARK)
}
pub fn text_secondary() -> AdaptiveColor {
    AdaptiveColor::rgb(TEXT_SECONDARY_LIGHT, TEXT_SECONDARY_DARK)
}
pub fn weak() -> AdaptiveColor {
    AdaptiveColor::rgb(WEAK_LIGHT, WEAK_DARK)
}
pub fn light() -> AdaptiveColor {
    AdaptiveColor::rgb(LIGHT_LIGHT, LIGHT_DARK)
}
/// `--adm-color-text-light-solid`: white ink on a filled color.
pub fn solid() -> AdaptiveColor {
    AdaptiveColor::rgb(SOLID_LIGHT, SOLID_DARK)
}

pub fn border() -> AdaptiveColor {
    AdaptiveColor::rgb(BORDER_LIGHT, BORDER_DARK)
}
pub fn background() -> AdaptiveColor {
    AdaptiveColor::rgb(BACKGROUND_LIGHT, BACKGROUND_DARK)
}
/// `--adm-color-fill-content`: the grey box behind inputs and placeholders.
pub fn box_fill() -> AdaptiveColor {
    AdaptiveColor::rgb(BOX_LIGHT, BOX_DARK)
}
/// The 8% black press overlay antd-mobile lays over a pressed surface.
pub fn press_overlay() -> AdaptiveColor {
    AdaptiveColor::rgb(INK_LIGHT, 0xffffff)
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn type_scale_matches_adm() {
        assert_eq!(FONT_SIZE_1, 9.0);
        assert_eq!(FONT_SIZE_7, 15.0);
        assert_eq!(FONT_SIZE_10, 18.0);
        assert_eq!(FONT_SIZE_MAIN, 13.0);
    }

    #[test]
    fn radii_match_adm() {
        assert_eq!(RADIUS_S, 4.0);
        assert_eq!(RADIUS_M, 8.0);
        assert_eq!(RADIUS_L, 12.0);
        assert_eq!(NAV_BAR_HEIGHT, 45.0);
    }
}
