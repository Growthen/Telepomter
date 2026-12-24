use std::path::PathBuf;

use eframe::egui;

use crate::fonts::FontOption;
use crate::state::{
    FONT_SIZE_STEP, MAX_FONT_SIZE, MAX_SPEED, MAX_TEXT_WIDTH_PCT, MIN_FONT_SIZE, MIN_SPEED,
    MIN_TEXT_WIDTH_PCT, SPEED_STEP, TEXT_WIDTH_STEP, TeleprompterState,
};
use crate::ui::{
    ButtonStyle, Icon, Palette, RADIUS_CONTROL, RADIUS_OUTER, RADIUS_SWATCH,
    build_script_layout_job, paint_icon, toolbar_button,
};

const HIGHLIGHT_PRESETS: [(&str, [u8; 3]); 4] = [
    ("Amarillo", [253, 224, 71]),
    ("Verde", [134, 239, 172]),
    ("Celeste", [125, 211, 252]),
    ("Rosa", [249, 168, 212]),
];

pub fn show(
    ctx: &egui::Context,
    state: &mut TeleprompterState,
    fonts: &[FontOption],
) -> Option<PathBuf> {
    let p = Palette::for_mode(state.dark_mode);
    let mut refocus_editor = false;

    if let Some((lo, hi)) = state.last_selection
        && ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::B))
    {
        state.toggle_bold(lo, hi);
        refocus_editor = true;
    }

    let mut picked_font = None;
    egui::TopBottomPanel::top("config_header")
        .show_separator_line(false)
        .frame(
            egui::Frame::side_top_panel(&ctx.style())
                .fill(p.bg_canvas)
                .inner_margin(egui::Margin::symmetric(24, 14)),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(
                        egui::RichText::new("Teleprompter")
                            .size(20.0)
                            .strong()
                            .color(p.ink),
                    );
                    let meta = script_summary(&state.script);
                    ui.label(egui::RichText::new(meta).size(12.5).color(p.ink_muted));
                });

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let (icon, label) = if state.dark_mode {
                        (Icon::Sun, "Claro")
                    } else {
                        (Icon::Moon, "Oscuro")
                    };
                    if toolbar_button(
                        ui,
                        &p,
                        egui::vec2(88.0, 32.0),
                        Some(icon),
                        Some(label),
                        ButtonStyle::Secondary,
                    )
                    .on_hover_text("Alternar tema claro / oscuro")
                    .clicked()
                    {
                        state.dark_mode = !state.dark_mode;
                    }
                });
            });
        });

    let compact_footer = ctx.available_rect().width() < 860.0;
    let footer_height = if compact_footer { 104.0 } else { 66.0 };

    egui::TopBottomPanel::bottom("config_footer")
        .show_separator_line(false)
        .exact_height(footer_height)
        .frame(
            egui::Frame::side_top_panel(&ctx.style())
                .fill(p.bg_canvas)
                .inner_margin(egui::Margin::symmetric(24, 14)),
        )
        .show(ctx, |ui| {
            ui.spacing_mut().interact_size.y = 28.0;
            if compact_footer {
                ui.vertical(|ui| {
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        show_numeric_controls(ui, state, &p);
                    });
                    ui.add_space(6.0);
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        picked_font = show_font_combo(ui, state, fonts, &p);
                        show_ready_button(ui, state, &p);
                    });
                });
            } else {
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    show_numeric_controls(ui, state, &p);
                    ui.add_space(12.0);
                    picked_font = show_font_combo(ui, state, fonts, &p);
                    show_ready_button(ui, state, &p);
                });
            }
        });

    egui::CentralPanel::default()
        .frame(
            egui::Frame::central_panel(&ctx.style())
                .fill(p.bg_canvas)
                .inner_margin(egui::Margin::symmetric(24, 2)),
        )
        .show(ctx, |ui| {
            if show_format_toolbar(ui, state, &p) {
                refocus_editor = true;
            }
            ui.add_space(10.0);

            let editor_focus_id = ui.id().with("script_editor_focused");
            let is_focused = ctx.data(|d| d.get_temp::<bool>(editor_focus_id).unwrap_or(false));
            let sheet_border = if is_focused {
                egui::Stroke::new(1.5_f32, p.accent)
            } else {
                egui::Stroke::new(1.0_f32, p.border)
            };

            let outer_avail = ui.available_size();
            let prev_script = state.script.clone();
            let runs_snapshot = state.style_runs.clone();
            let selected_font = fonts.get(state.selected_font).cloned();
            let base_color = p.ink;

            let mut layouter = |ui: &egui::Ui, buf: &dyn egui::TextBuffer, wrap_width: f32| {
                let job = build_script_layout_job(
                    buf.as_str(),
                    &runs_snapshot,
                    15.0,
                    selected_font.as_ref(),
                    base_color,
                    wrap_width,
                );
                ui.fonts_mut(|f| f.layout_job(job))
            };

            egui::Frame::NONE
                .fill(p.bg_surface)
                .stroke(sheet_border)
                .corner_radius(egui::CornerRadius::same(RADIUS_OUTER as u8))
                .inner_margin(egui::Margin::same(1))
                .show(ui, |ui| {
                    let inner_avail = egui::vec2(
                        (outer_avail.x - 2.0).max(1.0),
                        (outer_avail.y - 2.0).max(1.0),
                    );
                    egui::ScrollArea::vertical()
                        .id_salt("config_script_scroll")
                        .auto_shrink([false, false])
                        .max_height(inner_avail.y)
                        .show(ui, |ui| {
                            let mut output = egui::TextEdit::multiline(&mut state.script)
                                .hint_text("Escribe o pega aquí el guion del teleprompter...")
                                .frame(false)
                                .min_size(inner_avail)
                                .desired_width(f32::INFINITY)
                                .margin(egui::Margin::symmetric(18, 16))
                                .layouter(&mut layouter)
                                .show(ui);

                            let editor_focused = output.response.has_focus();
                            ctx.data_mut(|d| {
                                d.insert_temp(editor_focus_id, editor_focused);
                            });

                            if output.response.changed() {
                                state.sync_styles_after_edit(&prev_script);
                                ctx.request_repaint();
                            }

                            if refocus_editor {
                                if let Some((lo, hi)) = state.last_selection {
                                    output.state.cursor.set_char_range(Some(
                                        egui::text::CCursorRange::two(
                                            egui::text::CCursor::new(lo),
                                            egui::text::CCursor::new(hi),
                                        ),
                                    ));
                                    output.state.store(ctx, output.response.id);
                                }
                                output.response.request_focus();
                                ctx.request_repaint();
                            } else if let Some(range) = output.cursor_range {
                                let lo = range.primary.index.min(range.secondary.index);
                                let hi = range.primary.index.max(range.secondary.index);
                                if lo < hi {
                                    state.last_selection = Some((lo, hi));
                                } else if output.response.has_focus() {
                                    state.last_selection = None;
                                }
                            }
                        });
                });
        });

    picked_font
}

