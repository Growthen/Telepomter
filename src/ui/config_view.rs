use std::path::PathBuf;

use eframe::egui;

use crate::fonts::FontOption;
use crate::state::{
    FONT_SIZE_STEP, MAX_FONT_SIZE, MAX_SPEED, MAX_TEXT_WIDTH_PCT, MIN_FONT_SIZE, MIN_SPEED,
    MIN_TEXT_WIDTH_PCT, SPEED_STEP, TEXT_WIDTH_STEP, TeleprompterState,
};

pub fn show(
    ctx: &egui::Context,
    state: &mut TeleprompterState,
    fonts: &[FontOption],
) -> Option<PathBuf> {
    let mut picked_font = None;
    egui::TopBottomPanel::top("config_header")
        .show_separator_line(false)
        .frame(
            egui::Frame::side_top_panel(&ctx.style()).inner_margin(egui::Margin::symmetric(24, 16)),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("Teleprompter").size(22.0).strong());
                    ui.add_space(2.0);
                    ui.label(
                        egui::RichText::new("Pega tu guion, ajusta la lectura y pulsa Listo.")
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

    let compact_footer = ctx.available_rect().width() < 860.0;
    let footer_height = if compact_footer { 108.0 } else { 68.0 };

    egui::TopBottomPanel::bottom("config_footer")
        .show_separator_line(false)
        .exact_height(footer_height)
        .frame(
            egui::Frame::side_top_panel(&ctx.style()).inner_margin(egui::Margin::symmetric(24, 16)),
        )
        .show(ctx, |ui| {
            ui.spacing_mut().interact_size.y = 28.0;
            if compact_footer {
                ui.vertical(|ui| {
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        show_numeric_controls(ui, state);
                    });
                    ui.add_space(4.0);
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
            egui::Frame::central_panel(&ctx.style()).inner_margin(egui::Margin::symmetric(24, 16)),
        )
        .show(ctx, |ui| {
            let avail = ui.available_size();
            egui::ScrollArea::vertical()
                .id_salt("config_script_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.add_sized(
                        avail,
                        egui::TextEdit::multiline(&mut state.script)
                            .hint_text("Escribe o pega aquí el guion del teleprompter...")
                            .desired_width(f32::INFINITY)
                            .margin(egui::Margin::same(12)),
                    );
                });
        });

    picked_font
}

fn show_numeric_controls(ui: &mut egui::Ui, state: &mut TeleprompterState) {
    ui.label("Velocidad:");
    if ui
        .add_enabled(state.speed > MIN_SPEED, egui::Button::new("▼"))
        .clicked()
    {
        state.adjust_speed(-SPEED_STEP);
    }
    let mut speed = state.speed;
    if ui
        .add(
            egui::DragValue::new(&mut speed)
                .range(MIN_SPEED..=MAX_SPEED)
                .speed(1.0)
                .suffix(" px/s"),
        )
        .changed()
    {
        state.set_speed(speed);
    }
    if ui
        .add_enabled(state.speed < MAX_SPEED, egui::Button::new("▲"))
        .clicked()
    {
        state.adjust_speed(SPEED_STEP);
    }

    ui.add_space(12.0);

    ui.label("Tamaño:");
    if ui
        .add_enabled(state.font_size > MIN_FONT_SIZE, egui::Button::new("▼"))
        .clicked()
    {
        state.adjust_font_size(-FONT_SIZE_STEP);
    }
    let mut font_size = state.font_size;
    if ui
        .add(
            egui::DragValue::new(&mut font_size)
                .range(MIN_FONT_SIZE..=MAX_FONT_SIZE)
                .speed(0.5)
                .suffix(" pt"),
        )
        .changed()
    {
        state.set_font_size(font_size);
    }
    if ui
        .add_enabled(state.font_size < MAX_FONT_SIZE, egui::Button::new("▲"))
        .clicked()
    {
        state.adjust_font_size(FONT_SIZE_STEP);
    }

    ui.add_space(12.0);

    ui.label("Ancho:");
    if ui
        .add_enabled(
            state.text_width_pct > MIN_TEXT_WIDTH_PCT,
            egui::Button::new("▼"),
        )
        .clicked()
    {
        state.adjust_text_width_pct(-TEXT_WIDTH_STEP);
    }
    let mut width_pct = state.text_width_pct;
    if ui
        .add(
            egui::DragValue::new(&mut width_pct)
                .range(MIN_TEXT_WIDTH_PCT..=MAX_TEXT_WIDTH_PCT)
                .speed(1.0)
                .suffix(" %"),
        )
        .changed()
    {
        state.set_text_width_pct(width_pct);
    }
    if ui
        .add_enabled(
            state.text_width_pct < MAX_TEXT_WIDTH_PCT,
            egui::Button::new("▲"),
        )
        .clicked()
    {
        state.adjust_text_width_pct(TEXT_WIDTH_STEP);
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
        .selected_text(selected_name)
        .show_ui(ui, |ui| {
            for (idx, font) in fonts.iter().enumerate() {
                ui.selectable_value(&mut state.selected_font, idx, &font.name);
            }
        });

    if ui
        .add(egui::Button::new("+").min_size(egui::vec2(28.0, 28.0)))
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
            .min_size(egui::vec2(120.0, 36.0))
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
