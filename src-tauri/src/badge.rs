//! Unread badge surfacing.
//!
//! - Tray tooltip (all platforms).
//! - macOS: native dock badge via `set_badge_count`.
//! - Windows: a taskbar overlay icon (`set_badge_count` is a no-op on Windows),
//!   rendered at runtime as raw RGBA — a red disc with the count drawn in a
//!   tiny self-contained 3x5 bitmap font, so there is no font-file dependency.

use tauri::tray::TrayIcon;
use tauri::{Runtime, WebviewWindow};

/// Update every unread surface for the given count.
pub fn update_badge<R: Runtime>(window: &WebviewWindow<R>, tray: &TrayIcon<R>, count: u32) {
    let tooltip = if count > 0 {
        format!("WhatsApp — {count} unread")
    } else {
        "WhatsApp".to_string()
    };
    let _ = tray.set_tooltip(Some(&tooltip));

    #[cfg(target_os = "macos")]
    {
        let _ = window.set_badge_count(if count > 0 { Some(count as i64) } else { None });
    }

    #[cfg(windows)]
    {
        if count == 0 {
            let _ = window.set_overlay_icon(None);
        } else {
            // 1..=9 show the digit; 10+ collapse to "9+".
            let label = if count >= 10 {
                "9+".to_string()
            } else {
                count.to_string()
            };
            if let Some(icon) = render_overlay(&label) {
                let _ = window.set_overlay_icon(Some(icon));
            }
        }
    }
}

/// 3x5 bitmap glyphs. Each row's low 3 bits are pixels, MSB = leftmost column.
#[cfg(windows)]
fn glyph(c: char) -> Option<[u8; 5]> {
    Some(match c {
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
        '+' => [0b000, 0b010, 0b111, 0b010, 0b000],
        _ => return None,
    })
}

/// Render a 16x16 RGBA overlay icon: red disc + white `label`.
#[cfg(windows)]
fn render_overlay(label: &str) -> Option<tauri::image::Image<'static>> {
    const SIZE: i32 = 16;
    const GLYPH_W: i32 = 3;
    const GLYPH_H: i32 = 5;
    // Notification red, fully opaque.
    const RED: [u8; 4] = [0xE5, 0x3E, 0x3E, 0xFF];
    const WHITE: [u8; 4] = [0xFF, 0xFF, 0xFF, 0xFF];

    let mut rgba = vec![0u8; (SIZE * SIZE * 4) as usize];

    let mut put = |x: i32, y: i32, color: [u8; 4]| {
        if x < 0 || y < 0 || x >= SIZE || y >= SIZE {
            return;
        }
        let i = ((y * SIZE + x) * 4) as usize;
        rgba[i..i + 4].copy_from_slice(&color);
    };

    // Filled disc covering the whole icon.
    let c = (SIZE as f32 - 1.0) / 2.0;
    let r = SIZE as f32 / 2.0;
    for y in 0..SIZE {
        for x in 0..SIZE {
            let dx = x as f32 - c;
            let dy = y as f32 - c;
            if dx * dx + dy * dy <= r * r {
                put(x, y, RED);
            }
        }
    }

    // A single digit renders larger (scale 3) than the two-glyph "9+" (scale 2).
    let glyphs: Vec<[u8; 5]> = label.chars().filter_map(glyph).collect();
    if glyphs.is_empty() {
        return None;
    }
    let scale: i32 = if glyphs.len() == 1 { 3 } else { 2 };
    let gap: i32 = scale;
    let total_w = glyphs.len() as i32 * GLYPH_W * scale + (glyphs.len() as i32 - 1) * gap;
    let total_h = GLYPH_H * scale;
    let mut ox = (SIZE - total_w) / 2;
    let oy = (SIZE - total_h) / 2;

    for g in &glyphs {
        for (row, bits) in g.iter().enumerate() {
            for col in 0..GLYPH_W {
                if (bits >> (GLYPH_W - 1 - col)) & 1 == 1 {
                    for sy in 0..scale {
                        for sx in 0..scale {
                            put(ox + col * scale + sx, oy + row as i32 * scale + sy, WHITE);
                        }
                    }
                }
            }
        }
        ox += GLYPH_W * scale + gap;
    }

    Some(tauri::image::Image::new_owned(
        rgba,
        SIZE as u32,
        SIZE as u32,
    ))
}