fn script_summary(script: &str) -> String {
    let words = script.split_whitespace().count();
    if words == 0 {
        return "Pega tu guion para empezar".to_string();
    }
    // Average comfortable broadcast speaking cadence: ~130 words per minute.
    let secs = ((words as f32 / 130.0) * 60.0).round() as u32;
    let mins = secs / 60;
    let rem = secs % 60;
    let noun = if words == 1 { "palabra" } else { "palabras" };
    format!("{words} {noun} • ~{mins}:{rem:02} de lectura")
}

/// Renders the Docs-style formatting bar above the editor; returns `true` if a formatting action ran.
fn show_format_toolbar(
    ui: &mut egui::Ui,
    state: &mut TeleprompterState,
    p: &Palette,
) -> bool {
    let mut action_applied = false;

    egui::Frame::NONE
        .fill(p.bg_surface)
        .stroke(egui::Stroke::new(1.0_f32, p.border))
        .corner_radius(egui::CornerRadius::same(RADIUS_OUTER as u8))
        .inner_margin(egui::Margin::symmetric(10, 6))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let avail_w = ui.available_width();
            let selection = state.last_selection;
            let has_sel = selection.is_some();
            let is_bold = selection.is_some_and(|(lo, hi)| state.is_range_bold(lo, hi));

            ui.allocate_ui_with_layout(
                egui::vec2(ui.available_width(), 28.0),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    let bold_style = if !has_sel {
                        ButtonStyle::Disabled
                    } else if is_bold {
                        ButtonStyle::Active
                    } else {
                        ButtonStyle::Secondary
                    };
                    if toolbar_button(
                        ui,
                        p,
                        egui::vec2(32.0, 28.0),
                        None,
                        Some("B"),
                        bold_style,
                    )
                    .on_hover_text("Negrita (Ctrl+B)")
                    .on_disabled_hover_text("Selecciona texto en el guion para aplicar negrita")
                    .clicked()
                        && let Some((lo, hi)) = selection
                    {
                        state.toggle_bold(lo, hi);
                        action_applied = true;
                    }

                    paint_divider(ui, p.border, 16.0);

                    let hl_rgb = state.highlight_color;
                    let hl_color = egui::Color32::from_rgb(hl_rgb[0], hl_rgb[1], hl_rgb[2]);
                    let hl_resp = toolbar_button(
                        ui,
                        p,
                        egui::vec2(82.0, 28.0),
                        None,
                        Some("Resaltar"),
                        if has_sel {
                            ButtonStyle::Secondary
                        } else {
                            ButtonStyle::Disabled
                        },
                    )
                    .on_hover_text("Aplicar o quitar resaltado en la selección")
                    .on_disabled_hover_text("Selecciona texto en el guion para resaltar");

                    // Crisp bottom swatch bar signals the active highlighter color like Google Docs.
                    let bar_rect = egui::Rect::from_min_max(
                        egui::pos2(hl_resp.rect.min.x + 8.0, hl_resp.rect.max.y - 3.5),
                        egui::pos2(hl_resp.rect.max.x - 8.0, hl_resp.rect.max.y - 1.0),
                    );
                    ui.painter().rect_filled(bar_rect, 1.5, hl_color);

                    if hl_resp.clicked()
                        && let Some((lo, hi)) = selection
                    {
                        state.toggle_highlight(lo, hi, state.highlight_color);
                        action_applied = true;
                    }

                    if ui
                        .color_edit_button_srgb(&mut state.highlight_color)
                        .on_hover_text("Elegir color de resaltador")
                        .changed()
                        && let Some((lo, hi)) = selection
                    {
                        state.set_highlight(lo, hi, state.highlight_color);
                    }

                    ui.add_space(2.0);
                    let neutral_edge = if state.dark_mode {
                        egui::Color32::from_white_alpha(40)
                    } else {
                        egui::Color32::from_black_alpha(38)
                    };
                    for (name, rgb) in HIGHLIGHT_PRESETS {
                        let active = state.highlight_color == rgb;
                        let (rect, resp) =
                            ui.allocate_exact_size(egui::vec2(22.0, 22.0), egui::Sense::click());
                        let fill = egui::Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                        let stroke = if active {
                            egui::Stroke::new(2.0_f32, p.ink)
                        } else if resp.hovered() {
                            egui::Stroke::new(1.5_f32, p.ink_muted)
                        } else {
                            egui::Stroke::new(1.0_f32, neutral_edge)
                        };
                        let draw_rect = if resp.is_pointer_button_down_on() {
                            rect.shrink(1.0)
                        } else {
                            rect
                        };
                        ui.painter().rect(
                            draw_rect,
                            RADIUS_SWATCH,
                            fill,
                            stroke,
                            egui::StrokeKind::Inside,
                        );

                        if resp
                            .on_hover_text(format!("Resaltar en {name}"))
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .clicked()
                        {
                            state.highlight_color = rgb;
                            if let Some((lo, hi)) = selection {
                                state.set_highlight(lo, hi, rgb);
                                action_applied = true;
                            }
                        }
                    }

                    paint_divider(ui, p.border, 16.0);

                    let can_clear = has_sel || !state.style_runs.is_empty();
                    let clear_tip = if has_sel {
                        "Quitar negrita y resaltado de la selección"
                    } else {
                        "Quitar todo el formato del guion"
                    };
                    if toolbar_button(
                        ui,
                        p,
                        egui::vec2(92.0, 28.0),
                        Some(Icon::ClearFormat),
                        Some("Limpiar"),
                        if can_clear {
                            ButtonStyle::Secondary
                        } else {
                            ButtonStyle::Disabled
                        },
                    )
                    .on_hover_text(clear_tip)
                    .clicked()
                    {
                        state.clear_formatting(selection);
                        if has_sel {
                            action_applied = true;
                        }
                    }

                    if avail_w >= 690.0 {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let hint = if has_sel {
                                "Ctrl+B para negrita"
                            } else {
                                "Selecciona texto para formatear"
                            };
                            ui.label(egui::RichText::new(hint).size(12.0).color(p.ink_muted));
                        });
                    }
                },
            );
        });

    action_applied
}

