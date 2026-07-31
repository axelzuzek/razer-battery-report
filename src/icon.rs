use anyhow::Context;

use razer_battery_report as librazer;

use crate::config::IconSize;
#[cfg(not(target_os = "linux"))]
use tray_icon::Icon;

const ICON_SIZE: u32 = 64;
const MAX_BATTERY_LEVEL: usize = 100;

const GREEN: [u8; 4] = [72, 220, 96, 255];
const YELLOW: [u8; 4] = [255, 214, 0, 255];
const ORANGE: [u8; 4] = [255, 140, 0, 255];
const RED: [u8; 4] = [255, 64, 64, 255];
const SHADOW: [u8; 4] = [0, 0, 0, 220];

/// Holds pre-rendered percentage icons to avoid drawing them on every update.
#[derive(Clone)]
pub struct IconSet {
    #[cfg(not(target_os = "linux"))]
    pub white: Icon,
    #[cfg(not(target_os = "linux"))]
    green_levels: Vec<Icon>,
    #[cfg(not(target_os = "linux"))]
    yellow_levels: Vec<Icon>,
    #[cfg(not(target_os = "linux"))]
    orange_levels: Vec<Icon>,
    #[cfg(not(target_os = "linux"))]
    red_levels: Vec<Icon>,

    /// Pre-parsed ksni::Icon (ARGB32) for Linux.
    #[cfg(target_os = "linux")]
    pub white: ksni::Icon,
    #[cfg(target_os = "linux")]
    green_levels: Vec<ksni::Icon>,
    #[cfg(target_os = "linux")]
    yellow_levels: Vec<ksni::Icon>,
    #[cfg(target_os = "linux")]
    orange_levels: Vec<ksni::Icon>,
    #[cfg(target_os = "linux")]
    red_levels: Vec<ksni::Icon>,
}

impl IconSet {
    /// Loads the fallback icon and renders percentage icons from 0 through 100.
    pub fn load(icon_size: IconSize) -> anyhow::Result<Self> {
        let white_png = include_bytes!("../assets/mouse_white.png");

        #[cfg(not(target_os = "linux"))]
        {
            Ok(Self {
                white: load_icon(white_png).context("Failed to load fallback icon")?,
                green_levels: render_tray_icons(GREEN, icon_size)?,
                yellow_levels: render_tray_icons(YELLOW, icon_size)?,
                orange_levels: render_tray_icons(ORANGE, icon_size)?,
                red_levels: render_tray_icons(RED, icon_size)?,
            })
        }

        #[cfg(target_os = "linux")]
        {
            Ok(Self {
                white: parse_to_ksni(white_png).context("Failed to parse fallback icon")?,
                green_levels: render_ksni_icons(GREEN, icon_size),
                yellow_levels: render_ksni_icons(YELLOW, icon_size),
                orange_levels: render_ksni_icons(ORANGE, icon_size),
                red_levels: render_ksni_icons(RED, icon_size),
            })
        }
    }

    /// Select percentage icon based on battery status (Linux).
    #[cfg(target_os = "linux")]
    pub fn get_icon(
        &self,
        status: &librazer::BatteryStatus,
        _low_threshold: u8,
        _critical_threshold: u8,
    ) -> &ksni::Icon {
        match status {
            librazer::BatteryStatus::Charging(level) => self.level_icon(level.value()),
            librazer::BatteryStatus::Level(level) => self.level_icon(level.value()),
            librazer::BatteryStatus::Unknown => &self.white,
        }
    }

    #[cfg(target_os = "linux")]
    fn level_icon(&self, level: u8) -> &ksni::Icon {
        let index = normalize_level(level);
        match level {
            50..=u8::MAX => &self.green_levels[index],
            40..=49 => &self.yellow_levels[index],
            30..=39 => &self.orange_levels[index],
            _ => &self.red_levels[index],
        }
    }

    /// Select percentage icon based on battery status (Windows/macOS).
    #[cfg(not(target_os = "linux"))]
    pub fn get_icon(
        &self,
        status: &librazer::BatteryStatus,
        _low_threshold: u8,
        _critical_threshold: u8,
    ) -> &Icon {
        match status {
            librazer::BatteryStatus::Charging(level) => self.level_icon(level.value()),
            librazer::BatteryStatus::Level(level) => self.level_icon(level.value()),
            librazer::BatteryStatus::Unknown => &self.white,
        }
    }

    #[cfg(not(target_os = "linux"))]
    fn level_icon(&self, level: u8) -> &Icon {
        let index = normalize_level(level);
        match level {
            50..=u8::MAX => &self.green_levels[index],
            40..=49 => &self.yellow_levels[index],
            30..=39 => &self.orange_levels[index],
            _ => &self.red_levels[index],
        }
    }
}

fn normalize_level(level: u8) -> usize {
    usize::from(level.min(MAX_BATTERY_LEVEL as u8))
}

