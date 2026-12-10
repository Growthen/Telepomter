use std::path::PathBuf;

use eframe::egui;

use crate::fonts::FontOption;
use crate::state::{
    FONT_SIZE_STEP, MAX_FONT_SIZE, MAX_SPEED, MAX_TEXT_WIDTH_PCT, MIN_FONT_SIZE, MIN_SPEED,
    MIN_TEXT_WIDTH_PCT, SPEED_STEP, TEXT_WIDTH_STEP, TeleprompterState,
};
use crate::ui::build_script_layout_job;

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
            egui::Frame::side_top_panel(&ctx.style()).inner_margin(egui::Margin::symmetric(24, 14)),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("Teleprompter").size(21.0).strong());
                    ui.add_space(2.0);
                    ui.label(
                        egui::RichText::new("Pega tu guion, dale formato y pulsa Listo.")
                            .color(ui.visuals().weak_text_color()),
                    );
                });

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let theme_label = if state.dark_mode {
                        "☀ Modo claro"
                    } else {
                        "🌙 Modo oscuro"
                    };
                    if ui
                        .add(egui::Button::new(theme_label).min_size(egui::vec2(116.0, 32.0)))
                        .clicked()
                    {
                        state.dark_mode = !state.dark_mode;
                    }
                });
            });
        });

    let compact_footer = ctx.available_rect().width() < 840.0;
    let footer_height = if compact_footer { 104.0 } else { 66.0 };

    egui::TopBottomPanel::bottom("config_footer")
        .show_separator_line(false)
        .exact_height(footer_height)
        .frame(
            egui::Frame::side_top_panel(&ctx.style()).inner_margin(egui::Margin::symmetric(24, 14)),
        )
        .show(ctx, |ui| {
            ui.spacing_mut().interact_size.y = 28.0;
            if compact_footer {
                ui.vertical(|ui| {
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        show_numeric_controls(ui, state);
                    });
                    ui.add_space(6.0);
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        picked_font = show_font_combo(ui, state, fonts);
                        show_ready_button(ui, state);
                    });
                });
            } else {
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    show_numeric_controls(ui, state);
                    ui.add_space(12.0);
                    picked_font = show_font_combo(ui, state, fonts);
                    show_ready_button(ui, state);
                });
            }
        });

    egui::CentralPanel::default()
        .frame(
            egui::Frame::central_panel(&ctx.style()).inner_margin(egui::Margin::symmetric(24, 4)),
        )
        .show(ctx, |ui| {
            if show_format_toolbar(ui, state) {
                refocus_editor = true;
            }
            ui.add_space(8.0);

            let avail = ui.available_size();
            let prev_script = state.script.clone();
            let runs_snapshot = state.style_runs.clone();
            let selected_font = fonts.get(state.selected_font).cloned();
            let base_color = ui.visuals().text_color();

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

            egui::ScrollArea::vertical()
                .id_salt("config_script_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let mut output = egui::TextEdit::multiline(&mut state.script)
                        .hint_text("Escribe o pega aquí el guion del teleprompter...")
                        .min_size(avail)
                        .desired_width(f32::INFINITY)
                        .margin(egui::Margin::same(12))
                        .layouter(&mut layouter)
                        .show(ui);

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

    picked_font
}

/// Renders the Docs-style formatting bar above the editor; returns `true` if a formatting action ran.
fn show_format_toolbar(ui: &mut egui::Ui, state: &mut TeleprompterState) -> bool {
    let mut action_applied = false;
    let surface_fill = if state.dark_mode {
        egui::Color32::from_rgb(24, 28, 36)
    } else {
        egui::Color32::from_rgb(233, 237, 244)
    };
    let surface_stroke = if state.dark_mode {
        egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(42, 49, 64))
    } else {
        egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(203, 213, 225))
    };

    egui::Frame::NONE
        .fill(surface_fill)
        .stroke(surface_stroke)
        .corner_radius(egui::CornerRadius::same(8))
        .inner_margin(egui::Margin::symmetric(12, 6))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().interact_size.y = 28.0;
            let avail_w = ui.available_width();
            let selection = state.last_selection;
            let has_sel = selection.is_some();
            let is_bold = selection.is_some_and(|(lo, hi)| state.is_range_bold(lo, hi));

            ui.allocate_ui_with_layout(
                egui::vec2(ui.available_width(), 28.0),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    let bold_text = if is_bold {
                        egui::RichText::new("B")
                            .size(14.0)
                            .strong()
                            .color(egui::Color32::WHITE)
                    } else {
                        egui::RichText::new("B").size(14.0).strong()
                    };
                    let mut bold_btn =
                        egui::Button::new(bold_text).min_size(egui::vec2(34.0, 28.0));
                    if is_bold {
                        bold_btn = bold_btn.fill(egui::Color32::from_rgb(37, 99, 235));
                    }
                    if ui
                        .add_enabled(has_sel, bold_btn)
                        .on_hover_text("Negrita (Ctrl+B)")
                        .on_disabled_hover_text("Selecciona texto en el guion para aplicar negrita")
                        .clicked()
                        && let Some((lo, hi)) = selection
                    {
                        state.toggle_bold(lo, hi);
                        action_applied = true;
                    }

                    ui.add_space(8.0);

                    // Action button with a crisp bottom color bar (Docs style) so it always reads as a button.
                    let hl_rgb = state.highlight_color;
                    let hl_color = egui::Color32::from_rgb(hl_rgb[0], hl_rgb[1], hl_rgb[2]);
                    let hl_label = "Resaltar";
                    let hl_resp = ui
                        .add_enabled(
                            has_sel,
                            egui::Button::new(hl_label).min_size(egui::vec2(88.0, 28.0)),
                        )
                        .on_hover_text("Aplicar o quitar resaltado en la selección")
                        .on_disabled_hover_text("Selecciona texto en el guion para resaltar");

                    // Paint the active highlight color indicator bar along the bottom edge of the button.
                    let bar_rect = egui::Rect::from_min_max(
                        egui::pos2(hl_resp.rect.min.x + 6.0, hl_resp.rect.max.y - 3.5),
                        egui::pos2(hl_resp.rect.max.x - 6.0, hl_resp.rect.max.y - 1.0),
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

                    ui.add_space(4.0);
                    for (name, rgb) in HIGHLIGHT_PRESETS {
                        let active = state.highlight_color == rgb;
                        let (rect, resp) =
                            ui.allocate_exact_size(egui::vec2(22.0, 22.0), egui::Sense::click());
                        let fill = egui::Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                        let stroke = if active {
                            egui::Stroke::new(2.0_f32, ui.visuals().text_color())
                        } else if resp.hovered() {
                            egui::Stroke::new(1.5_f32, ui.visuals().text_color())
                        } else {
                            egui::Stroke::new(1.0_f32, egui::Color32::from_black_alpha(100))
                        };
                        ui.painter()
                            .rect(rect, 5.0, fill, stroke, egui::StrokeKind::Inside);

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

                    ui.add_space(8.0);

                    let can_clear = has_sel || !state.style_runs.is_empty();
                    let clear_tip = if has_sel {
                        "Quitar negrita y resaltado de la selección"
                    } else {
                        "Quitar todo el formato del guion"
                    };
                    if ui
                        .add_enabled(
                            can_clear,
                            egui::Button::new("Quitar formato").min_size(egui::vec2(104.0, 28.0)),
                        )
                        .on_hover_text(clear_tip)
                        .clicked()
                    {
                        state.clear_formatting(selection);
                        if has_sel {
                            action_applied = true;
                        }
                    }

                    if avail_w >= 720.0 {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let hint = if has_sel {
                                "Selección lista • Ctrl+B para negrita"
                            } else {
                                "Selecciona texto para dar formato"
                            };
                            ui.label(
                                egui::RichText::new(hint)
                                    .size(12.0)
                                    .color(ui.visuals().weak_text_color()),
                            );
                        });
                    }
                },
            );
        });

    action_applied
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
    dark_mode: bool,
) -> Option<StepperAction> {
    let mut action = None;
    let fill = if dark_mode {
        egui::Color32::from_rgb(26, 30, 38)
    } else {
        egui::Color32::WHITE
    };
    let border = if dark_mode {
        egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(50, 58, 74))
    } else {
        egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(203, 213, 225))
    };
    let divider_color = if dark_mode {
        egui::Color32::from_rgb(44, 51, 66)
    } else {
        egui::Color32::from_rgb(220, 226, 235)
    };

    ui.label(label);
    egui::Frame::NONE
        .fill(fill)
        .stroke(border)
        .corner_radius(egui::CornerRadius::same(6))
        .inner_margin(egui::Margin::symmetric(2, 1))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.spacing_mut().button_padding = egui::vec2(5.0, 2.0);
            ui.spacing_mut().interact_size.y = 24.0;

            ui.horizontal(|ui| {
                let dec_btn = egui::Button::new("▼")
                    .frame(false)
                    .min_size(egui::vec2(22.0, 24.0));
                if ui.add_enabled(value > min, dec_btn).clicked() {
                    action = Some(StepperAction::Delta(-step));
                }

                paint_stepper_divider(ui, divider_color);

                let mut v = value;
                ui.visuals_mut().widgets.inactive.weak_bg_fill = egui::Color32::TRANSPARENT;
                ui.visuals_mut().widgets.hovered.weak_bg_fill = egui::Color32::TRANSPARENT;
                ui.visuals_mut().widgets.inactive.bg_stroke = egui::Stroke::NONE;
                ui.visuals_mut().widgets.hovered.bg_stroke = egui::Stroke::NONE;
                let drag = egui::DragValue::new(&mut v)
                    .range(min..=max)
                    .speed(drag_speed)
                    .suffix(suffix);
                if ui.add_sized(egui::vec2(58.0, 24.0), drag).changed() {
                    action = Some(StepperAction::Set(v));
                }

                paint_stepper_divider(ui, divider_color);

                let inc_btn = egui::Button::new("▲")
                    .frame(false)
                    .min_size(egui::vec2(22.0, 24.0));
                if ui.add_enabled(value < max, inc_btn).clicked() {
                    action = Some(StepperAction::Delta(step));
                }
            });
        });

    action
}

