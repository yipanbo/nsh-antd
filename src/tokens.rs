//! Ant Design 5/6 design tokens, in NSH's adaptive colors.
//!
//! Rust components draw with these helpers; TSX apps can use the same values
//! through `themes/antd.json` (`bg-primary`, `text-primary`, `rounded-md`, ...).
//! Every color is a light/dark pair, so a component follows the system
//! appearance without re-running.

use nsh_core::prelude::AdaptiveColor;

// ---------------------------------------------------------------------------
// Seed tokens (light / dark)
// ---------------------------------------------------------------------------

/// AntD `colorPrimary`. Light `#1677ff`, dark `#1668dc`.
pub const PRIMARY_LIGHT: u32 = 0x1677ff;
pub const PRIMARY_DARK: u32 = 0x1668dc;
pub const SUCCESS_LIGHT: u32 = 0x52c41a;
pub const SUCCESS_DARK: u32 = 0x3fb950;
pub const WARNING_LIGHT: u32 = 0xfaad14;
pub const WARNING_DARK: u32 = 0xd29922;
pub const ERROR_LIGHT: u32 = 0xff4d4f;
pub const ERROR_DARK: u32 = 0xf8514b;
pub const INFO_LIGHT: u32 = 0x1677ff;
pub const INFO_DARK: u32 = 0x1668dc;

pub const TEXT_LIGHT: u32 = 0x1f1f1f;
pub const TEXT_DARK: u32 = 0xe6e6e6;
pub const TEXT_SECONDARY_LIGHT: u32 = 0x595959;
pub const TEXT_SECONDARY_DARK: u32 = 0xa6a6a6;
pub const TEXT_TERTIARY_LIGHT: u32 = 0x8c8c8c;
pub const TEXT_TERTIARY_DARK: u32 = 0x737373;

pub const BORDER_LIGHT: u32 = 0xd9d9d9;
pub const BORDER_DARK: u32 = 0x434343;
pub const SPLIT_LIGHT: u32 = 0xf0f0f0;
pub const SPLIT_DARK: u32 = 0x303030;

pub const BG_LIGHT: u32 = 0xffffff;
pub const BG_DARK: u32 = 0x141414;
pub const BG_LAYOUT_LIGHT: u32 = 0xf5f5f5;
pub const BG_LAYOUT_DARK: u32 = 0x1f1f1f;
pub const BG_ELEVATED_LIGHT: u32 = 0xffffff;
pub const BG_ELEVATED_DARK: u32 = 0x1f1f1f;
pub const FILL_LIGHT: u32 = 0xf5f5f5;
pub const FILL_DARK: u32 = 0x2a2a2a;

/// `colorTextLightSolid`: ink on a primary fill.
pub const ON_PRIMARY: u32 = 0xffffff;
pub const ON_FILL_LIGHT: u32 = 0x1f1f1f;
pub const ON_FILL_DARK: u32 = 0xe6e6e6;

// ---------------------------------------------------------------------------
// Size tokens (points)
// ---------------------------------------------------------------------------

pub const FONT_SIZE: f32 = 14.0;
pub const FONT_SIZE_SM: f32 = 12.0;
pub const FONT_SIZE_LG: f32 = 16.0;
pub const FONT_SIZE_XL: f32 = 20.0;
pub const FONT_SIZE_2XL: f32 = 24.0;
pub const FONT_SIZE_3XL: f32 = 30.0;

pub const LINE_HEIGHT: f32 = 22.0;
pub const LINE_HEIGHT_SM: f32 = 18.0;
pub const LINE_HEIGHT_LG: f32 = 24.0;

pub const BORDER_RADIUS: f32 = 6.0;
pub const BORDER_RADIUS_SM: f32 = 4.0;
pub const BORDER_RADIUS_LG: u32 = 8;

/// AntD `controlHeight` (middle / small / large).
pub const CONTROL_HEIGHT: f32 = 32.0;
pub const CONTROL_HEIGHT_SM: f32 = 24.0;
pub const CONTROL_HEIGHT_LG: f32 = 40.0;

/// AntD `margin` / `padding` / `marginXS` etc.
pub const SPACING_XS: f32 = 8.0;
pub const SPACING_MD: f32 = 16.0;
pub const SPACING_LG: u32 = 24;

// ---------------------------------------------------------------------------
// Adaptive color helpers
// ---------------------------------------------------------------------------

/// The primary color, adapting to light/dark appearance.
pub fn primary() -> AdaptiveColor {
    AdaptiveColor::rgb(PRIMARY_LIGHT, PRIMARY_DARK)
}
pub fn success() -> AdaptiveColor {
    AdaptiveColor::rgb(SUCCESS_LIGHT, SUCCESS_DARK)
}
pub fn warning() -> AdaptiveColor {
    AdaptiveColor::rgb(WARNING_LIGHT, WARNING_DARK)
}
pub fn error() -> AdaptiveColor {
    AdaptiveColor::rgb(ERROR_LIGHT, ERROR_DARK)
}
pub fn info() -> AdaptiveColor {
    AdaptiveColor::rgb(INFO_LIGHT, INFO_DARK)
}

/// Primary body text (AntD `colorText` at 85%).
pub fn text() -> AdaptiveColor {
    AdaptiveColor::rgb(TEXT_LIGHT, TEXT_DARK)
}
pub fn text_secondary() -> AdaptiveColor {
    AdaptiveColor::rgb(TEXT_SECONDARY_LIGHT, TEXT_SECONDARY_DARK)
}
pub fn text_tertiary() -> AdaptiveColor {
    AdaptiveColor::rgb(TEXT_TERTIARY_LIGHT, TEXT_TERTIARY_DARK)
}
pub fn text_inverse() -> AdaptiveColor {
    AdaptiveColor::rgb(ON_PRIMARY, ON_PRIMARY)
}
pub fn text_on_fill() -> AdaptiveColor {
    AdaptiveColor::rgb(ON_FILL_LIGHT, ON_FILL_DARK)
}

pub fn border() -> AdaptiveColor {
    AdaptiveColor::rgb(BORDER_LIGHT, BORDER_DARK)
}
pub fn split() -> AdaptiveColor {
    AdaptiveColor::rgb(SPLIT_LIGHT, SPLIT_DARK)
}

pub fn background() -> AdaptiveColor {
    AdaptiveColor::rgb(BG_LIGHT, BG_DARK)
}
pub fn background_layout() -> AdaptiveColor {
    AdaptiveColor::rgb(BG_LAYOUT_LIGHT, BG_LAYOUT_DARK)
}
pub fn background_elevated() -> AdaptiveColor {
    AdaptiveColor::rgb(BG_ELEVATED_LIGHT, BG_ELEVATED_DARK)
}
pub fn fill() -> AdaptiveColor {
    AdaptiveColor::rgb(FILL_LIGHT, FILL_DARK)
}

/// A subtle tint of the primary color, used for hover / selected states.
pub fn primary_tint() -> AdaptiveColor {
    AdaptiveColor::rgb(0xe6f4ff, 0x111a2c)
}
/// A subtle neutral tint used for default button hover.
pub fn hover_fill() -> AdaptiveColor {
    AdaptiveColor::rgb(0xe8f2ff, 0x2f3a4a)
}
/// The tint used behind default / neutral controls (AntD `colorFillTertiary`).
pub fn neutral_fill() -> AdaptiveColor {
    AdaptiveColor::rgb(0xf5f5f5, 0x2a2a2a)
}