fn paint_divider(ui: &mut egui::Ui, color: egui::Color32, height: f32) {
    ui.add_space(2.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(1.0, height), egui::Sense::hover());
    ui.painter().rect_filled(rect, 0.0, color);
    ui.add_space(2.0);
}

enum StepperAction {
    Delta(f32),
    Set(f32),
}

#[allow(clippy::too_many_arguments)]
fn show_stepper(
    ui: &mut egui::Ui,
    label: &str,
    value: f32,
    min: f32,
    max: f32,
    step: f32,
    drag_speed: f64,
    suffix: &str,
    p: &Palette,
) -> Option<StepperAction> {
    let mut action = None;

    ui.label(egui::RichText::new(label).size(13.0).color(p.ink_muted));
    egui::Frame::NONE
        .fill(p.bg_surface)
        .stroke(egui::Stroke::new(1.0_f32, p.border))
        .corner_radius(egui::CornerRadius::same(RADIUS_CONTROL as u8))
        .inner_margin(egui::Margin::symmetric(0, 0))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.spacing_mut().interact_size.y = 28.0;

            ui.horizontal(|ui| {
                let dec_enabled = value > min;
                let (dec_rect, dec_resp) = ui.allocate_exact_size(
                    egui::vec2(26.0, 28.0),
                    if dec_enabled {
                        egui::Sense::click()
                    } else {
                        egui::Sense::hover()
                    },
                );
                if dec_enabled && dec_resp.hovered() {
                    ui.painter().rect_filled(
                        dec_rect.shrink(1.0),
                        egui::CornerRadius {
                            nw: (RADIUS_CONTROL - 1.0) as u8,
                            sw: (RADIUS_CONTROL - 1.0) as u8,
                            ne: 0,
                            se: 0,
                        },
                        p.bg_surface_subtle,
                    );
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                paint_icon(
                    ui.painter(),
                    egui::Rect::from_center_size(dec_rect.center(), egui::vec2(12.0, 12.0)),
                    Icon::Minus,
                    if dec_enabled { p.ink } else { p.ink_disabled },
                );
                if dec_enabled && dec_resp.clicked() {
                    action = Some(StepperAction::Delta(-step));
                }

                paint_stepper_line(ui, p.border);

                let mut v = value;
                ui.visuals_mut().widgets.inactive.weak_bg_fill = egui::Color32::TRANSPARENT;
                ui.visuals_mut().widgets.hovered.weak_bg_fill = egui::Color32::TRANSPARENT;
                ui.visuals_mut().widgets.inactive.bg_stroke = egui::Stroke::NONE;
                ui.visuals_mut().widgets.hovered.bg_stroke = egui::Stroke::NONE;
                let drag = egui::DragValue::new(&mut v)
                    .range(min..=max)
                    .max_decimals(0)
                    .speed(drag_speed)
                    .suffix(suffix);
                if ui.add_sized(egui::vec2(54.0, 28.0), drag).changed() {
                    action = Some(StepperAction::Set(v));
                }

                paint_stepper_line(ui, p.border);

                let inc_enabled = value < max;
                let (inc_rect, inc_resp) = ui.allocate_exact_size(
                    egui::vec2(26.0, 28.0),
                    if inc_enabled {
                        egui::Sense::click()
                    } else {
                        egui::Sense::hover()
                    },
                );
                if inc_enabled && inc_resp.hovered() {
                    ui.painter().rect_filled(
                        inc_rect.shrink(1.0),
                        egui::CornerRadius {
                            nw: 0,
                            sw: 0,
                            ne: (RADIUS_CONTROL - 1.0) as u8,
                            se: (RADIUS_CONTROL - 1.0) as u8,
                        },
                        p.bg_surface_subtle,
                    );
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                paint_icon(
                    ui.painter(),
                    egui::Rect::from_center_size(inc_rect.center(), egui::vec2(12.0, 12.0)),
                    Icon::Plus,
                    if inc_enabled { p.ink } else { p.ink_disabled },
                );
                if inc_enabled && inc_resp.clicked() {
                    action = Some(StepperAction::Delta(step));
                }
            });
        });

    action
}

