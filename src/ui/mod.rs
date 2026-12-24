pub mod config_view;
pub mod prompter_view;

use eframe::egui;

use crate::fonts::FontOption;
use crate::state::StyleRun;

pub const RADIUS_OUTER: f32 = 10.0;
pub const RADIUS_CONTROL: f32 = 6.0;
pub const RADIUS_SWATCH: f32 = 5.0;

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub bg_canvas: egui::Color32,
    pub bg_surface: egui::Color32,
    pub bg_surface_subtle: egui::Color32,
    pub bg_prompter: egui::Color32,
    pub border: egui::Color32,
    pub border_strong: egui::Color32,
    pub ink: egui::Color32,
    pub ink_muted: egui::Color32,
    pub ink_disabled: egui::Color32,
    pub accent: egui::Color32,
    pub accent_hover: egui::Color32,
    pub on_accent: egui::Color32,
}

impl Palette {
    pub fn for_mode(dark_mode: bool) -> Self {
        if dark_mode {
            Self {
                bg_canvas: egui::Color32::from_rgb(17, 19, 24),
                bg_surface: egui::Color32::from_rgb(24, 28, 36),
                bg_surface_subtle: egui::Color32::from_rgb(33, 39, 51),
                bg_prompter: egui::Color32::from_rgb(21, 24, 32),
                border: egui::Color32::from_rgb(43, 50, 64),
                border_strong: egui::Color32::from_rgb(63, 73, 93),
                ink: egui::Color32::from_rgb(241, 244, 249),
                ink_muted: egui::Color32::from_rgb(156, 166, 184),
                ink_disabled: egui::Color32::from_rgb(91, 101, 120),
                accent: egui::Color32::from_rgb(37, 99, 235),
                accent_hover: egui::Color32::from_rgb(56, 116, 245),
                on_accent: egui::Color32::WHITE,
            }
        } else {
            Self {
                bg_canvas: egui::Color32::from_rgb(243, 245, 248),
                bg_surface: egui::Color32::WHITE,
                bg_surface_subtle: egui::Color32::from_rgb(233, 237, 243),
                bg_prompter: egui::Color32::from_rgb(250, 251, 253),
                border: egui::Color32::from_rgb(212, 219, 230),
                border_strong: egui::Color32::from_rgb(176, 187, 204),
                ink: egui::Color32::from_rgb(17, 24, 39),
                ink_muted: egui::Color32::from_rgb(75, 85, 101),
                ink_disabled: egui::Color32::from_rgb(154, 164, 178),
                accent: egui::Color32::from_rgb(29, 78, 216),
                accent_hover: egui::Color32::from_rgb(30, 64, 175),
                on_accent: egui::Color32::WHITE,
            }
        }
    }
}

/// Unified geometric icon set drawn at consistent stroke weight across Windows, Linux, and macOS.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Sun,
    Moon,
    Minus,
    Plus,
    ChevronLeft,
    Play,
    Pause,
    Stop,
    FocusBands,
    ClearFormat,
}

