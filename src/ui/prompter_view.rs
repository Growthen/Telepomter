use eframe::egui;

use crate::fonts::FontOption;
use crate::state::{Screen, TeleprompterState};
use crate::ui::build_script_layout_job;

pub fn show(ctx: &egui::Context, state: &mut TeleprompterState, fonts: &[FontOption]) {
    egui::TopBottomPanel::top("prompter_bar")
        .show_separator_line(false)
        .frame(
            egui::Frame::side_top_panel(&ctx.style()).inner_margin(egui::Margin::symmetric(20, 10)),
        )
        .show(ctx, |ui| {
            ui.columns(3, |cols| {
                cols[0].horizontal(|ui| {
                    if ui
                        .add(egui::Button::new("← Salir").min_size(egui::vec2(84.0, 32.0)))
                        .on_hover_text("Volver a configuración (Esc)")
                        .clicked()
                    {
                        state.exit_to_config();
                    }
                });

                let play_w = 104.0;
                let stop_w = 90.0;
                let gap = 8.0;
                let pad = ((cols[1].available_width() - (play_w + stop_w + gap)) * 0.5).max(0.0);
                cols[1].horizontal(|ui| {
                    ui.add_space(pad);
                    ui.spacing_mut().item_spacing.x = gap;

                    let pause_label = if state.is_playing {
                        "⏸ Pausa"
                    } else if state.scroll_offset <= 0.5 {
                        "▶ Iniciar"
                    } else {
                        "▶ Reanudar"
                    };
                    if ui
                        .add(egui::Button::new(pause_label).min_size(egui::vec2(play_w, 32.0)))
                        .on_hover_text("Atajo: Espacio")
                        .clicked()
                    {
                        state.toggle_pause();
                    }

                    if ui
                        .add(egui::Button::new("⏹ Stop").min_size(egui::vec2(stop_w, 32.0)))
                        .on_hover_text("Detener y volver al inicio")
                        .clicked()
                    {
                        state.stop();
                    }
                });

                cols[2].with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let adhd_text = if state.adhd_mode {
                        egui::RichText::new("Modo TDAH").color(egui::Color32::WHITE)
                    } else {
                        egui::RichText::new("Modo TDAH")
                    };
                    let mut adhd_btn =
                        egui::Button::new(adhd_text).min_size(egui::vec2(92.0, 32.0));
                    if state.adhd_mode {
                        adhd_btn = adhd_btn.fill(egui::Color32::from_rgb(37, 99, 235));
                    }
                    if ui
                        .add(adhd_btn)
                        .on_hover_text("Resalta la zona central con barras oscuras translúcidas")
                        .clicked()
                    {
                        state.adhd_mode = !state.adhd_mode;
                    }

                    let status = if state.is_playing {
                        "En curso"
                    } else {
                        "Pausado"
                    };
                    let status_color = if state.dark_mode {
                        egui::Color32::from_rgb(156, 163, 175)
                    } else {
                        egui::Color32::from_rgb(55, 65, 81)
                    };
                    ui.label(
                        egui::RichText::new(format!("{:.0} px/s • {status}", state.speed))
                            .color(status_color),
                    );
                });
            });
        });

    if state.screen != Screen::Prompter {
        return;
    }

    let selected_font = fonts.get(state.selected_font);

    let (bg_color, text_color) = if state.dark_mode {
        (
            egui::Color32::from_rgb(24, 27, 34),
            egui::Color32::from_rgb(243, 244, 246),
        )
    } else {
        (
            egui::Color32::from_rgb(248, 250, 252),
            egui::Color32::from_rgb(17, 24, 39),
        )
    };

    egui::CentralPanel::default()
        .frame(
            egui::Frame::central_panel(&ctx.style())
                .fill(bg_color)
                .inner_margin(egui::Margin::ZERO),
        )
        .show(ctx, |ui| {
            let viewport_h = ui.available_height();
            let avail_w = ui.available_width();
            let col_w = (avail_w * (state.text_width_pct / 100.0)).clamp(200.0, avail_w);
            let left_pad = ((avail_w - col_w) * 0.5).max(0.0);

            let output = egui::ScrollArea::vertical()
                .id_salt("prompter_scroll")
                .auto_shrink([false, false])
                .vertical_scroll_offset(state.scroll_offset)
                .show(ui, |ui| {
                    // Start the script at the vertical midpoint of the prompter viewport.
                    ui.add_space((viewport_h * 0.5).max(24.0));
                    ui.horizontal(|ui| {
                        ui.add_space(left_pad);
                        ui.vertical(|ui| {
                            ui.set_width(col_w);
                            let job = build_script_layout_job(
                                &state.script,
                                &state.style_runs,
                                state.font_size,
                                selected_font,
                                text_color,
                                col_w,
                            );
                            ui.label(job);
                        });
                    });
                    // Trailing space lets the final lines scroll through the center zone.
                    ui.add_space((viewport_h * 0.65).max(24.0));
                });

            if output.inner_rect.height() > 0.0 {
                let max_scroll = (output.content_size.y - output.inner_rect.height()).max(0.0);
                state.sync_scroll_bounds(output.state.offset.y, max_scroll);
            }

            if state.adhd_mode {
                let rect = output.inner_rect;
                let center_y = rect.center().y;
                let clear_half = (rect.height() * 0.20)
                    .max(state.font_size * 1.4)
                    .min(rect.height() * 0.35);
                let overlay =
                    egui::Color32::from_black_alpha(if state.dark_mode { 185 } else { 150 });
                let painter = ui.painter().with_clip_rect(rect);

                let top_end = (center_y - clear_half).max(rect.min.y);
                let bot_start = (center_y + clear_half).min(rect.max.y);

                painter.rect_filled(
                    egui::Rect::from_min_max(rect.min, egui::pos2(rect.max.x, top_end)),
                    0.0,
                    overlay,
                );
                painter.rect_filled(
                    egui::Rect::from_min_max(egui::pos2(rect.min.x, bot_start), rect.max),
                    0.0,
                    overlay,
                );
            }
        });
}
