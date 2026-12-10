pub mod config_view;
pub mod prompter_view;

use eframe::egui;

use crate::fonts::FontOption;
use crate::state::StyleRun;

/// Picks high-contrast dark or light ink so highlighted text stays legible over any user RGB color.
pub fn contrast_ink([r, g, b]: [u8; 3]) -> egui::Color32 {
    let lum = 0.299 * f32::from(r) + 0.587 * f32::from(g) + 0.114 * f32::from(b);
    if lum >= 145.0 {
        egui::Color32::from_rgb(17, 24, 39)
    } else {
        egui::Color32::from_rgb(249, 250, 251)
    }
}

pub fn build_script_layout_job(
    text: &str,
    runs: &[StyleRun],
    font_size: f32,
    font: Option<&FontOption>,
    base_color: egui::Color32,
    wrap_width: f32,
) -> egui::text::LayoutJob {
    let regular_family = font
        .map(|f| f.family.clone())
        .unwrap_or(egui::FontFamily::Proportional);
    let bold_family = font
        .map(|f| f.bold_family.clone())
        .unwrap_or(egui::FontFamily::Proportional);

    let make_format = |bold: bool, highlight: Option<[u8; 3]>| {
        let (color, background) = match highlight {
            Some(rgb) => (
                contrast_ink(rgb),
                egui::Color32::from_rgb(rgb[0], rgb[1], rgb[2]),
            ),
            None => (base_color, egui::Color32::TRANSPARENT),
        };
        egui::TextFormat {
            font_id: egui::FontId::new(
                font_size,
                if bold {
                    bold_family.clone()
                } else {
                    regular_family.clone()
                },
            ),
            color,
            background,
            expand_bg: if highlight.is_some() { 1.5 } else { 0.0 },
            ..Default::default()
        }
    };

    let mut job = egui::text::LayoutJob {
        wrap: egui::text::TextWrapping {
            max_width: wrap_width,
            ..Default::default()
        },
        ..Default::default()
    };

    if text.is_empty() {
        job.append("", 0.0, make_format(false, None));
        return job;
    }

    let mut char_to_byte: Vec<usize> = text.char_indices().map(|(i, _)| i).collect();
    char_to_byte.push(text.len());
    let char_len = char_to_byte.len() - 1;

    let mut cursor = 0usize;
    for run in runs {
        let s = run.start.min(char_len);
        let e = run.end.min(char_len);
        if s >= e || e <= cursor {
            continue;
        }
        let s = s.max(cursor);
        if cursor < s {
            let slice = &text[char_to_byte[cursor]..char_to_byte[s]];
            job.append(slice, 0.0, make_format(false, None));
        }
        let slice = &text[char_to_byte[s]..char_to_byte[e]];
        job.append(slice, 0.0, make_format(run.bold, run.highlight));
        cursor = e;
    }

    if cursor < char_len {
        let slice = &text[char_to_byte[cursor]..text.len()];
        job.append(slice, 0.0, make_format(false, None));
    }

    job
}
