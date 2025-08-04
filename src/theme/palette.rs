use bevy::prelude::*;

// Deep Space Theme Colors (inspired by web_moonbag)
/// Main background overlay
pub const SPACE_BACKGROUND: Color = Color::srgba(0.0, 0.0, 0.1, 0.9);
/// Central circle background
pub const MOON_CIRCLE_BG: Color = Color::srgba(0.1, 0.1, 0.2, 0.7);
/// Cyan accent for borders
pub const CYAN_ACCENT: Color = Color::srgb(0.4, 0.8, 1.0);
/// Light blue-white for headers
pub const SPACE_HEADER_TEXT: Color = Color::srgb(0.9, 0.9, 1.0);

/// Currency colors
pub const MOONROCK_COLOR: Color = Color::srgb(0.9, 0.7, 0.3);
pub const MOONROCK_BG: Color = Color::srgba(0.2, 0.15, 0.05, 0.8);

/// Health colors
pub const HEALTH_RED: Color = Color::srgb(0.9, 0.2, 0.2);
pub const HEALTH_EMPTY: Color = Color::srgb(0.3, 0.3, 0.3);
pub const HEALTH_BG: Color = Color::srgba(0.3, 0.05, 0.05, 0.5);

/// Button colors
pub const BUTTON_TEXT: Color = Color::srgb(0.925, 0.925, 0.925);
pub const BUTTON_BACKGROUND: Color = Color::srgba(0.1, 0.3, 0.6, 0.8);
pub const BUTTON_HOVERED_BACKGROUND: Color = Color::srgba(0.15, 0.4, 0.7, 0.9);
pub const BUTTON_PRESSED_BACKGROUND: Color = Color::srgba(0.05, 0.2, 0.5, 0.9);
pub const BUTTON_BORDER: Color = Color::srgb(0.3, 0.6, 1.0);

/// Legacy colors (keeping for compatibility)
pub const LABEL_TEXT: Color = Color::srgb(0.867, 0.827, 0.412);
pub const HEADER_TEXT: Color = Color::srgb(0.988, 0.984, 0.800);
