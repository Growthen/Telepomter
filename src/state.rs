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

pub const DEFAULT_HIGHLIGHT_COLOR: [u8; 3] = [253, 224, 71];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Config,
    Prompter,
}

/// A non-overlapping styled character range `[start, end)` in Unicode scalar (`char`) indices.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StyleRun {
    pub start: usize,
    pub end: usize,
    pub bold: bool,
    pub highlight: Option<[u8; 3]>,
}

#[derive(Debug, Clone)]
pub struct TeleprompterState {
    pub screen: Screen,
    pub script: String,
    pub style_runs: Vec<StyleRun>,
    pub highlight_color: [u8; 3],
    pub last_selection: Option<(usize, usize)>,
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
            style_runs: Vec::new(),
            highlight_color: DEFAULT_HIGHLIGHT_COLOR,
            last_selection: None,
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

    fn script_char_len(&self) -> usize {
        self.script.chars().count()
    }

    fn clamp_range(&self, start: usize, end: usize) -> Option<(usize, usize)> {
        let len = self.script_char_len();
        let lo = start.min(end).min(len);
        let hi = start.max(end).min(len);
        (lo < hi).then_some((lo, hi))
    }

    pub fn is_range_bold(&self, start: usize, end: usize) -> bool {
        let Some((lo, hi)) = self.clamp_range(start, end) else {
            return false;
        };
        self.range_fully_matches(lo, hi, |run| run.bold)
    }

    pub fn is_range_highlighted_with(&self, start: usize, end: usize, color: [u8; 3]) -> bool {
        let Some((lo, hi)) = self.clamp_range(start, end) else {
            return false;
        };
        self.range_fully_matches(lo, hi, |run| run.highlight == Some(color))
    }

    fn range_fully_matches(&self, lo: usize, hi: usize, pred: impl Fn(&StyleRun) -> bool) -> bool {
        let mut cursor = lo;
        for run in &self.style_runs {
            if run.end <= cursor {
                continue;
            }
            if run.start > cursor {
                return false;
            }
            if !pred(run) {
                return false;
            }
            cursor = run.end.min(hi);
            if cursor >= hi {
                return true;
            }
        }
        cursor >= hi
    }

    pub fn toggle_bold(&mut self, start: usize, end: usize) {
        let Some((lo, hi)) = self.clamp_range(start, end) else {
            return;
        };
        let target = !self.is_range_bold(lo, hi);
        self.apply_to_range(lo, hi, |bold, _| *bold = target);
    }

    pub fn set_highlight(&mut self, start: usize, end: usize, color: [u8; 3]) {
        let Some((lo, hi)) = self.clamp_range(start, end) else {
            return;
        };
        self.apply_to_range(lo, hi, |_, hl| *hl = Some(color));
    }

    pub fn toggle_highlight(&mut self, start: usize, end: usize, color: [u8; 3]) {
        let Some((lo, hi)) = self.clamp_range(start, end) else {
            return;
        };
        let target = if self.is_range_highlighted_with(lo, hi, color) {
            None
        } else {
            Some(color)
        };
        self.apply_to_range(lo, hi, |_, hl| *hl = target);
    }

    pub fn clear_formatting(&mut self, range: Option<(usize, usize)>) {
        match range {
            Some((start, end)) => {
                if let Some((lo, hi)) = self.clamp_range(start, end) {
                    self.apply_to_range(lo, hi, |bold, hl| {
                        *bold = false;
                        *hl = None;
                    });
                }
            }
            None => self.style_runs.clear(),
        }
    }

