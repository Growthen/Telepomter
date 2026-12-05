use std::path::PathBuf;

pub const MIN_SPEED: f32 = 10.0;
pub const MAX_SPEED: f32 = 500.0;
pub const DEFAULT_SPEED: f32 = 60.0;
pub const SPEED_STEP: f32 = 10.0;

pub const MIN_FONT_SIZE: f32 = 16.0;
pub const MAX_FONT_SIZE: f32 = 120.0;
pub const DEFAULT_FONT_SIZE: f32 = 42.0;
pub const FONT_SIZE_STEP: f32 = 2.0;

pub const MIN_TEXT_WIDTH_PCT: f32 = 30.0;
pub const MAX_TEXT_WIDTH_PCT: f32 = 100.0;
pub const DEFAULT_TEXT_WIDTH_PCT: f32 = 80.0;
pub const TEXT_WIDTH_STEP: f32 = 5.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Config,
    Prompter,
}

#[derive(Debug, Clone)]
pub struct TeleprompterState {
    pub screen: Screen,
    pub script: String,
    pub speed: f32,
    pub font_size: f32,
    pub selected_font: usize,
    pub custom_font_paths: Vec<PathBuf>,
    pub text_width_pct: f32,
    pub scroll_offset: f32,
    pub is_playing: bool,
    pub dark_mode: bool,
    pub adhd_mode: bool,
}

impl Default for TeleprompterState {
    fn default() -> Self {
        Self {
            screen: Screen::Config,
            script: String::new(),
            speed: DEFAULT_SPEED,
            font_size: DEFAULT_FONT_SIZE,
            selected_font: 0,
            custom_font_paths: Vec::new(),
            text_width_pct: DEFAULT_TEXT_WIDTH_PCT,
            scroll_offset: 0.0,
            is_playing: false,
            dark_mode: true,
            adhd_mode: false,
        }
    }
}

impl TeleprompterState {
    pub fn can_start(&self) -> bool {
        !self.script.trim().is_empty()
    }

    pub fn start_prompter(&mut self) -> bool {
        if !self.can_start() {
            return false;
        }
        self.scroll_offset = 0.0;
        self.is_playing = false;
        self.screen = Screen::Prompter;
        true
    }

    pub fn exit_to_config(&mut self) {
        self.is_playing = false;
        self.screen = Screen::Config;
    }

    pub fn set_speed(&mut self, speed: f32) {
        if speed.is_finite() {
            self.speed = speed.clamp(MIN_SPEED, MAX_SPEED);
        }
    }

    pub fn adjust_speed(&mut self, delta: f32) {
        self.set_speed(self.speed + delta);
    }

    pub fn set_font_size(&mut self, size: f32) {
        if size.is_finite() {
            self.font_size = size.clamp(MIN_FONT_SIZE, MAX_FONT_SIZE);
        }
    }

    pub fn adjust_font_size(&mut self, delta: f32) {
        self.set_font_size(self.font_size + delta);
    }

    pub fn set_text_width_pct(&mut self, pct: f32) {
        if pct.is_finite() {
            self.text_width_pct = pct.clamp(MIN_TEXT_WIDTH_PCT, MAX_TEXT_WIDTH_PCT);
        }
    }

    pub fn adjust_text_width_pct(&mut self, delta: f32) {
        self.set_text_width_pct(self.text_width_pct + delta);
    }

    pub fn toggle_pause(&mut self) {
        self.is_playing = !self.is_playing;
    }

    pub fn stop(&mut self) {
        self.is_playing = false;
        self.scroll_offset = 0.0;
    }

    pub fn advance_scroll(&mut self, dt: f32) {
        if self.screen == Screen::Prompter && self.is_playing && dt.is_finite() && dt > 0.0 {
            self.scroll_offset += self.speed * dt;
        }
    }

