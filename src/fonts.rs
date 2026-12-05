use eframe::egui;
use std::{
    fs,
    path::{Path, PathBuf},
    sync::Arc,
};

#[derive(Debug, Clone)]
pub struct FontOption {
    pub name: String,
    pub family: egui::FontFamily,
}

struct FontCandidate {
    name: &'static str,
    paths: Vec<PathBuf>,
    fallback: egui::FontFamily,
}

#[cfg(target_os = "windows")]
fn system_candidates() -> Vec<FontCandidate> {
    let dir = std::env::var_os("WINDIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Windows"))
        .join("Fonts");

    vec![
        FontCandidate {
            name: "Segoe UI",
            paths: vec![dir.join("segoeui.ttf")],
            fallback: egui::FontFamily::Proportional,
        },
        FontCandidate {
            name: "Arial",
            paths: vec![dir.join("arial.ttf")],
            fallback: egui::FontFamily::Proportional,
        },
        FontCandidate {
            name: "Georgia",
            paths: vec![dir.join("georgia.ttf")],
            fallback: egui::FontFamily::Proportional,
        },
        FontCandidate {
            name: "Consolas",
            paths: vec![dir.join("consola.ttf")],
            fallback: egui::FontFamily::Monospace,
        },
    ]
}

#[cfg(target_os = "linux")]
fn system_candidates() -> Vec<FontCandidate> {
    let mut home_fonts = Vec::new();
    if let Some(home) = std::env::var_os("HOME").map(PathBuf::from) {
        home_fonts.push(home.join(".local/share/fonts"));
        home_fonts.push(home.join(".fonts"));
    }

    let with_home = |system_paths: &[&str], file: &str| -> Vec<PathBuf> {
        let mut paths: Vec<PathBuf> = system_paths.iter().map(PathBuf::from).collect();
        for dir in &home_fonts {
            paths.push(dir.join(file));
        }
        paths
    };

    vec![
        FontCandidate {
            name: "DejaVu Sans",
            paths: with_home(
                &[
                    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
                    "/usr/share/fonts/dejavu-sans-fonts/DejaVuSans.ttf",
                    "/usr/share/fonts/TTF/DejaVuSans.ttf",
                    "/usr/share/fonts/dejavu/DejaVuSans.ttf",
                ],
                "DejaVuSans.ttf",
            ),
            fallback: egui::FontFamily::Proportional,
        },
        FontCandidate {
            name: "Liberation Sans",
            paths: with_home(
                &[
                    "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
                    "/usr/share/fonts/truetype/liberation2/LiberationSans-Regular.ttf",
                    "/usr/share/fonts/liberation-sans-fonts/LiberationSans-Regular.ttf",
                    "/usr/share/fonts/liberation/LiberationSans-Regular.ttf",
                ],
                "LiberationSans-Regular.ttf",
            ),
            fallback: egui::FontFamily::Proportional,
        },
        FontCandidate {
            name: "Noto Sans",
            paths: with_home(
                &[
                    "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
                    "/usr/share/fonts/google-noto/NotoSans-Regular.ttf",
                    "/usr/share/fonts/noto/NotoSans-Regular.ttf",
                ],
                "NotoSans-Regular.ttf",
            ),
            fallback: egui::FontFamily::Proportional,
        },
        FontCandidate {
            name: "DejaVu Sans Mono",
            paths: with_home(
                &[
                    "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
                    "/usr/share/fonts/dejavu-sans-mono-fonts/DejaVuSansMono.ttf",
                    "/usr/share/fonts/TTF/DejaVuSansMono.ttf",
                    "/usr/share/fonts/dejavu/DejaVuSansMono.ttf",
                ],
                "DejaVuSansMono.ttf",
            ),
            fallback: egui::FontFamily::Monospace,
        },
    ]
}

#[cfg(target_os = "macos")]
fn system_candidates() -> Vec<FontCandidate> {
    let dir = PathBuf::from("/System/Library/Fonts/Supplemental");
    vec![
        FontCandidate {
            name: "Arial",
            paths: vec![dir.join("Arial.ttf")],
            fallback: egui::FontFamily::Proportional,
        },
        FontCandidate {
            name: "Georgia",
            paths: vec![dir.join("Georgia.ttf")],
            fallback: egui::FontFamily::Proportional,
        },
        FontCandidate {
            name: "Verdana",
            paths: vec![dir.join("Verdana.ttf")],
            fallback: egui::FontFamily::Proportional,
        },
        FontCandidate {
            name: "Courier New",
            paths: vec![dir.join("Courier New.ttf")],
            fallback: egui::FontFamily::Monospace,
        },
    ]
}