fn paint_stepper_line(ui: &mut egui::Ui, color: egui::Color32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(1.0, 28.0), egui::Sense::hover());
    ui.painter().rect_filled(rect, 0.0, color);
}

fn show_numeric_controls(ui: &mut egui::Ui, state: &mut TeleprompterState, p: &Palette) {
    match show_stepper(
        ui,
        "Velocidad",
        state.speed,
        MIN_SPEED,
        MAX_SPEED,
        SPEED_STEP,
        1.0,
        " px/s",
        p,
    ) {
        Some(StepperAction::Delta(d)) => state.adjust_speed(d),
        Some(StepperAction::Set(v)) => state.set_speed(v),
        None => {}
    }

    ui.add_space(10.0);

    match show_stepper(
        ui,
        "Tamaño",
        state.font_size,
        MIN_FONT_SIZE,
        MAX_FONT_SIZE,
        FONT_SIZE_STEP,
        0.5,
        " pt",
        p,
    ) {
        Some(StepperAction::Delta(d)) => state.adjust_font_size(d),
        Some(StepperAction::Set(v)) => state.set_font_size(v),
        None => {}
    }

    ui.add_space(10.0);

    match show_stepper(
        ui,
        "Ancho",
        state.text_width_pct,
        MIN_TEXT_WIDTH_PCT,
        MAX_TEXT_WIDTH_PCT,
        TEXT_WIDTH_STEP,
        1.0,
        " %",
        p,
    ) {
        Some(StepperAction::Delta(d)) => state.adjust_text_width_pct(d),
        Some(StepperAction::Set(v)) => state.set_text_width_pct(v),
        None => {}
    }
}

