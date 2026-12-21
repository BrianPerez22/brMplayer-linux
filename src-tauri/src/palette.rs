use serde::Serialize;
use serde_json::Value;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize)]
pub struct SystemPalette {
    pub primary: String,
    pub secondary: Option<String>,
}

fn normalize_hex(raw: &str) -> Option<String> {
    let trimmed = raw.trim().trim_start_matches('#');
    if trimmed.len() == 6 && trimmed.chars().all(|c| c.is_ascii_hexdigit()) {
        Some(format!("#{trimmed}"))
    } else {
        None
    }
}

fn extract_from_json(val: &Value) -> Option<SystemPalette> {
    // Formato Caelestia Shell: { "colours": { "primary": "...", "secondary": "..." } }
    for section in ["colours", "colors"] {
        if let Some(obj) = val.get(section).and_then(Value::as_object) {
            let primary = obj
                .get("primary")
                .or_else(|| obj.get("m3primary"))
                .or_else(|| obj.get("color1"))
                .and_then(Value::as_str)
                .and_then(normalize_hex);
            if let Some(p) = primary {
                let sec = obj
                    .get("secondary")
                    .or_else(|| obj.get("tertiary"))
                    .or_else(|| obj.get("m3secondary"))
                    .or_else(|| obj.get("color4"))
                    .and_then(Value::as_str)
                    .and_then(normalize_hex);
                return Some(SystemPalette {
                    primary: p,
                    secondary: sec,
                });
            }
        }
    }
    None
}

/// Lee paleta dinámica desde Caelestia Shell, matugen o pywal si existe en Arch Linux.
pub fn read_system_palette() -> Option<SystemPalette> {
    let home = dirs::home_dir()?;
    let candidates: Vec<PathBuf> = vec![
        home.join(".local/state/caelestia/scheme.json"),
        home.join(".cache/caelestia/scheme.json"),
        home.join(".config/matugen/colors.json"),
        home.join(".cache/wal/colors.json"),
    ];

    for path in candidates {
        let Ok(raw) = fs::read_to_string(&path) else {
            continue;
        };
        let Ok(val) = serde_json::from_str::<Value>(&raw) else {
            continue;
        };
        if let Some(pal) = extract_from_json(&val) {
            return Some(pal);
        }
    }
    None
}