#[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
fn system_candidates() -> Vec<FontCandidate> {
    Vec::new()
}

pub fn is_supported_font_file(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("ttf") || ext.eq_ignore_ascii_case("otf"))
}

fn register_font(
    defs: &mut egui::FontDefinitions,
    options: &mut Vec<FontOption>,
    display_name: String,
    bytes: Vec<u8>,
    base_fallbacks: &[String],
) {
    let mut key = display_name.clone();
    let mut suffix = 2usize;
    while defs.font_data.contains_key(&key) {
        key = format!("{display_name} ({suffix})");
        suffix += 1;
    }

    defs.font_data
        .insert(key.clone(), Arc::new(egui::FontData::from_owned(bytes)));

    let mut chain = vec![key.clone()];
    chain.extend(base_fallbacks.iter().cloned());

    let family = egui::FontFamily::Name(Arc::from(key.as_str()));
    defs.families.insert(family.clone(), chain);
    options.push(FontOption { name: key, family });
}

/// Loads OS base fonts, persisted custom fonts, and keeps egui's built-in fonts as fallback.
pub fn setup_fonts(ctx: &egui::Context, custom_paths: &[PathBuf]) -> Vec<FontOption> {
    let mut defs = egui::FontDefinitions::default();
    let prop_fallbacks = defs
        .families
        .get(&egui::FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let mono_fallbacks = defs
        .families
        .get(&egui::FontFamily::Monospace)
        .cloned()
        .unwrap_or_default();

    let mut options = Vec::new();
    let mut first_system_prop: Option<String> = None;

    for candidate in system_candidates() {
        let Some(bytes) = candidate
            .paths
            .iter()
            .find_map(|p| fs::read(p).ok().filter(|b| !b.is_empty()))
        else {
            continue;
        };

        let base_fallbacks = match candidate.fallback {
            egui::FontFamily::Monospace => &mono_fallbacks,
            _ => &prop_fallbacks,
        };
        register_font(
            &mut defs,
            &mut options,
            candidate.name.to_string(),
            bytes,
            base_fallbacks,
        );

        if candidate.fallback == egui::FontFamily::Proportional && first_system_prop.is_none() {
            first_system_prop = options.last().map(|o| o.name.clone());
        }
    }

    if let Some(ui_font) = first_system_prop
        && let Some(prop) = defs.families.get_mut(&egui::FontFamily::Proportional)
    {
        prop.insert(0, ui_font);
    }

    for path in custom_paths {
        if !is_supported_font_file(path) {
            continue;
        }
        let Ok(bytes) = fs::read(path) else {
            continue;
        };
        if bytes.is_empty() {
            continue;
        }
        let display_name = path
            .file_stem()
            .and_then(|s| s.to_str())
            .filter(|s| !s.is_empty())
            .unwrap_or("Fuente personalizada")
            .to_string();
        register_font(&mut defs, &mut options, display_name, bytes, &prop_fallbacks);
    }

    options.push(FontOption {
        name: "Integrada (Proportional)".to_string(),
        family: egui::FontFamily::Proportional,
    });
    options.push(FontOption {
        name: "Integrada (Monospace)".to_string(),
        family: egui::FontFamily::Monospace,
    });

    ctx.set_fonts(defs);
    options
}

/// Validates, appends (unless already present), and activates a user-picked `.ttf`/`.otf` font.
pub fn add_custom_font(
    ctx: &egui::Context,
    custom_paths: &mut Vec<PathBuf>,
    path: PathBuf,
) -> Option<(Vec<FontOption>, usize)> {
    if !is_supported_font_file(&path) {
        return None;
    }
    let bytes = fs::read(&path).ok()?;
    if bytes.is_empty() {
        return None;
    }

    custom_paths.retain(|p| {
        is_supported_font_file(p) && fs::metadata(p).is_ok_and(|m| m.is_file() && m.len() > 0)
    });

    let pos = if let Some(existing) = custom_paths.iter().position(|p| p == &path) {
        existing
    } else {
        custom_paths.push(path);
        custom_paths.len() - 1
    };

    let options = setup_fonts(ctx, custom_paths);
    // Custom fonts sit immediately before the two built-in fallback entries.
    let valid_custom_count = options.len().saturating_sub(2);
    let base_count = valid_custom_count.saturating_sub(custom_paths.len());
    let selected_idx = (base_count + pos).min(options.len().saturating_sub(1));
    Some((options, selected_idx))
}
