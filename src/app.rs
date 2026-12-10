use std::path::PathBuf;

use eframe::egui;

use crate::fonts::{FontOption, add_custom_font, setup_fonts};
use crate::state::{Screen, TeleprompterState};

pub struct TeleprompterApp {
    state: TeleprompterState,
    fonts: Vec<FontOption>,
    applied_dark_mode: bool,
}

impl TeleprompterApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut state = TeleprompterState::default();

        if let Some(storage) = cc.storage
            && let Some(raw_fonts) = storage.get_string("custom_fonts")
        {
            state.custom_font_paths = raw_fonts
                .lines()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(PathBuf::from)
                .collect();
        }

        let fonts = setup_fonts(&cc.egui_ctx, &state.custom_font_paths);

        if let Some(storage) = cc.storage {
            if let Some(script) = storage.get_string("script") {
                state.script = script;
            }
            if let Some(speed) = storage.get_string("speed").and_then(|s| s.parse().ok()) {
                state.set_speed(speed);
            }
            if let Some(size) = storage.get_string("font_size").and_then(|s| s.parse().ok()) {
                state.set_font_size(size);
            }
            if let Some(idx) = storage
                .get_string("selected_font")
                .and_then(|s| s.parse::<usize>().ok())
                && !fonts.is_empty()
            {
                state.selected_font = idx.min(fonts.len() - 1);
            }
            if let Some(dark) = storage.get_string("dark_mode").and_then(|s| s.parse().ok()) {
                state.dark_mode = dark;
            }
            if let Some(adhd) = storage.get_string("adhd_mode").and_then(|s| s.parse().ok()) {
                state.adhd_mode = adhd;
            }
            if let Some(width) = storage.get_string("text_width_pct").and_then(|s| s.parse().ok()) {
                state.set_text_width_pct(width);
            }
            if let Some(runs) = storage.get_string("style_runs") {
                state.load_style_runs(&runs);
            }
            if let Some(hex) = storage.get_string("highlight_color")
                && hex.len() == 6
                && let (Ok(r), Ok(g), Ok(b)) = (
                    u8::from_str_radix(&hex[0..2], 16),
                    u8::from_str_radix(&hex[2..4], 16),
                    u8::from_str_radix(&hex[4..6], 16),
                )
            {
                state.highlight_color = [r, g, b];
            }
        }

        apply_theme(&cc.egui_ctx, state.dark_mode);
        cc.egui_ctx.style_mut(|style| {
            style.spacing.item_spacing = egui::vec2(8.0, 8.0);
            style.spacing.button_padding = egui::vec2(10.0, 6.0);
        });

        let applied_dark_mode = state.dark_mode;
        Self {
            state,
            fonts,
            applied_dark_mode,
        }
    }
}

fn apply_theme(ctx: &egui::Context, dark_mode: bool) {
    let mut visuals = if dark_mode {
        let mut v = egui::Visuals::dark();
        v.panel_fill = egui::Color32::from_rgb(18, 20, 26);
        v.window_fill = egui::Color32::from_rgb(18, 20, 26);
        v.extreme_bg_color = egui::Color32::from_rgb(12, 14, 18);
        v
    } else {
        let mut v = egui::Visuals::light();
        v.panel_fill = egui::Color32::from_rgb(244, 246, 250);
        v.window_fill = egui::Color32::from_rgb(244, 246, 250);
        v.extreme_bg_color = egui::Color32::WHITE;
        v
    };
    visuals.selection.bg_fill = egui::Color32::from_rgb(37, 99, 235);
    ctx.set_visuals(visuals);
}

impl eframe::App for TeleprompterApp {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        storage.set_string("script", self.state.script.clone());
        storage.set_string("speed", self.state.speed.to_string());
        storage.set_string("font_size", self.state.font_size.to_string());
        storage.set_string("selected_font", self.state.selected_font.to_string());
        storage.set_string("dark_mode", self.state.dark_mode.to_string());
        storage.set_string("adhd_mode", self.state.adhd_mode.to_string());
        storage.set_string("text_width_pct", self.state.text_width_pct.to_string());
        storage.set_string("style_runs", self.state.serialize_style_runs());
        let [hr, hg, hb] = self.state.highlight_color;
        storage.set_string("highlight_color", format!("{hr:02X}{hg:02X}{hb:02X}"));
        let custom_fonts = self
            .state
            .custom_font_paths
            .iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join("\n");
        storage.set_string("custom_fonts", custom_fonts);
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.state.dark_mode != self.applied_dark_mode {
            apply_theme(ctx, self.state.dark_mode);
            self.applied_dark_mode = self.state.dark_mode;
        }

        if self.state.screen == Screen::Prompter {
            if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
                self.state.exit_to_config();
            } else if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Space)) {
                self.state.toggle_pause();
            }

            if self.state.is_playing {
                let dt = ctx.input(|i| i.stable_dt);
                self.state.advance_scroll(dt);
            }
        }

        match self.state.screen {
            Screen::Config => {
                let dropped = ctx.input(|i| i.raw.dropped_files.clone());
                for file in dropped {
                    if let Some(path) = file.path
                        && let Some((fonts, idx)) =
                            add_custom_font(ctx, &mut self.state.custom_font_paths, path)
                    {
                        self.fonts = fonts;
                        self.state.selected_font = idx;
                    }
                }

                if let Some(path) = crate::ui::config_view::show(ctx, &mut self.state, &self.fonts)
                    && let Some((fonts, idx)) =
                        add_custom_font(ctx, &mut self.state.custom_font_paths, path)
                {
                    self.fonts = fonts;
                    self.state.selected_font = idx;
                }
            }
            Screen::Prompter => crate::ui::prompter_view::show(ctx, &mut self.state, &self.fonts),
        }

        if self.state.screen == Screen::Prompter && self.state.is_playing {
            ctx.request_repaint();
        }
    }
}