fn show_font_combo(
    ui: &mut egui::Ui,
    state: &mut TeleprompterState,
    fonts: &[FontOption],
    p: &Palette,
) -> Option<PathBuf> {
    ui.label(egui::RichText::new("Fuente").size(13.0).color(p.ink_muted));
    let selected_name = fonts
        .get(state.selected_font)
        .map(|f| f.name.as_str())
        .unwrap_or("Por defecto");
    egui::ComboBox::from_id_salt("font_combo")
        .width(102.0)
        .selected_text(selected_name)
        .show_ui(ui, |ui| {
            for (idx, font) in fonts.iter().enumerate() {
                ui.selectable_value(&mut state.selected_font, idx, &font.name);
            }
        });

    if toolbar_button(
        ui,
        p,
        egui::vec2(28.0, 28.0),
        Some(Icon::Plus),
        None,
        ButtonStyle::Secondary,
    )
    .on_hover_text("Añadir fuente (.ttf / .otf) o arrástrala sobre la ventana")
    .clicked()
    {
        return rfd::FileDialog::new()
            .add_filter("Fuentes", &["ttf", "otf"])
            .pick_file();
    }
    None
}

fn show_ready_button(ui: &mut egui::Ui, state: &mut TeleprompterState, p: &Palette) {
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        let can_start = state.can_start();
        if toolbar_button(
            ui,
            p,
            egui::vec2(114.0, 34.0),
            Some(Icon::Play),
            Some("Listo"),
            if can_start {
                ButtonStyle::Primary
            } else {
                ButtonStyle::Disabled
            },
        )
        .on_disabled_hover_text("Escribe o pega un guion para comenzar")
        .clicked()
        {
            state.start_prompter();
        }
    });
}
