//! Live palette bridge to Warm Moon (Crabshell).
//!
//! Warm Moon stores its eleven-colour shell palette in
//! `$XDG_STATE_HOME/warm-moon/state.json` (normally
//! `~/.local/state/warm-moon/state.json`) under
//! `warm-moon preferences.palette`. The "Warm Moon" theme maps those roles onto
//! Cajonera's semantic tokens and polls the state file so palette changes made
//! in Warm Moon Settings reach Cajonera without a restart.

use std::path::PathBuf;
use std::sync::{OnceLock, RwLock};

use serde_json::Value;

use crate::theme::{Color, Palette};

/// The eleven editable Warm Moon palette roles, using Rosé Pine Moon defaults.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WarmMoonColors {
    pub base: Color,
    pub panel: Color,
    pub border: Color,
    pub text: Color,
    pub muted: Color,
    pub accent: Color,
    pub secondary: Color,
    pub highlight: Color,
    pub danger: Color,
    pub info: Color,
    pub active: Color,
}

impl Default for WarmMoonColors {
    fn default() -> Self {
        Self {
            base: Color::from_hex("#232136"),
            panel: Color::from_hex("#2a273f"),
            border: Color::from_hex("#56526e"),
            text: Color::from_hex("#e0def4"),
            muted: Color::from_hex("#908caa"),
            accent: Color::from_hex("#c4a7e7"),
            secondary: Color::from_hex("#3e8fb0"),
            highlight: Color::from_hex("#f6c177"),
            danger: Color::from_hex("#eb6f92"),
            info: Color::from_hex("#9ccfd8"),
            active: Color::from_hex("#ea9a97"),
        }
    }
}

impl WarmMoonColors {
    fn from_json(value: &Value) -> Self {
        let default = Self::default();
        let palette = value
            .get("warm-moon preferences")
            .and_then(|prefs| prefs.get("palette"));
        let field = |name: &str, fallback: Color| -> Color {
            palette
                .and_then(|table| table.get(name))
                .and_then(Value::as_str)
                .and_then(Color::parse_hex)
                .map(|color| Color { a: 255, ..color })
                .unwrap_or(fallback)
        };
        Self {
            base: field("base", default.base),
            panel: field("panel", default.panel),
            border: field("border", default.border),
            text: field("text", default.text),
            muted: field("muted", default.muted),
            accent: field("accent", default.accent),
            secondary: field("secondary", default.secondary),
            highlight: field("highlight", default.highlight),
            danger: field("danger", default.danger),
            info: field("info", default.info),
            active: field("active", default.active),
        }
    }

    /// Map the Warm Moon roles onto Cajonera's semantic palette, keeping Warm
    /// Moon's blending helpers so the result reads as the same shell theme.
    pub fn to_palette(self) -> Palette {
        let overlay = self.panel.mix(self.border, 0.42);
        let hover = self.panel.mix(self.border, 0.30);
        let active_surface = self.panel.mix(self.border, 0.40);
        let black = Color::from_hex("#000000");
        let success = self.secondary;
        Palette {
            bg: self.base,
            surface: self.panel,
            surface_hover: hover,
            surface_active: active_surface,
            surface_overlay: overlay,
            surface_inset: self.base.mix(black, 0.20),
            border_subtle: self.border.mix(self.base, 0.35),
            border: self.border,
            border_strong: self.border.mix(self.text, 0.30),
            text_primary: self.text,
            text_secondary: self.text.mix(self.muted, 0.30),
            text_muted: self.muted.mix(self.text, 0.10),
            text_disabled: self.muted.mix(self.base, 0.35),
            text_on_accent: self.base,
            accent: self.accent,
            accent_hover: self.accent.mix(self.text, 0.18),
            accent_active: self.accent.mix(self.base, 0.11),
            accent_muted: self.panel.mix(self.accent, 0.22),
            selection: self.base.mix(self.accent, 0.28),
            selection_inactive: overlay,
            focus_ring: self.accent.mix(self.text, 0.12),
            danger: self.danger,
            danger_muted: self.panel.mix(self.danger, 0.24),
            warning: self.highlight,
            warning_muted: self.panel.mix(self.highlight, 0.20),
            success,
            success_muted: self.panel.mix(success, 0.22),
            info: self.info,
            info_muted: self.panel.mix(self.info, 0.20),
            shadow: self.base.mix(black, 0.45),
            scrim: self.base.mix(black, 0.35),
            tooltip_bg: active_surface,
            tooltip_text: self.text,
            scrollbar_thumb: self.muted.with_alpha(0x66),
            scrollbar_thumb_hover: self.muted.with_alpha(0x8c),
            skeleton_base: self.panel.mix(self.border, 0.22),
            skeleton_shine: self.panel.mix(self.border, 0.40),
        }
    }
}