pub fn paint_icon(painter: &egui::Painter, rect: egui::Rect, icon: Icon, color: egui::Color32) {
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.5;
    let stroke = egui::Stroke::new(1.6_f32, color);

    match icon {
        Icon::Sun => {
            painter.circle_stroke(c, r * 0.36, stroke);
            for i in 0..8 {
                let angle = (i as f32) * std::f32::consts::FRAC_PI_4;
                let dir = egui::vec2(angle.cos(), angle.sin());
                painter.line_segment([c + dir * (r * 0.62), c + dir * (r * 0.88)], stroke);
            }
        }
        Icon::Moon => {
            // Classic Lucide-style crescent: 270° outer arc (right -> bottom -> left -> top)
            // closed by an inward-curving arc around K = (d, -d).
            let outer_r = r * 0.82;
            let k_off = outer_r * 0.88;
            let k = c + egui::vec2(k_off, -k_off);
            let inner_r = (outer_r - k_off).hypot(k_off);

            let mut pts = Vec::with_capacity(40);
            for i in 0..=24 {
                let t = (i as f32 / 24.0) * (1.5 * std::f32::consts::PI);
                pts.push(c + egui::vec2(t.cos(), t.sin()) * outer_r);
            }

            let mut a_top = ((c.y - outer_r) - k.y).atan2(c.x - k.x);
            let mut a_right = (c.y - k.y).atan2((c.x + outer_r) - k.x);
            while a_right > a_top {
                a_right -= std::f32::consts::TAU;
            }
            if a_top - a_right > std::f32::consts::PI {
                a_top -= std::f32::consts::TAU;
            }
            for i in 1..16 {
                let t = a_top + (i as f32 / 16.0) * (a_right - a_top);
                pts.push(k + egui::vec2(t.cos(), t.sin()) * inner_r);
            }

            painter.add(egui::Shape::closed_line(pts, stroke));
        }
        Icon::Minus => {
            painter.line_segment(
                [c + egui::vec2(-r * 0.52, 0.0), c + egui::vec2(r * 0.52, 0.0)],
                stroke,
            );
        }
        Icon::Plus => {
            painter.line_segment(
                [c + egui::vec2(-r * 0.52, 0.0), c + egui::vec2(r * 0.52, 0.0)],
                stroke,
            );
            painter.line_segment(
                [c + egui::vec2(0.0, -r * 0.52), c + egui::vec2(0.0, r * 0.52)],
                stroke,
            );
        }
        Icon::ChevronLeft => {
            painter.add(egui::Shape::line(
                vec![
                    c + egui::vec2(r * 0.22, -r * 0.48),
                    c + egui::vec2(-r * 0.28, 0.0),
                    c + egui::vec2(r * 0.22, r * 0.48),
                ],
                stroke,
            ));
        }
        Icon::Play => {
            // Optical shift (+0.12*r) centers the visual weight of a triangle.
            let x_off = r * 0.12;
            painter.add(egui::Shape::convex_polygon(
                vec![
                    c + egui::vec2(-r * 0.42 + x_off, -r * 0.56),
                    c + egui::vec2(-r * 0.42 + x_off, r * 0.56),
                    c + egui::vec2(r * 0.54 + x_off, 0.0),
                ],
                color,
                egui::Stroke::NONE,
            ));
        }
        Icon::Pause => {
            let bar_w = (r * 0.28).max(2.2);
            let half_h = r * 0.52;
            let gap = r * 0.28;
            painter.rect_filled(
                egui::Rect::from_center_size(
                    c + egui::vec2(-gap, 0.0),
                    egui::vec2(bar_w, half_h * 2.0),
                ),
                1.0,
                color,
            );
            painter.rect_filled(
                egui::Rect::from_center_size(
                    c + egui::vec2(gap, 0.0),
                    egui::vec2(bar_w, half_h * 2.0),
                ),
                1.0,
                color,
            );
        }
        Icon::Stop => {
            let side = r * 0.96;
            painter.rect_filled(
                egui::Rect::from_center_size(c, egui::vec2(side, side)),
                2.0,
                color,
            );
        }
        Icon::FocusBands => {
            let half_w = r * 0.72;
            let bar_h = (r * 0.26).max(2.0);
            let top = egui::Rect::from_center_size(
                c + egui::vec2(0.0, -r * 0.44),
                egui::vec2(half_w * 2.0, bar_h),
            );
            let bot = egui::Rect::from_center_size(
                c + egui::vec2(0.0, r * 0.44),
                egui::vec2(half_w * 2.0, bar_h),
            );
            painter.rect_filled(top, 1.0, color);
            painter.rect_filled(bot, 1.0, color);
            painter.line_segment(
                [c + egui::vec2(-half_w * 0.75, 0.0), c + egui::vec2(half_w * 0.75, 0.0)],
                egui::Stroke::new(1.5_f32, color),
            );
        }
        Icon::ClearFormat => {
            // Subtle "T" with diagonal strike representing clear formatting.
            painter.line_segment(
                [c + egui::vec2(-r * 0.48, -r * 0.50), c + egui::vec2(r * 0.48, -r * 0.50)],
                stroke,
            );
            painter.line_segment(
                [c + egui::vec2(0.0, -r * 0.50), c + egui::vec2(0.0, r * 0.42)],
                stroke,
            );
            painter.line_segment(
                [c + egui::vec2(-r * 0.54, r * 0.54), c + egui::vec2(r * 0.54, -r * 0.34)],
                stroke,
            );
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonStyle {
    Secondary,
    Active,
    Primary,
    Disabled,
}

pub fn toolbar_button(
    ui: &mut egui::Ui,
    palette: &Palette,
    size: egui::Vec2,
    icon: Option<Icon>,
    label: Option<&str>,
    style: ButtonStyle,
) -> egui::Response {
    let enabled = style != ButtonStyle::Disabled;
    let primary = style == ButtonStyle::Primary;
    let sense = if enabled {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(size, sense);

    let (fill, border, fg) = match style {
        ButtonStyle::Disabled => (
            palette.bg_surface,
            egui::Stroke::new(1.0_f32, palette.border),
            palette.ink_disabled,
        ),
        ButtonStyle::Primary | ButtonStyle::Active => {
            let bg = if resp.is_pointer_button_down_on() || resp.hovered() {
                palette.accent_hover
            } else {
                palette.accent
            };
            (bg, egui::Stroke::NONE, palette.on_accent)
        }
        ButtonStyle::Secondary => {
            if resp.is_pointer_button_down_on() || resp.hovered() {
                (
                    palette.bg_surface_subtle,
                    egui::Stroke::new(1.0_f32, palette.border_strong),
                    palette.ink,
                )
            } else {
                (
                    palette.bg_surface,
                    egui::Stroke::new(1.0_f32, palette.border),
                    palette.ink,
                )
            }
        }
    };

    if resp.hovered() && enabled {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    let painter = ui.painter();
    let draw_rect = if resp.is_pointer_button_down_on() && enabled {
        rect.shrink(0.6)
    } else {
        rect
    };
    painter.rect(
        draw_rect,
        RADIUS_CONTROL,
        fill,
        border,
        egui::StrokeKind::Inside,
    );

    if resp.has_focus() && enabled {
        painter.rect_stroke(
            draw_rect.expand(1.5),
            RADIUS_CONTROL + 1.5,
            egui::Stroke::new(1.5_f32, palette.accent),
            egui::StrokeKind::Outside,
        );
    }

    let icon_sz = 14.0;
    let gap = 6.0;
    match (icon, label) {
        (Some(ic), Some(text)) => {
            let font_id = egui::FontId::proportional(if primary { 14.0 } else { 13.0 });
            let galley = painter.layout_no_wrap(text.to_string(), font_id, fg);
            let total_w = icon_sz + gap + galley.size().x;
            let start_x = draw_rect.center().x - total_w * 0.5;
            let icon_rect = egui::Rect::from_center_size(
                egui::pos2(start_x + icon_sz * 0.5, draw_rect.center().y),
                egui::vec2(icon_sz, icon_sz),
            );
            paint_icon(painter, icon_rect, ic, fg);
            painter.galley(
                egui::pos2(
                    start_x + icon_sz + gap,
                    draw_rect.center().y - galley.size().y * 0.5,
                ),
                galley,
                fg,
            );
        }
        (Some(ic), None) => {
            let icon_rect = egui::Rect::from_center_size(
                draw_rect.center(),
                egui::vec2(icon_sz, icon_sz),
            );
            paint_icon(painter, icon_rect, ic, fg);
        }
        (None, Some(text)) => {
            let font_id = egui::FontId::proportional(if primary { 14.5 } else { 13.0 });
            let galley = painter.layout_no_wrap(text.to_string(), font_id, fg);
            painter.galley(
                egui::pos2(
                    draw_rect.center().x - galley.size().x * 0.5,
                    draw_rect.center().y - galley.size().y * 0.5,
                ),
                galley,
                fg,
            );
        }
        (None, None) => {}
    }

    resp
}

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
