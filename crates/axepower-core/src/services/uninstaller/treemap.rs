use crate::models::TreemapRect;

/// Squarified treemap layout calculator matching AxePower.Core.Services.Uninstaller.TreemapLayout.
pub fn compute_treemap(items: &[(String, f64)], width: f32, height: f32) -> Vec<TreemapRect> {
    let mut filtered: Vec<(String, f64)> = items
        .iter()
        .filter(|(_, v)| *v > 0.0 && v.is_finite())
        .cloned()
        .collect();
    if filtered.is_empty() || width <= 0.0 || height <= 0.0 {
        return Vec::new();
    }
    filtered.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    let total: f64 = filtered.iter().map(|(_, v)| *v).sum();
    if total <= 0.0 {
        return Vec::new();
    }

    let mut out = Vec::with_capacity(filtered.len());
    layout_slice(&filtered, total, 0.0, 0.0, width, height, &mut out);
    out
}

fn layout_slice(
    items: &[(String, f64)],
    total: f64,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    out: &mut Vec<TreemapRect>,
) {
    if items.is_empty() || w <= 0.5 || h <= 0.5 {
        return;
    }
    if items.len() == 1 {
        out.push(TreemapRect {
            label: items[0].0.clone(),
            value: items[0].1,
            x,
            y,
            w,
            h,
        });
        return;
    }

    // Binary split balancing total area, subdividing along the longer axis.
    let half = total * 0.5;
    let mut acc = 0.0;
    let mut split = 1usize;
    for (i, (_, v)) in items.iter().enumerate() {
        acc += *v;
        if acc >= half || i + 1 == items.len() - 1 {
            split = i + 1;
            break;
        }
    }
    let left = &items[..split];
    let right = &items[split..];
    let left_sum: f64 = left.iter().map(|(_, v)| *v).sum();
    let right_sum = (total - left_sum).max(0.0);
    let ratio = (left_sum / total).clamp(0.05, 0.95) as f32;

    if w >= h {
        let lw = w * ratio;
        layout_slice(left, left_sum, x, y, lw, h, out);
        layout_slice(right, right_sum, x + lw, y, w - lw, h, out);
    } else {
        let lh = h * ratio;
        layout_slice(left, left_sum, x, y, w, lh, out);
        layout_slice(right, right_sum, x, y + lh, w, h - lh, out);
    }
}
