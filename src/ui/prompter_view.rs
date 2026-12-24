use eframe::egui;

use crate::fonts::FontOption;
use crate::state::{Screen, TeleprompterState};
use crate::ui::{ButtonStyle, Icon, Palette, build_script_layout_job, toolbar_button};

pub fn show(ctx: &egui::Context, state: &mut TeleprompterState, fonts: &[FontOption]) {
    let p = Palette::for_mode(state.dark_mode);
    let progress_id = egui::Id::new("prompter_progress_ratio");
    let progress = ctx.data(|d| d.get_temp::<f32>(progress_id).unwrap_or(0.0));

    let bar_resp = egui::TopBottomPanel::top("prompter_bar")
        .show_separator_line(false)
        .frame(
            egui::Frame::side_top_panel(&ctx.style())
                .fill(p.bg_canvas)
                .inner_margin(egui::Margin::symmetric(20, 10)),
        )
        .show(ctx, |ui| {
            ui.columns(3, |cols| {
                cols[0].horizontal(|ui| {
                    if toolbar_button(
                        ui,
                        &p,
                        egui::vec2(80.0, 32.0),
                        Some(Icon::ChevronLeft),
                        Some("Salir"),
                        ButtonStyle::Secondary,
                    )
                    .on_hover_text("Volver a configuración (Esc)")
                    .clicked()
                    {
                        state.exit_to_config();
                    }
                });

                let play_w = 108.0;
                let stop_w = 84.0;
                let gap = 8.0;
                let pad = ((cols[1].available_width() - (play_w + stop_w + gap)) * 0.5).max(0.0);
                cols[1].horizontal(|ui| {
                    ui.add_space(pad);
                    ui.spacing_mut().item_spacing.x = gap;

                    let (pause_icon, pause_label) = if state.is_playing {
                        (Icon::Pause, "Pausa")
                    } else if state.scroll_offset <= 0.5 {
                        (Icon::Play, "Iniciar")
                    } else {
                        (Icon::Play, "Reanudar")
                    };
                    if toolbar_button(
                        ui,
                        &p,
                        egui::vec2(play_w, 32.0),
                        Some(pause_icon),
                        Some(pause_label),
                        if state.is_playing {
                            ButtonStyle::Secondary
                        } else {
                            ButtonStyle::Primary
                        },
                    )
                    .on_hover_text("Atajo: Espacio")
                    .clicked()
                    {
                        state.toggle_pause();
                    }

                    if toolbar_button(
                        ui,
                        &p,
                        egui::vec2(stop_w, 32.0),
                        Some(Icon::Stop),
                        Some("Stop"),
                        ButtonStyle::Secondary,
                    )
                    .on_hover_text("Detener y volver al inicio")
                    .clicked()
                    {
                        state.stop();
                    }
                });

                cols[2].with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if toolbar_button(
                        ui,
                        &p,
                        egui::vec2(82.0, 32.0),
                        Some(Icon::FocusBands),
                        Some("TDAH"),
                        if state.adhd_mode {
                            ButtonStyle::Active
                        } else {
                            ButtonStyle::Secondary
                        },
                    )
                    .on_hover_text("Modo TDAH: barras translúcidas de enfoque arriba y abajo")
                    .clicked()
                    {
                        state.adhd_mode = !state.adhd_mode;
                    }

                    let status = if state.is_playing {
                        "En curso"
                    } else {
                        "Pausado"
                    };
                    ui.label(
                        egui::RichText::new(format!("{:.0} px/s • {status}", state.speed))
                            .size(12.5)
                            .color(p.ink_muted),
                    );
                });
            });
        });

    // Razor-thin reading progress indicator directly along the bottom edge of the transport bar.
    let bar_rect = bar_resp.response.rect;
    let track = egui::Rect::from_min_max(
        egui::pos2(bar_rect.min.x, bar_rect.max.y - 2.0),
        bar_rect.max,
    );
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("prompter_progress_bar"),
    ));
    painter.rect_filled(track, 0.0, p.border);
    if progress > 0.0 {
        let fill_w = track.width() * progress.clamp(0.0, 1.0);
        painter.rect_filled(
            egui::Rect::from_min_max(track.min, egui::pos2(track.min.x + fill_w, track.max.y)),
            0.0,
            p.accent,
        );
    }

    if state.screen != Screen::Prompter {
        return;
    }

    let selected_font = fonts.get(state.selected_font);

    egui::CentralPanel::default()
        .frame(
            egui::Frame::central_panel(&ctx.style())
                .fill(p.bg_prompter)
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
                                p.ink,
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
                let ratio = if max_scroll > 0.0 {
                    (output.state.offset.y / max_scroll).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                ctx.data_mut(|d| d.insert_temp(progress_id, ratio));
            }

            if state.adhd_mode {
                let rect = output.inner_rect;
                let center_y = rect.center().y;
                let clear_half = (rect.height() * 0.20)
                    .max(state.font_size * 1.4)
                    .min(rect.height() * 0.35);
                let overlay =
                    egui::Color32::from_black_alpha(if state.dark_mode { 188 } else { 148 });
                let edge = if state.dark_mode {
                    egui::Color32::from_white_alpha(28)
                } else {
                    egui::Color32::from_black_alpha(36)
                };
                let fg = ui.painter().with_clip_rect(rect);

                let top_end = (center_y - clear_half).max(rect.min.y);
                let bot_start = (center_y + clear_half).min(rect.max.y);

                fg.rect_filled(
                    egui::Rect::from_min_max(rect.min, egui::pos2(rect.max.x, top_end)),
                    0.0,
                    overlay,
                );
                fg.rect_filled(
                    egui::Rect::from_min_max(egui::pos2(rect.min.x, bot_start), rect.max),
                    0.0,
                    overlay,
                );
                fg.line_segment(
                    [egui::pos2(rect.min.x, top_end), egui::pos2(rect.max.x, top_end)],
                    egui::Stroke::new(1.0_f32, edge),
                );
                fg.line_segment(
                    [egui::pos2(rect.min.x, bot_start), egui::pos2(rect.max.x, bot_start)],
                    egui::Stroke::new(1.0_f32, edge),
                );
            }
        });
}
