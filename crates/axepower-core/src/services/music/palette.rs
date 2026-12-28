use crate::models::AlbumPalette;
use std::collections::HashMap;

/// Extracts a quantized 3-color ambient palette from RGB pixel bytes.
pub fn extract_palette_from_rgb(rgb: &[u8]) -> AlbumPalette {
    let mut buckets: HashMap<(u8, u8, u8), usize> = HashMap::new();
    for chunk in rgb.chunks_exact(3) {
        let r = chunk[0] & 0xE0;
        let g = chunk[1] & 0xE0;
        let b = chunk[2] & 0xE0;
        // Skip near-black and near-white pixels to favor expressive album tones.
        let luma = (r as u16 * 3 + g as u16 * 6 + b as u16) / 10;
        if !(24..=230).contains(&luma) {
            continue;
        }
        *buckets.entry((r, g, b)).or_insert(0) += 1;
    }
    let mut ranked: Vec<((u8, u8, u8), usize)> = buckets.into_iter().collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1));

    let fmt = |c: (u8, u8, u8)| format!("#FF{:02X}{:02X}{:02X}", c.0.saturating_add(16), c.1.saturating_add(16), c.2.saturating_add(16));
    let primary = ranked.first().map(|x| fmt(x.0)).unwrap_or_else(|| "#FF3B82F6".to_string());
    let secondary = ranked.get(1).map(|x| fmt(x.0)).unwrap_or_else(|| "#FF7C5CE6".to_string());
    let accent = ranked.get(2).map(|x| fmt(x.0)).unwrap_or_else(|| "#FFEC4899".to_string());

    AlbumPalette {
        primary_hex: primary,
        secondary_hex: secondary,
        accent_hex: accent,
    }
}