fn state_path() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("XDG_STATE_HOME").filter(|dir| !dir.is_empty()) {
        return Some(PathBuf::from(dir).join("warm-moon").join("state.json"));
    }
    std::env::var_os("HOME")
        .filter(|home| !home.is_empty())
        .map(|home| {
            PathBuf::from(home)
                .join(".local")
                .join("state")
                .join("warm-moon")
                .join("state.json")
        })
}

fn default_palette() -> Palette {
    WarmMoonColors::default().to_palette()
}

fn palette_lock() -> &'static RwLock<Palette> {
    static CURRENT: OnceLock<RwLock<Palette>> = OnceLock::new();
    CURRENT.get_or_init(|| RwLock::new(default_palette()))
}

/// The current live Warm Moon palette used by the "Warm Moon" theme.
pub fn current_palette() -> Palette {
    *palette_lock()
        .read()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Re-read Warm Moon's state file and update the cached palette. Returns true
/// when the resulting Cajonera palette changed.
pub fn refresh() -> bool {
    let lock = palette_lock();
    let next = match state_path() {
        Some(path) if path.exists() => match std::fs::read_to_string(&path) {
            Ok(text) => match serde_json::from_str::<Value>(&text) {
                Ok(value) => WarmMoonColors::from_json(&value).to_palette(),
                // Keep the last good palette while the file is being rewritten.
                Err(_) => return false,
            },
            Err(_) => return false,
        },
        _ => default_palette(),
    };
    let mut guard = lock.write().unwrap_or_else(|poisoned| poisoned.into_inner());
    if *guard == next {
        false
    } else {
        *guard = next;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_palette_matches_warm_moon_rose_pine_moon() {
        let palette = WarmMoonColors::default().to_palette();
        assert_eq!(palette.bg, Color::from_hex("#232136"));
        assert_eq!(palette.surface, Color::from_hex("#2a273f"));
        assert_eq!(palette.text_primary, Color::from_hex("#e0def4"));
        assert_eq!(palette.accent, Color::from_hex("#c4a7e7"));
    }

    #[test]
    fn reads_palette_from_warm_moon_state() {
        let value: Value = serde_json::from_str(
            r##"{
              "warm-moon preferences": {
                "palette": {
                  "base": "#101112",
                  "panel": "#202122",
                  "border": "#303132",
                  "text": "#f0f0f0",
                  "muted": "#a0a0a0",
                  "accent": "#ff8800",
                  "secondary": "#00aacc",
                  "highlight": "#ffcc00",
                  "danger": "#ee3344",
                  "info": "#33ccff",
                  "active": "#44dd88"
                }
              }
            }"##,
        )
        .unwrap();
        let colors = WarmMoonColors::from_json(&value);
        let palette = colors.to_palette();
        assert_eq!(palette.bg, Color::from_hex("#101112"));
        assert_eq!(palette.surface, Color::from_hex("#202122"));
        assert_eq!(palette.accent, Color::from_hex("#ff8800"));
        assert_eq!(palette.text_primary, Color::from_hex("#f0f0f0"));
        assert_eq!(palette.info, Color::from_hex("#33ccff"));
    }
}