fn paint_stepper_divider(ui: &mut egui::Ui, color: egui::Color32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(1.0, 16.0), egui::Sense::hover());
    ui.painter().rect_filled(rect, 0.0, color);
}

fn show_numeric_controls(ui: &mut egui::Ui, state: &mut TeleprompterState) {
    match show_stepper(
        ui,
        "Velocidad:",
        state.speed,
        MIN_SPEED,
        MAX_SPEED,
        SPEED_STEP,
        1.0,
        " px/s",
        state.dark_mode,
    ) {
        Some(StepperAction::Delta(d)) => state.adjust_speed(d),
        Some(StepperAction::Set(v)) => state.set_speed(v),
        None => {}
    }

    ui.add_space(10.0);

    match show_stepper(
        ui,
        "Tamaño:",
        state.font_size,
        MIN_FONT_SIZE,
        MAX_FONT_SIZE,
        FONT_SIZE_STEP,
        0.5,
        " pt",
        state.dark_mode,
    ) {
        Some(StepperAction::Delta(d)) => state.adjust_font_size(d),
        Some(StepperAction::Set(v)) => state.set_font_size(v),
        None => {}
    }

    ui.add_space(10.0);

    match show_stepper(
        ui,
        "Ancho:",
        state.text_width_pct,
        MIN_TEXT_WIDTH_PCT,
        MAX_TEXT_WIDTH_PCT,
        TEXT_WIDTH_STEP,
        1.0,
        " %",
        state.dark_mode,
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
) -> Option<PathBuf> {
    ui.label("Fuente:");
    let selected_name = fonts
        .get(state.selected_font)
        .map(|f| f.name.as_str())
        .unwrap_or("Por defecto");
    egui::ComboBox::from_id_salt("font_combo")
        .width(96.0)
        .selected_text(selected_name)
        .show_ui(ui, |ui| {
            for (idx, font) in fonts.iter().enumerate() {
                ui.selectable_value(&mut state.selected_font, idx, &font.name);
            }
        });

    if ui
        .add(egui::Button::new("+").min_size(egui::vec2(26.0, 26.0)))
        .on_hover_text("Añadir fuente (.ttf / .otf) o arrástrala sobre la ventana")
        .clicked()
    {
        return rfd::FileDialog::new()
            .add_filter("Fuentes", &["ttf", "otf"])
            .pick_file();
    }
    None
}

fn show_ready_button(ui: &mut egui::Ui, state: &mut TeleprompterState) {
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        let can_start = state.can_start();
        let label = if can_start {
            egui::RichText::new("Listo")
                .size(15.0)
                .strong()
                .color(egui::Color32::WHITE)
        } else {
            egui::RichText::new("Listo").size(15.0).strong()
        };
        let btn = egui::Button::new(label)
            .min_size(egui::vec2(110.0, 34.0))
            .fill(if can_start {
                egui::Color32::from_rgb(37, 99, 235)
            } else {
                ui.visuals().widgets.inactive.bg_fill
            });

        if ui.add_enabled(can_start, btn).clicked() {
            state.start_prompter();
        }
    });
}