    fn apply_to_range(
        &mut self,
        lo: usize,
        hi: usize,
        mut f: impl FnMut(&mut bool, &mut Option<[u8; 3]>),
    ) {
        let mut out = Vec::with_capacity(self.style_runs.len() + 3);
        let mut cursor = lo;

        for run in self.style_runs.drain(..) {
            if run.end <= lo || run.start >= hi {
                out.push(run);
                continue;
            }
            if run.start < lo {
                out.push(StyleRun {
                    start: run.start,
                    end: lo,
                    ..run
                });
            }
            let overlap_start = run.start.max(lo);
            let overlap_end = run.end.min(hi);
            if cursor < overlap_start {
                let (mut bold, mut hl) = (false, None);
                f(&mut bold, &mut hl);
                out.push(StyleRun {
                    start: cursor,
                    end: overlap_start,
                    bold,
                    highlight: hl,
                });
            }
            let (mut bold, mut hl) = (run.bold, run.highlight);
            f(&mut bold, &mut hl);
            out.push(StyleRun {
                start: overlap_start,
                end: overlap_end,
                bold,
                highlight: hl,
            });
            cursor = overlap_end;

            if run.end > hi {
                out.push(StyleRun {
                    start: hi,
                    end: run.end,
                    ..run
                });
            }
        }

        if cursor < hi {
            let (mut bold, mut hl) = (false, None);
            f(&mut bold, &mut hl);
            out.push(StyleRun {
                start: cursor,
                end: hi,
                bold,
                highlight: hl,
            });
        }

        self.style_runs = out;
        self.normalize_style_runs();
    }

    fn normalize_style_runs(&mut self) {
        let max_len = self.script_char_len();
        self.style_runs.sort_by_key(|r| r.start);

        let mut merged: Vec<StyleRun> = Vec::with_capacity(self.style_runs.len());
        for mut run in self.style_runs.drain(..) {
            run.start = run.start.min(max_len);
            run.end = run.end.min(max_len);
            if run.start >= run.end || (!run.bold && run.highlight.is_none()) {
                continue;
            }
            if let Some(last) = merged.last_mut()
                && last.end == run.start
                && last.bold == run.bold
                && last.highlight == run.highlight
            {
                last.end = run.end;
                continue;
            }
            merged.push(run);
        }
        self.style_runs = merged;
    }

    /// Shifts and trims style runs after `self.script` is edited, using a char-level prefix/suffix diff.
    pub fn sync_styles_after_edit(&mut self, old_script: &str) {
        if self.style_runs.is_empty() || old_script == self.script {
            return;
        }
        let old_chars: Vec<char> = old_script.chars().collect();
        let new_chars: Vec<char> = self.script.chars().collect();

        let prefix = old_chars
            .iter()
            .zip(new_chars.iter())
            .take_while(|(a, b)| a == b)
            .count();

        let max_suffix = (old_chars.len() - prefix).min(new_chars.len() - prefix);
        let suffix = (0..max_suffix)
            .take_while(|&i| {
                old_chars[old_chars.len() - 1 - i] == new_chars[new_chars.len() - 1 - i]
            })
            .count();

        let old_end = old_chars.len() - suffix;
        let new_end = new_chars.len() - suffix;
        let delta = new_end as isize - old_end as isize;
        let pure_insert = old_end == prefix && new_end > prefix;

        for run in &mut self.style_runs {
            if run.end <= prefix {
                continue;
            }
            if run.start >= old_end {
                run.start = (run.start as isize + delta).max(0) as usize;
                run.end = (run.end as isize + delta).max(0) as usize;
            } else if pure_insert && run.start <= prefix && run.end > prefix {
                // Typing inside an existing styled word extends its style.
                run.end = (run.end as isize + delta).max(0) as usize;
            } else {
                let mapped_start = if run.start <= prefix {
                    run.start
                } else if run.start >= old_end {
                    (run.start as isize + delta).max(0) as usize
                } else {
                    new_end
                };
                let mapped_end = if run.end <= prefix {
                    run.end
                } else if run.end >= old_end {
                    (run.end as isize + delta).max(0) as usize
                } else {
                    prefix
                };
                run.start = mapped_start;
                run.end = mapped_end;
            }
        }

        self.normalize_style_runs();
    }

    pub fn serialize_style_runs(&self) -> String {
        self.style_runs
            .iter()
            .map(|r| {
                let b = u8::from(r.bold);
                match r.highlight {
                    Some([cr, cg, cb]) => format!("{},{},{b},{cr:02X}{cg:02X}{cb:02X}", r.start, r.end),
                    None => format!("{},{},{b},-", r.start, r.end),
                }
            })
            .collect::<Vec<_>>()
            .join(";")
    }