    /// Syncs local offset with the UI scroll container and pauses at the end to avoid idle repaints.
    pub fn sync_scroll_bounds(&mut self, actual_offset: f32, max_scroll: f32) {
        self.scroll_offset = actual_offset.max(0.0);
        if self.is_playing && max_scroll > 0.0 && actual_offset >= max_scroll - 0.5 {
            self.is_playing = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn screen_transitions_between_config_and_prompter() {
        let mut state = TeleprompterState::default();
        assert_eq!(state.screen, Screen::Config);

        // Empty or whitespace-only script must block entering prompter.
        assert!(!state.start_prompter());
        assert_eq!(state.screen, Screen::Config);
        state.script = "   \n\t  ".to_string();
        assert!(!state.start_prompter());
        assert_eq!(state.screen, Screen::Config);

        state.script = "Hola mundo".to_string();
        state.scroll_offset = 120.0;
        assert!(state.start_prompter());
        assert_eq!(state.screen, Screen::Prompter);
        assert!(!state.is_playing);
        assert!((state.scroll_offset - 0.0).abs() < f32::EPSILON);

        state.exit_to_config();
        assert_eq!(state.screen, Screen::Config);
        assert!(!state.is_playing);
    }

    #[test]
    fn clamps_speed_and_font_size_within_bounds() {
        let mut state = TeleprompterState::default();

        state.set_speed(0.0);
        assert!((state.speed - MIN_SPEED).abs() < f32::EPSILON);
        state.adjust_speed(-50.0);
        assert!((state.speed - MIN_SPEED).abs() < f32::EPSILON);

        state.set_speed(150.0);
        assert!((state.speed - 150.0).abs() < f32::EPSILON);
        state.adjust_speed(1000.0);
        assert!((state.speed - MAX_SPEED).abs() < f32::EPSILON);
        state.set_speed(999.0);
        assert!((state.speed - MAX_SPEED).abs() < f32::EPSILON);

        state.set_font_size(4.0);
        assert!((state.font_size - MIN_FONT_SIZE).abs() < f32::EPSILON);
        state.adjust_font_size(-20.0);
        assert!((state.font_size - MIN_FONT_SIZE).abs() < f32::EPSILON);

        state.set_font_size(48.0);
        assert!((state.font_size - 48.0).abs() < f32::EPSILON);
        state.adjust_font_size(200.0);
        assert!((state.font_size - MAX_FONT_SIZE).abs() < f32::EPSILON);
        state.set_font_size(300.0);
        assert!((state.font_size - MAX_FONT_SIZE).abs() < f32::EPSILON);

        state.set_text_width_pct(10.0);
        assert!((state.text_width_pct - MIN_TEXT_WIDTH_PCT).abs() < f32::EPSILON);
        state.adjust_text_width_pct(25.0);
        assert!((state.text_width_pct - 55.0).abs() < f32::EPSILON);
        state.adjust_text_width_pct(100.0);
        assert!((state.text_width_pct - MAX_TEXT_WIDTH_PCT).abs() < f32::EPSILON);
    }

    #[test]
    fn advances_scroll_with_dt_only_when_playing() {
        let mut state = TeleprompterState {
            script: "Texto de prueba".to_string(),
            speed: 100.0,
            ..Default::default()
        };

        // Config screen must never advance scroll.
        state.is_playing = true;
        state.advance_scroll(0.5);
        assert!((state.scroll_offset - 0.0).abs() < f32::EPSILON);

        assert!(state.start_prompter());
        assert!(!state.is_playing);
        state.advance_scroll(0.25);
        assert!((state.scroll_offset - 0.0).abs() < f32::EPSILON);

        state.toggle_pause();
        assert!(state.is_playing);
        state.advance_scroll(0.25);
        assert!((state.scroll_offset - 25.0).abs() < f32::EPSILON);

        state.toggle_pause();
        assert!(!state.is_playing);
        state.advance_scroll(1.0);
        assert!((state.scroll_offset - 25.0).abs() < f32::EPSILON);

        state.toggle_pause();
        assert!(state.is_playing);
        state.advance_scroll(0.5);
        assert!((state.scroll_offset - 75.0).abs() < f32::EPSILON);
    }

    #[test]
    fn stop_pauses_and_resets_scroll_offset() {
        let mut state = TeleprompterState {
            script: "Guion largo".to_string(),
            speed: 80.0,
            ..Default::default()
        };
        assert!(state.start_prompter());
        state.toggle_pause();
        state.advance_scroll(1.5);
        assert!(state.scroll_offset > 0.0);

        state.stop();
        assert!(!state.is_playing);
        assert!((state.scroll_offset - 0.0).abs() < f32::EPSILON);

        state.advance_scroll(1.0);
        assert!((state.scroll_offset - 0.0).abs() < f32::EPSILON);
    }
}
