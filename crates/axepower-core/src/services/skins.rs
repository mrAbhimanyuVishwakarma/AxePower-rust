use crate::models::{SkinDefinition, SKIN_CURRENT_SCHEMA_VERSION};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;

pub const EMBEDDED_DARK_SKIN: &str = include_str!("../../../../skins/dark/skin.json");
pub const EMBEDDED_LIGHT_SKIN: &str = include_str!("../../../../skins/light/skin.json");
pub const EMBEDDED_GLASS_SKIN: &str = include_str!("../../../../skins/glass/skin.json");

#[derive(Debug, Error)]
pub enum SkinError {
    #[error("{0}")]
    Invalid(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Argb {
    pub a: u8,
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Argb {
    pub fn to_hex(self) -> String {
        format!("#{:02X}{:02X}{:02X}{:02X}", self.a, self.r, self.g, self.b)
    }

    pub fn to_rgba_array(self) -> [u8; 4] {
        [self.r, self.g, self.b, self.a]
    }
}

/// Color math helpers matching AxePower.Core.Services.Skins.Hex.
pub mod hex {
    use super::{Argb, SkinError};

    pub fn normalize(value: &str, field: &str) -> Result<String, SkinError> {
        let s = value.trim().trim_start_matches('#');
        if !s.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(SkinError::Invalid(format!(
                "{field}: \"{value}\" is not a hex colour."
            )));
        }
        let expanded = match s.len() {
            3 => {
                let mut e = String::with_capacity(8);
                e.push_str("FF");
                for ch in s.chars() {
                    e.push(ch);
                    e.push(ch);
                }
                e
            }
            6 => format!("FF{s}"),
            8 => s.to_string(),
            _ => {
                return Err(SkinError::Invalid(format!(
                    "{field}: \"{value}\" must be #RGB, #RRGGBB or #AARRGGBB."
                )))
            }
        };
        Ok(format!("#{}", expanded.to_ascii_uppercase()))
    }

    pub fn parse(value: &str) -> Result<Argb, SkinError> {
        let n = normalize(value, "colour")?;
        let byte = |i: usize| -> u8 { u8::from_str_radix(&n[i..i + 2], 16).unwrap_or(0) };
        Ok(Argb {
            a: byte(1),
            r: byte(3),
            g: byte(5),
            b: byte(7),
        })
    }

    pub fn mix(base: &str, other: &str, amount: f64) -> String {
        let (Ok(a), Ok(b)) = (parse(base), parse(other)) else {
            return base.to_string();
        };
        let m = |x: u8, y: u8| -> u8 {
            (x as f64 + (y as f64 - x as f64) * amount)
                .round_ties_even()
                .clamp(0.0, 255.0) as u8
        };
        Argb {
            a: a.a,
            r: m(a.r, b.r),
            g: m(a.g, b.g),
            b: m(a.b, b.b),
        }
        .to_hex()
    }

    pub fn overlay_white(base: &str, white_alpha: u8) -> String {
        let Ok(c) = parse(base) else {
            return base.to_string();
        };
        let a_big = c.a as f64 / 255.0;
        let a = white_alpha as f64 / 255.0;
        let oa = a + a_big * (1.0 - a);
        if oa <= 0.0 {
            return "#00000000".to_string();
        }
        let ch = |v: u8| -> u8 {
            ((255.0 * a + v as f64 * a_big * (1.0 - a)) / oa)
                .round_ties_even()
                .clamp(0.0, 255.0) as u8
        };
        Argb {
            a: (oa * 255.0).round_ties_even().clamp(0.0, 255.0) as u8,
            r: ch(c.r),
            g: ch(c.g),
            b: ch(c.b),
        }
        .to_hex()
    }

    pub fn over(top: &str, bottom: &str) -> String {
        let (Ok(t), Ok(b)) = (parse(top), parse(bottom)) else {
            return top.to_string();
        };
        let ta = t.a as f64 / 255.0;
        let ba = b.a as f64 / 255.0;
        let oa = ta + ba * (1.0 - ta);
        if oa <= 0.0 {
            return "#00000000".to_string();
        }
        let ch = |tv: u8, bv: u8| -> u8 {
            ((tv as f64 * ta + bv as f64 * ba * (1.0 - ta)) / oa)
                .round_ties_even()
                .clamp(0.0, 255.0) as u8
        };
        Argb {
            a: (oa * 255.0).round_ties_even().clamp(0.0, 255.0) as u8,
            r: ch(t.r, b.r),
            g: ch(t.g, b.g),
            b: ch(t.b, b.b),
        }
        .to_hex()
    }

    pub fn luminance(argb: &str) -> f64 {
        let Ok(c) = parse(argb) else { return 0.0 };
        let lin = |v: u8| -> f64 {
            let s = v as f64 / 255.0;
            if s <= 0.03928 {
                s / 12.92
            } else {
                ((s + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * lin(c.r) + 0.7152 * lin(c.g) + 0.0722 * lin(c.b)
    }

    pub fn contrast_ratio(a: &str, b: &str) -> f64 {
        let la = luminance(a);
        let lb = luminance(b);
        let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
        (hi + 0.05) / (lo + 0.05)
    }

    pub fn text_on(bg: &str) -> String {
        let l = luminance(bg);
        let on_black = (l + 0.05) / 0.05;
        let on_white = 1.05 / (l + 0.05);
        if on_black >= on_white {
            "#FF000000".to_string()
        } else {
            "#FFFFFFFF".to_string()
        }
    }

    pub fn with_alpha_scaled(argb: &str, alpha: u8) -> String {
        let Ok(c) = parse(argb) else {
            return argb.to_string();
        };
        Argb {
            a: ((c.a as f64 * alpha as f64) / 255.0)
                .round_ties_even()
                .clamp(0.0, 255.0) as u8,
            ..c
        }
        .to_hex()
    }
}

#[derive(Debug, Clone)]
pub struct GradientStop {
    pub argb: String,
    pub offset: f32,
}

#[derive(Debug, Clone)]
pub struct CompiledSkin {
    pub id: String,
    pub name: String,
    pub description: String,
    pub author: String,
    pub is_light: bool,
    pub uses_acrylic: bool,
    pub sheen_percent: i32,
    pub has_rim: bool,
    pub has_shadow: bool,
    pub window: String,
    pub window_secondary: String,
    pub sidebar: String,
    pub card: String,
    pub card_elevated: String,
    pub popup: String,
    pub hover: String,
    pub border: String,
    pub divider: String,
    pub text_primary: String,
    pub text_secondary: String,
    pub text_muted: String,
    pub text_disabled: String,
    pub accent: String,
    pub accent_hover: String,
    pub accent_pressed: String,
    pub accent_foreground: String,
    pub success: String,
    pub warning: String,
    pub error: String,
    pub eco: String,
    pub smart: String,
    pub beast: String,
    pub cta_bg: String,
    pub cta_fg: String,
    pub music_glass: String,
    pub music_track: String,
    pub music_play_glyph: String,
    pub sheen_stops: Vec<GradientStop>,
    pub raw_resources: BTreeMap<String, String>,
}

const FULL_SHEEN: [(u8, f32); 3] = [(0x21, 0.0), (0x0C, 0.44), (0x03, 0.45)];

pub struct SkinCompiler;

impl SkinCompiler {
    pub fn compile(
        skin: &SkinDefinition,
        base: Option<&SkinDefinition>,
    ) -> Result<CompiledSkin, SkinError> {
        if skin.schema_version > SKIN_CURRENT_SCHEMA_VERSION {
            return Err(SkinError::Invalid(format!(
                "skin.json uses schema {}; this AxePower reads up to {SKIN_CURRENT_SCHEMA_VERSION}.",
                skin.schema_version
            )));
        }
        if skin.id.is_empty()
            || !skin
                .id
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        {
            return Err(SkinError::Invalid(format!(
                "id \"{}\" must use only lower-case letters, digits and dashes.",
                skin.id
            )));
        }

        let is_light = match skin.base.trim().to_ascii_lowercase().as_str() {
            "light" => true,
            "dark" => false,
            other => {
                return Err(SkinError::Invalid(format!(
                    "base must be \"dark\" or \"light\", not \"{other}\"."
                )))
            }
        };

        let c = &skin.colors;
        let b = base.map(|s| &s.colors);
        let pick = |name: &str, v: &Option<String>, fb: Option<&Option<String>>| -> Result<String, SkinError> {
            let chosen = v
                .as_deref()
                .or_else(|| fb.and_then(|o| o.as_deref()))
                .ok_or_else(|| {
                    SkinError::Invalid(format!(
                        "colors.{name} is missing and the base skin has none."
                    ))
                })?;
            hex::normalize(chosen, &format!("colors.{name}"))
        };

        let mut window = pick("window", &c.window, b.map(|x| &x.window))?;
        let mut sidebar = pick("sidebar", &c.sidebar, b.map(|x| &x.sidebar))?;
        let mut card = pick("card", &c.card, b.map(|x| &x.card))?;
        let mut card_elevated = pick("cardElevated", &c.card_elevated, b.map(|x| &x.card_elevated))?;
        let mut hover = pick("hover", &c.hover, b.map(|x| &x.hover))?;
        let mut border = pick("border", &c.border, b.map(|x| &x.border))?;
        let mut divider = pick("divider", &c.divider, b.map(|x| &x.divider))?;
        let mut text_primary = pick("textPrimary", &c.text_primary, b.map(|x| &x.text_primary))?;
        let mut text_secondary = pick("textSecondary", &c.text_secondary, b.map(|x| &x.text_secondary))?;
        let mut text_muted = pick("textMuted", &c.text_muted, b.map(|x| &x.text_muted))?;
        let mut text_disabled = pick("textDisabled", &c.text_disabled, b.map(|x| &x.text_disabled))?;
        let mut accent = pick("accent", &c.accent, b.map(|x| &x.accent))?;
        let mut success = pick("success", &c.success, b.map(|x| &x.success))?;
        let mut warning = pick("warning", &c.warning, b.map(|x| &x.warning))?;
        let mut error = pick("error", &c.error, b.map(|x| &x.error))?;
        let mut eco = pick("eco", &c.eco, b.map(|x| &x.eco))?;
        let mut smart = pick("smart", &c.smart, b.map(|x| &x.smart))?;
        let mut beast = pick("beast", &c.beast, b.map(|x| &x.beast))?;
        let mut cta_bg = pick("buttonPrimary", &c.button_primary, b.map(|x| &x.button_primary))?;
        let mut cta_fg = pick("buttonPrimaryText", &c.button_primary_text, b.map(|x| &x.button_primary_text))?;

        let backdrop = skin
            .glass
            .backdrop
            .as_deref()
            .or_else(|| base.and_then(|s| s.glass.backdrop.as_deref()))
            .unwrap_or("none")
            .trim()
            .to_ascii_lowercase();
        if backdrop != "none" && backdrop != "acrylic" {
            return Err(SkinError::Invalid(format!(
                "glass.backdrop must be \"none\" or \"acrylic\", not \"{backdrop}\"."
            )));
        }
        let uses_acrylic = backdrop == "acrylic";
        let sheen_percent = skin
            .glass
            .sheen
            .or_else(|| base.and_then(|s| s.glass.sheen))
            .unwrap_or(0)
            .clamp(0, 100);
        let has_rim = skin
            .glass
            .rim
            .or_else(|| base.and_then(|s| s.glass.rim))
            .unwrap_or(false);
        let has_shadow = skin
            .glass
            .shadow
            .or_else(|| base.and_then(|s| s.glass.shadow))
            .unwrap_or(false);

        let mut window_secondary = sidebar.clone();
        let popup = hex::over(
            &card_elevated,
            &hex::over(&window, if is_light { "#FFFFFFFF" } else { "#FF000000" }),
        );
        let mut accent_hover = if is_light {
            hex::mix(&accent, "#FF000000", 0.15)
        } else {
            hex::mix(&accent, "#FFFFFFFF", 0.25)
        };
        let mut accent_pressed = hex::mix(&accent, "#FF000000", if is_light { 0.3 } else { 0.2 });
        let mut accent_foreground = hex::text_on(&accent);
        let mut music_glass = hex::with_alpha_scaled(&card_elevated, if is_light { 0xEB } else { 0xE6 });
        let mut music_track = if is_light {
            "#26000000".to_string()
        } else {
            "#33FFFFFF".to_string()
        };
        let mut music_play_glyph = cta_fg.clone();

        let sheen_stops = if sheen_percent > 0 {
            let mut stops: Vec<GradientStop> = FULL_SHEEN
                .iter()
                .map(|(alpha, offset)| {
                    let scaled = ((*alpha as f64 * sheen_percent as f64) / 100.0)
                        .round_ties_even()
                        .clamp(0.0, 255.0) as u8;
                    GradientStop {
                        argb: hex::overlay_white(&card, scaled),
                        offset: *offset,
                    }
                })
                .collect();
            stops.push(GradientStop {
                argb: card.clone(),
                offset: 1.0,
            });
            stops
        } else {
            Vec::new()
        };

        let mut raw_resources = BTreeMap::new();
        // Apply overrides on known color/brush keys (matches SkinCompiler.ApplyOverrides).
        for (key, value) in &skin.overrides {
            if let Ok(norm) = hex::normalize(value, &format!("overrides.{key}")) {
                raw_resources.insert(key.clone(), norm.clone());
                match key.as_str() {
                    "WindowBackgroundColor" | "WindowBackgroundBrush" => window = norm,
                    "WindowSecondaryBackgroundColor" | "WindowSecondaryBackgroundBrush" => {
                        window_secondary = norm
                    }
                    "SidebarBackgroundColor" | "SidebarBackgroundBrush" => sidebar = norm,
                    "CardBackgroundColor" | "CardBackgroundBrush" => card = norm,
                    "ElevatedCardBackgroundColor" | "ElevatedCardBackgroundBrush" => {
                        card_elevated = norm
                    }
                    "HoverSurfaceColor" | "CardHoverBrush" | "HoverBackgroundBrush" => hover = norm,
                    "CardBorderColor" | "CardBorderBrush" => border = norm,
                    "DividerColor" | "DividerBrush" => divider = norm,
                    "PrimaryTextBrush" => text_primary = norm,
                    "SecondaryTextBrush" => text_secondary = norm,
                    "MutedTextBrush" => text_muted = norm,
                    "DisabledTextBrush" => text_disabled = norm,
                    "AccentBrush" | "PrimaryBlueBrush" | "FocusBrush" => accent = norm,
                    "AccentHoverBrush" => accent_hover = norm,
                    "AccentPressedBrush" => accent_pressed = norm,
                    "AccentForegroundBrush" => accent_foreground = norm,
                    "SuccessBrush" => success = norm,
                    "WarningBrush" => warning = norm,
                    "ErrorBrush" => error = norm,
                    "EcoBrush" => eco = norm,
                    "SmartBrush" => smart = norm,
                    "BeastBrush" => beast = norm,
                    "CtaButtonBackgroundBrush" => cta_bg = norm,
                    "CtaButtonForegroundBrush" => cta_fg = norm,
                    "MusicGlassSurfaceBrush" => music_glass = norm,
                    "MusicTrackBrush" => music_track = norm,
                    "MusicPlayGlyphBrush" => music_play_glyph = norm,
                    _ => {}
                }
            } else {
                raw_resources.insert(key.clone(), value.clone());
            }
        }

        // Populate key map with final derived values too.
        raw_resources.entry("WindowBackgroundColor".into()).or_insert_with(|| window.clone());
        raw_resources.entry("WindowSecondaryBackgroundColor".into()).or_insert_with(|| window_secondary.clone());
        raw_resources.entry("SidebarBackgroundColor".into()).or_insert_with(|| sidebar.clone());
        raw_resources.entry("CardBackgroundColor".into()).or_insert_with(|| card.clone());
        raw_resources.entry("AccentBrush".into()).or_insert_with(|| accent.clone());
        raw_resources.entry("PrimaryTextBrush".into()).or_insert_with(|| text_primary.clone());

        Ok(CompiledSkin {
            id: skin.id.clone(),
            name: if skin.name.trim().is_empty() {
                skin.id.clone()
            } else {
                skin.name.clone()
            },
            description: skin.description.clone().unwrap_or_default(),
            author: skin.author.clone().unwrap_or_else(|| "AxePower".to_string()),
            is_light,
            uses_acrylic,
            sheen_percent,
            has_rim,
            has_shadow,
            window,
            window_secondary,
            sidebar,
            card,
            card_elevated,
            popup,
            hover,
            border,
            divider,
            text_primary,
            text_secondary,
            text_muted,
            text_disabled,
            accent,
            accent_hover,
            accent_pressed,
            accent_foreground,
            success,
            warning,
            error,
            eco,
            smart,
            beast,
            cta_bg,
            cta_fg,
            music_glass,
            music_track,
            music_play_glyph,
            sheen_stops,
            raw_resources,
        })
    }
}

/// Discovers embedded built-in skins plus every valid `skins/<id>/skin.json` directory.
pub struct SkinCatalog {
    skins: Vec<CompiledSkin>,
}

impl SkinCatalog {
    pub fn load(skins_dirs: &[PathBuf]) -> Self {
        let dark_def: SkinDefinition =
            serde_json::from_str(EMBEDDED_DARK_SKIN).expect("embedded dark skin valid");
        let light_def: SkinDefinition =
            serde_json::from_str(EMBEDDED_LIGHT_SKIN).expect("embedded light skin valid");
        let glass_def: SkinDefinition =
            serde_json::from_str(EMBEDDED_GLASS_SKIN).expect("embedded glass skin valid");

        let mut by_id: BTreeMap<String, CompiledSkin> = BTreeMap::new();
        if let Ok(s) = SkinCompiler::compile(&dark_def, Some(&dark_def)) {
            by_id.insert(s.id.clone(), s);
        }
        if let Ok(s) = SkinCompiler::compile(&light_def, Some(&light_def)) {
            by_id.insert(s.id.clone(), s);
        }
        if let Ok(s) = SkinCompiler::compile(&glass_def, Some(&dark_def)) {
            by_id.insert(s.id.clone(), s);
        }

        for dir in skins_dirs {
            if !dir.is_dir() {
                continue;
            }
            if let Ok(entries) = fs::read_dir(dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if !path.is_dir() {
                        continue;
                    }
                    let name = entry.file_name().to_string_lossy().to_string();
                    if name.starts_with('_') {
                        continue;
                    }
                    let skin_file = path.join("skin.json");
                    if !skin_file.is_file() {
                        continue;
                    }
                    if let Ok(text) = fs::read_to_string(&skin_file) {
                        if let Ok(def) = serde_json::from_str::<SkinDefinition>(&text) {
                            let base_ref = if def.base.eq_ignore_ascii_case("light") {
                                &light_def
                            } else {
                                &dark_def
                            };
                            if let Ok(compiled) = SkinCompiler::compile(&def, Some(base_ref)) {
                                by_id.insert(compiled.id.clone(), compiled);
                            }
                        }
                    }
                }
            }
        }

        let mut skins: Vec<CompiledSkin> = by_id.into_values().collect();
        // Put dark, light, glass first, then alphabetical.
        skins.sort_by(|a, b| {
            let rank = |id: &str| match id {
                "dark" => 0,
                "light" => 1,
                "glass" => 2,
                _ => 3,
            };
            rank(&a.id).cmp(&rank(&b.id)).then_with(|| a.name.cmp(&b.name))
        });

        Self { skins }
    }

    pub fn default_dirs() -> Vec<PathBuf> {
        let mut dirs = Vec::new();
        if let Ok(exe) = std::env::current_exe() {
            if let Some(parent) = exe.parent() {
                dirs.push(parent.join("skins"));
            }
        }
        dirs.push(Path::new("skins").to_path_buf());
        #[cfg(target_os = "linux")]
        {
            dirs.push(Path::new("/usr/share/axepower/skins").to_path_buf());
            dirs.push(Path::new("/usr/local/share/axepower/skins").to_path_buf());
        }
        if let Some(local) = dirs::data_local_dir() {
            dirs.push(local.join("AxePower").join("skins"));
        }
        dirs
    }

    pub fn all(&self) -> &[CompiledSkin] {
        &self.skins
    }

    pub fn find(&self, id: &str) -> CompiledSkin {
        self.skins
            .iter()
            .find(|s| s.id.eq_ignore_ascii_case(id))
            .or_else(|| self.skins.first())
            .cloned()
            .unwrap_or_else(|| {
                let dark_def: SkinDefinition =
                    serde_json::from_str(EMBEDDED_DARK_SKIN).expect("embedded dark skin valid");
                SkinCompiler::compile(&dark_def, Some(&dark_def)).unwrap()
            })
    }
}