/// Render a compact 3x5 bitmap-font percentage icon.
fn render_percentage_rgba(level: u8, foreground: [u8; 4], icon_size: IconSize) -> Vec<u8> {
    let text = level.min(100).to_string();
    let digit_count = text.len() as u32;
    let glyph_width = 3;
    let glyph_height = 5;
    let spacing = if digit_count == 3 && icon_size == IconSize::Large {
        0
    } else {
        1
    };
    let units_w = digit_count * glyph_width + digit_count.saturating_sub(1) * spacing;

    let scale = match (icon_size, digit_count) {
        (IconSize::Small, 1) => 9,
        (IconSize::Small, 2) => 7,
        (IconSize::Small, _) => 4,
        (IconSize::Medium, 1) => 11,
        (IconSize::Medium, 2) => 8,
        (IconSize::Medium, _) => 5,
        (IconSize::Large, 1) => 12,
        (IconSize::Large, 2) => 9,
        (IconSize::Large, _) => 6,
    };

    let text_w = units_w * scale;
    let text_h = glyph_height * scale;
    let start_x = (ICON_SIZE - text_w) / 2;
    let start_y = (ICON_SIZE - text_h) / 2;

    let mut rgba = vec![0_u8; (ICON_SIZE * ICON_SIZE * 4) as usize];

    // Dark one-pixel-unit shadow keeps the digits readable on light taskbars.
    draw_text(
        &mut rgba,
        &text,
        start_x + 1,
        start_y + 1,
        scale,
        spacing,
        SHADOW,
    );
    draw_text(
        &mut rgba, &text, start_x, start_y, scale, spacing, foreground,
    );

    rgba
}

fn draw_text(
    rgba: &mut [u8],
    text: &str,
    start_x: u32,
    start_y: u32,
    scale: u32,
    spacing: u32,
    color: [u8; 4],
) {
    let mut cursor_x = start_x;
    for ch in text.chars() {
        let Some(pattern) = digit_pattern(ch) else {
            continue;
        };

        for (row, bits) in pattern.iter().enumerate() {
            for column in 0..3_u32 {
                if bits & (1 << (2 - column)) != 0 {
                    fill_rect(
                        rgba,
                        cursor_x + column * scale,
                        start_y + row as u32 * scale,
                        scale,
                        scale,
                        color,
                    );
                }
            }
        }

        cursor_x += (3 + spacing) * scale;
    }
}

fn fill_rect(rgba: &mut [u8], x: u32, y: u32, width: u32, height: u32, color: [u8; 4]) {
    for py in y..(y + height).min(ICON_SIZE) {
        for px in x..(x + width).min(ICON_SIZE) {
            let offset = ((py * ICON_SIZE + px) * 4) as usize;
            rgba[offset..offset + 4].copy_from_slice(&color);
        }
    }
}

fn digit_pattern(ch: char) -> Option<[u8; 5]> {
    Some(match ch {
        '0' => [0b111, 0b101, 0b101, 0b101, 0b111],
        '1' => [0b010, 0b110, 0b010, 0b010, 0b111],
        '2' => [0b111, 0b001, 0b111, 0b100, 0b111],
        '3' => [0b111, 0b001, 0b111, 0b001, 0b111],
        '4' => [0b101, 0b101, 0b111, 0b001, 0b001],
        '5' => [0b111, 0b100, 0b111, 0b001, 0b111],
        '6' => [0b111, 0b100, 0b111, 0b101, 0b111],
        '7' => [0b111, 0b001, 0b010, 0b010, 0b010],
        '8' => [0b111, 0b101, 0b111, 0b101, 0b111],
        '9' => [0b111, 0b101, 0b111, 0b001, 0b111],
        _ => return None,
    })
}

#[cfg(not(target_os = "linux"))]
fn render_tray_icons(color: [u8; 4], icon_size: IconSize) -> anyhow::Result<Vec<Icon>> {
    (0..=MAX_BATTERY_LEVEL)
        .map(|level| {
            Icon::from_rgba(
                render_percentage_rgba(level as u8, color, icon_size),
                ICON_SIZE,
                ICON_SIZE,
            )
            .context("Failed to create percentage tray icon")
        })
        .collect()
}

#[cfg(target_os = "linux")]
fn render_ksni_icons(color: [u8; 4], icon_size: IconSize) -> Vec<ksni::Icon> {
    (0..=MAX_BATTERY_LEVEL)
        .map(|level| {
            let mut data = render_percentage_rgba(level as u8, color, icon_size);
            for pixel in data.chunks_exact_mut(4) {
                pixel.rotate_right(1); // R,G,B,A -> A,R,G,B
            }
            ksni::Icon {
                width: ICON_SIZE as i32,
                height: ICON_SIZE as i32,
                data,
            }
        })
        .collect()
}

/// Converts PNG bytes to `ksni::Icon` (ARGB32 format).
#[cfg(target_os = "linux")]
fn parse_to_ksni(png_bytes: &[u8]) -> anyhow::Result<ksni::Icon> {
    let img = image::load_from_memory(png_bytes)?.into_rgba8();
    let (width, height) = img.dimensions();
    let mut data = img.into_vec();

    // Convert RGBA to ARGB32 (network byte order)
    for pixel in data.chunks_exact_mut(4) {
        pixel.rotate_right(1); // R,G,B,A -> A,R,G,B
    }

    Ok(ksni::Icon {
        width: width as i32,
        height: height as i32,
        data,
    })
}

/// Helper to parse PNG bytes into a Tray Icon (Windows/macOS only).
#[cfg(not(target_os = "linux"))]
fn load_icon(bytes: &[u8]) -> anyhow::Result<Icon> {
    let image = image::load_from_memory(bytes)
        .context("Failed to parse image bytes")?
        .into_rgba8();

    let (width, height) = image.dimensions();
    let rgba = image.into_raw();

    Icon::from_rgba(rgba, width, height).context("Failed to create tray icon")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_expected_buffer_size() {
        let rgba = render_percentage_rgba(73, GREEN, IconSize::Medium);
        assert_eq!(rgba.len(), (ICON_SIZE * ICON_SIZE * 4) as usize);
    }

    #[test]
    fn clamps_values_above_100() {
        assert_eq!(
            render_percentage_rgba(255, GREEN, IconSize::Medium),
            render_percentage_rgba(100, GREEN, IconSize::Medium)
        );
    }
}