    pub fn load_style_runs(&mut self, raw: &str) {
        self.style_runs.clear();
        for entry in raw.split(';').filter(|s| !s.is_empty()) {
            let parts: Vec<&str> = entry.split(',').collect();
            if parts.len() != 4 {
                continue;
            }
            let (Ok(start), Ok(end)) = (parts[0].parse::<usize>(), parts[1].parse::<usize>()) else {
                continue;
            };
            let bold = parts[2] == "1";
            let highlight = if parts[3] == "-" {
                None
            } else if parts[3].len() == 6 {
                let r = u8::from_str_radix(&parts[3][0..2], 16).ok();
                let g = u8::from_str_radix(&parts[3][2..4], 16).ok();
                let b = u8::from_str_radix(&parts[3][4..6], 16).ok();
                match (r, g, b) {
                    (Some(r), Some(g), Some(b)) => Some([r, g, b]),
                    _ => None,
                }
            } else {
                None
            };
            self.style_runs.push(StyleRun {
                start,
                end,
                bold,
                highlight,
            });
        }
        self.normalize_style_runs();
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

    #[test]
    fn toggles_bold_and_highlight_with_overlaps() {
        let mut state = TeleprompterState {
            script: "Hola camión rápido".to_string(),
            ..Default::default()
        };
        let yellow = [253, 224, 71];

        // Bold "camión" (chars 5..11)
        state.toggle_bold(5, 11);
        assert!(state.is_range_bold(5, 11));
        assert!(!state.is_range_bold(0, 11));

        // Highlight "camión rápido" (chars 5..18)
        state.toggle_highlight(5, 18, yellow);
        assert!(state.is_range_highlighted_with(5, 18, yellow));
        assert_eq!(state.style_runs.len(), 2);
        assert_eq!(
            state.style_runs[0],
            StyleRun {
                start: 5,
                end: 11,
                bold: true,
                highlight: Some(yellow)
            }
        );
        assert_eq!(
            state.style_runs[1],
            StyleRun {
                start: 11,
                end: 18,
                bold: false,
                highlight: Some(yellow)
            }
        );

        // Toggle bold off on "camión" keeps highlight merged across 5..18
        state.toggle_bold(5, 11);
        assert!(!state.is_range_bold(5, 11));
        assert_eq!(state.style_runs.len(), 1);
        assert_eq!(
            state.style_runs[0],
            StyleRun {
                start: 5,
                end: 18,
                bold: false,
                highlight: Some(yellow)
            }
        );

        // Toggle same highlight color off clears everything
        state.toggle_highlight(5, 18, yellow);
        assert!(state.style_runs.is_empty());
    }

    #[test]
    fn shifts_styles_on_text_edits_and_roundtrips_serialization() {
        let mut state = TeleprompterState {
            script: "Hola mundo".to_string(),
            ..Default::default()
        };
        let cyan = [125, 211, 252];
        state.toggle_bold(5, 10); // "mundo"
        state.toggle_highlight(5, 10, cyan);

        // Insert prefix "¡" + "Muy " (5 chars) before "Hola"
        let old = state.script.clone();
        state.script = "¡Muy Hola mundo".to_string();
        state.sync_styles_after_edit(&old);
        assert_eq!(state.style_runs[0].start, 10);
        assert_eq!(state.style_runs[0].end, 15);

        // Type inside "mundo" -> "mundos" expands run
        let old = state.script.clone();
        state.script = "¡Muy Hola mundos".to_string();
        state.sync_styles_after_edit(&old);
        // Appending right at end of string (prefix=15, old_end=15) does not over-extend past run;
        // inserting in the middle ("muXndos") does expand the run.
        let old2 = state.script.clone();
        state.script = "¡Muy Hola muXndos".to_string();
        state.sync_styles_after_edit(&old2);
        assert_eq!(state.style_runs[0].start, 10);
        assert_eq!(state.style_runs[0].end, 16);

        // Serialization roundtrip
        let serialized = state.serialize_style_runs();
        let expected = state.style_runs.clone();
        state.clear_formatting(None);
        assert!(state.style_runs.is_empty());
        state.load_style_runs(&serialized);
        assert_eq!(state.style_runs, expected);
    }
}
