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

        let applied_dark_mode = state.dark_mode;
        Self {
            state,
            fonts,
            applied_dark_mode,
        }
    }
}

fn apply_theme(ctx: &egui::Context, dark_mode: bool) {
    let p = crate::ui::Palette::for_mode(dark_mode);
    let r = egui::CornerRadius::same(crate::ui::RADIUS_CONTROL as u8);

    let mut visuals = if dark_mode {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };

    visuals.panel_fill = p.bg_canvas;
    visuals.window_fill = p.bg_surface;
    visuals.window_stroke = egui::Stroke::new(1.0_f32, p.border);
    visuals.window_corner_radius = egui::CornerRadius::same(crate::ui::RADIUS_OUTER as u8);
    visuals.extreme_bg_color = p.bg_surface;
    visuals.faint_bg_color = p.bg_surface_subtle;
    visuals.override_text_color = Some(p.ink);
    visuals.selection.bg_fill = p.accent.gamma_multiply(0.45);
    visuals.selection.stroke = egui::Stroke::new(1.0_f32, p.accent);

    visuals.widgets.noninteractive.bg_fill = p.bg_canvas;
    visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, p.border);
    visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0_f32, p.ink_muted);
    visuals.widgets.noninteractive.corner_radius = r;

    visuals.widgets.inactive.bg_fill = p.bg_surface;
    visuals.widgets.inactive.weak_bg_fill = p.bg_surface;
    visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, p.border);
    visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0_f32, p.ink);
    visuals.widgets.inactive.corner_radius = r;

    visuals.widgets.hovered.bg_fill = p.bg_surface_subtle;
    visuals.widgets.hovered.weak_bg_fill = p.bg_surface_subtle;
    visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0_f32, p.border_strong);
    visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.0_f32, p.ink);
    visuals.widgets.hovered.corner_radius = r;

    visuals.widgets.active.bg_fill = p.bg_surface_subtle;
    visuals.widgets.active.weak_bg_fill = p.bg_surface_subtle;
    visuals.widgets.active.bg_stroke = egui::Stroke::new(1.0_f32, p.accent);
    visuals.widgets.active.fg_stroke = egui::Stroke::new(1.0_f32, p.ink);
    visuals.widgets.active.corner_radius = r;

    visuals.widgets.open.bg_fill = p.bg_surface_subtle;
    visuals.widgets.open.weak_bg_fill = p.bg_surface_subtle;
    visuals.widgets.open.bg_stroke = egui::Stroke::new(1.0_f32, p.accent);
    visuals.widgets.open.fg_stroke = egui::Stroke::new(1.0_f32, p.ink);
    visuals.widgets.open.corner_radius = r;

    ctx.set_visuals(visuals);
    ctx.style_mut(|style| {
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.button_padding = egui::vec2(10.0, 6.0);
        style.spacing.scroll.floating = true;
        style.spacing.scroll.bar_width = 7.0;
    });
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
