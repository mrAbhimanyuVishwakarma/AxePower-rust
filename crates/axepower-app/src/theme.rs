use axepower_core::models::BatteryHistoryPoint;
use axepower_core::services::skins::{hex, CompiledSkin};
use egui::{
    Color32, ColorImage, Context, CornerRadius, FontId, Frame, Margin, Pos2, Rect, Sense, Shape,
    Stroke, TextureHandle, TextureOptions, Ui, Vec2,
};
use std::collections::HashMap;

pub const LOGO_BYTES: &[u8] = include_bytes!("../../../assets/logo.png");
pub const ICON_ECO_BYTES: &[u8] = include_bytes!("../../../assets/icon_saver.png");
pub const ICON_SMART_BYTES: &[u8] = include_bytes!("../../../assets/icon_smart.png");
pub const ICON_BEAST_BYTES: &[u8] = include_bytes!("../../../assets/icon_beast.png");
pub const ICON_GAMEMODE_BYTES: &[u8] = include_bytes!("../../../assets/icons/GameMode.png");
pub const ICON_XBOX_BYTES: &[u8] = include_bytes!("../../../assets/xbox-controller.png");
pub const ICON_PS5_BYTES: &[u8] = include_bytes!("../../../assets/ps5-controller.png");

pub fn c32(argb: &str) -> Color32 {
    match hex::parse(argb) {
        Ok(c) => Color32::from_rgba_unmultiplied(c.r, c.g, c.b, c.a),
        Err(_) => Color32::WHITE,
    }
}

pub fn c32_alpha(argb: &str, alpha: u8) -> Color32 {
    match hex::parse(argb) {
        Ok(c) => Color32::from_rgba_unmultiplied(c.r, c.g, c.b, alpha),
        Err(_) => Color32::from_white_alpha(alpha),
    }
}

#[derive(Clone)]
pub struct SkinPalette {
    pub is_light: bool,
    pub window: Color32,
    pub sidebar: Color32,
    pub card: Color32,
    pub card_elevated: Color32,
    pub popup: Color32,
    pub hover: Color32,
    pub border: Color32,
    pub divider: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
    pub text_disabled: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,
    pub accent_fg: Color32,
    pub success: Color32,
    pub warning: Color32,
    pub error: Color32,
    pub eco: Color32,
    pub smart: Color32,
    pub beast: Color32,
    pub cta_bg: Color32,
    pub cta_fg: Color32,
    pub has_rim: bool,
    pub sheen_percent: i32,
}

impl SkinPalette {
    pub fn from_compiled(s: &CompiledSkin) -> Self {
        Self {
            is_light: s.is_light,
            window: c32(&s.window),
            sidebar: c32(&s.sidebar),
            card: c32(&s.card),
            card_elevated: c32(&s.card_elevated),
            popup: c32(&s.popup),
            hover: c32(&s.hover),
            border: c32(&s.border),
            divider: c32(&s.divider),
            text_primary: c32(&s.text_primary),
            text_secondary: c32(&s.text_secondary),
            text_muted: c32(&s.text_muted),
            text_disabled: c32(&s.text_disabled),
            accent: c32(&s.accent),
            accent_hover: c32(&s.accent_hover),
            accent_fg: c32(&s.accent_foreground),
            success: c32(&s.success),
            warning: c32(&s.warning),
            error: c32(&s.error),
            eco: c32(&s.eco),
            smart: c32(&s.smart),
            beast: c32(&s.beast),
            cta_bg: c32(&s.cta_bg),
            cta_fg: c32(&s.cta_fg),
            has_rim: s.has_rim,
            sheen_percent: s.sheen_percent,
        }
    }

    pub fn apply_to_egui(&self, ctx: &Context) {
        let mut visuals = if self.is_light {
            egui::Visuals::light()
        } else {
            egui::Visuals::dark()
        };
        visuals.window_fill = self.window;
        visuals.panel_fill = self.window;
        visuals.extreme_bg_color = self.sidebar;
        visuals.faint_bg_color = self.card;
        visuals.code_bg_color = self.sidebar;
        visuals.override_text_color = Some(self.text_primary);
        visuals.window_stroke = Stroke::new(1.0_f32, self.border);
        visuals.popup_shadow = egui::epaint::Shadow {
            offset: [0, 6],
            blur: 18,
            spread: 0,
            color: Color32::from_black_alpha(120),
        };
        visuals.widgets.noninteractive.bg_fill = self.card;
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, self.text_primary);
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, self.divider);
        visuals.widgets.noninteractive.corner_radius = CornerRadius::same(8);

        visuals.widgets.inactive.bg_fill = self.card_elevated;
        visuals.widgets.inactive.weak_bg_fill = self.card_elevated;
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, self.text_primary);
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, self.border);
        visuals.widgets.inactive.corner_radius = CornerRadius::same(8);

        visuals.widgets.hovered.bg_fill = self.hover;
        visuals.widgets.hovered.weak_bg_fill = self.hover;
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, self.text_primary);
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, self.accent);
        visuals.widgets.hovered.corner_radius = CornerRadius::same(8);

        visuals.widgets.active.bg_fill = self.accent;
        visuals.widgets.active.weak_bg_fill = self.accent;
        visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, self.text_primary);
        visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, self.accent_hover);
        visuals.widgets.active.corner_radius = CornerRadius::same(8);

        visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(
            self.accent.r(),
            self.accent.g(),
            self.accent.b(),
            90,
        );
        visuals.selection.stroke = Stroke::new(1.0_f32, self.accent);

        ctx.set_visuals(visuals);
        let mut style = (*ctx.style()).clone();
        style.spacing.item_spacing = Vec2::new(8.0, 8.0);
        style.spacing.button_padding = Vec2::new(12.0, 7.0);
        style.spacing.window_margin = Margin::same(12);
        ctx.set_style(style);
    }
}

pub fn card_frame(p: &SkinPalette) -> Frame {
    let border = if p.has_rim {
        Color32::from_white_alpha(64)
    } else {
        p.border
    };
    Frame::new()
        .fill(p.card)
        .stroke(Stroke::new(1.0_f32, border))
        .corner_radius(CornerRadius::same(14))
        .inner_margin(Margin::same(16))
}

pub fn elevated_card_frame(p: &SkinPalette, highlight: Option<Color32>) -> Frame {
    let border = highlight.unwrap_or(if p.has_rim {
        Color32::from_white_alpha(72)
    } else {
        p.border
    });
    let width = if highlight.is_some() { 1.8_f32 } else { 1.0_f32 };
    Frame::new()
        .fill(p.card_elevated)
        .stroke(Stroke::new(width, border))
        .corner_radius(CornerRadius::same(16))
        .inner_margin(Margin::same(16))
}

pub fn section_heading(ui: &mut Ui, p: &SkinPalette, title: &str, subtitle: &str) {
    ui.label(
        egui::RichText::new(title)
            .size(26.0)
            .strong()
            .color(p.text_primary),
    );
    if !subtitle.is_empty() {
        ui.label(
            egui::RichText::new(subtitle)
                .size(13.0)
                .color(p.text_secondary),
        );
    }
    ui.add_space(6.0);
}

pub fn badge_pill(ui: &mut Ui, text: &str, fg: Color32, bg_alpha: u8) {
    let bg = Color32::from_rgba_unmultiplied(fg.r(), fg.g(), fg.b(), bg_alpha);
    Frame::new()
        .fill(bg)
        .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(fg.r(), fg.g(), fg.b(), 100)))
        .corner_radius(CornerRadius::same(99))
        .inner_margin(Margin::symmetric(10, 3))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).size(11.5).strong().color(fg));
        });
}

pub fn primary_cta_button(ui: &mut Ui, p: &SkinPalette, label: &str, width: f32) -> egui::Response {
    let btn = egui::Button::new(
        egui::RichText::new(label)
            .size(14.0)
            .strong()
            .color(p.cta_fg),
    )
    .fill(p.cta_bg)
    .stroke(Stroke::NONE)
    .corner_radius(CornerRadius::same(99))
    .min_size(Vec2::new(width, 40.0));
    ui.add(btn)
}

pub fn accent_button(ui: &mut Ui, p: &SkinPalette, label: &str) -> egui::Response {
    let btn = egui::Button::new(
        egui::RichText::new(label)
            .size(13.0)
            .strong()
            .color(p.accent_fg),
    )
    .fill(p.accent)
    .stroke(Stroke::NONE)
    .corner_radius(CornerRadius::same(8))
    .min_size(Vec2::new(0.0, 32.0));
    ui.add(btn)
}

/// Zero-baseline sparkline graph matching AxePower's 2x2 performance monitor.
pub fn draw_sparkline(
    ui: &mut Ui,
    height: f32,
    values: &[f32],
    max_val: f32,
    color: Color32,
    bg: Color32,
    grid_color: Color32,
) {
    let width = ui.available_width().max(60.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, CornerRadius::same(6), bg);
    painter.rect_stroke(rect, CornerRadius::same(6), Stroke::new(1.0, grid_color), egui::StrokeKind::Inside);

    // Subtle horizontal grid lines at 25%, 50%, 75%.
    for frac in [0.25f32, 0.5, 0.75] {
        let y = rect.bottom() - rect.height() * frac;
        painter.line_segment(
            [Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)],
            Stroke::new(0.5, grid_color),
        );
    }

    if values.len() < 2 {
        return;
    }
    let scale_max = max_val.max(1.0);
    let n = values.len();
    let step = rect.width() / (n - 1) as f32;
    let pts: Vec<Pos2> = values
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let x = rect.left() + i as f32 * step;
            let norm = (v / scale_max).clamp(0.0, 1.0);
            let y = rect.bottom() - norm * (rect.height() - 4.0) - 2.0;
            Pos2::new(x, y)
        })
        .collect();

    // Soft translucent fill under curve.
    let fill_col = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 38);
    let mut mesh = egui::Mesh::default();
    for i in 0..pts.len() - 1 {
        let a = pts[i];
        let b = pts[i + 1];
        let base_idx = mesh.vertices.len() as u32;
        mesh.colored_vertex(a, fill_col);
        mesh.colored_vertex(b, fill_col);
        mesh.colored_vertex(Pos2::new(b.x, rect.bottom()), fill_col);
        mesh.colored_vertex(Pos2::new(a.x, rect.bottom()), fill_col);
        mesh.add_triangle(base_idx, base_idx + 1, base_idx + 2);
        mesh.add_triangle(base_idx, base_idx + 2, base_idx + 3);
    }
    painter.add(Shape::mesh(mesh));
    painter.add(Shape::line(pts, Stroke::new(1.8, color)));
}

pub fn draw_battery_chart(
    ui: &mut Ui,
    height: f32,
    points: &[BatteryHistoryPoint],
    current_pct: i32,
    p: &SkinPalette,
    labels: (&str, &str, &str),
) {
    let width = ui.available_width().max(120.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height + 20.0), Sense::hover());
    let chart = Rect::from_min_max(rect.min, Pos2::new(rect.right(), rect.bottom() - 18.0));
    let painter = ui.painter_at(rect);

    for (frac, lbl) in [(1.0f32, "100%"), (0.5, "50%"), (0.0, "0%")] {
        let y = chart.bottom() - frac * (chart.height() - 10.0) - 4.0;
        painter.line_segment(
            [Pos2::new(chart.left() + 34.0, y), Pos2::new(chart.right(), y)],
            Stroke::new(0.6, p.divider),
        );
        painter.text(
            Pos2::new(chart.left(), y),
            egui::Align2::LEFT_CENTER,
            lbl,
            FontId::proportional(10.0),
            p.text_muted,
        );
    }

    let plot_left = chart.left() + 36.0;
    let plot_w = (chart.right() - plot_left).max(20.0);

    if points.len() >= 2 {
        let n = points.len();
        let pts: Vec<Pos2> = points
            .iter()
            .enumerate()
            .map(|(i, pt)| {
                let x = plot_left + (i as f32 / (n - 1) as f32) * plot_w;
                let y = chart.bottom()
                    - (pt.percentage.clamp(0, 100) as f32 / 100.0) * (chart.height() - 10.0)
                    - 4.0;
                Pos2::new(x, y)
            })
            .collect();
        painter.add(Shape::line(pts.clone(), Stroke::new(2.0, p.success)));
        if let Some(last) = pts.last() {
            painter.circle_filled(*last, 4.0, p.success);
        }
    } else {
        let y = chart.bottom()
            - (current_pct.clamp(0, 100) as f32 / 100.0) * (chart.height() - 10.0)
            - 4.0;
        let dot = Pos2::new(chart.right() - 6.0, y);
        painter.circle_filled(dot, 4.0, p.success);
        painter.text(
            Pos2::new(chart.right() - 6.0, (y - 12.0).max(chart.top() + 8.0)),
            egui::Align2::RIGHT_CENTER,
            format!("{current_pct}%"),
            FontId::proportional(11.0),
            p.text_primary,
        );
    }

    painter.text(
        Pos2::new(plot_left, rect.bottom() - 8.0),
        egui::Align2::LEFT_CENTER,
        labels.0,
        FontId::proportional(10.0),
        p.text_muted,
    );
    painter.text(
        Pos2::new(plot_left + plot_w * 0.5, rect.bottom() - 8.0),
        egui::Align2::CENTER_CENTER,
        labels.1,
        FontId::proportional(10.0),
        p.text_muted,
    );
    painter.text(
        Pos2::new(chart.right(), rect.bottom() - 8.0),
        egui::Align2::RIGHT_CENTER,
        labels.2,
        FontId::proportional(10.0),
        p.text_muted,
    );
}

pub fn draw_qr_code(ui: &mut Ui, payload: &str, size: f32) {
    let Some((width, data)) = axepower_core::services::phone_hub::PhoneHubService::qr_matrix(payload) else {
        ui.label("Could not encode QR code");
        return;
    };
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, CornerRadius::same(8), Color32::WHITE);
    let pad = 8.0;
    let cell = ((size - pad * 2.0) / width as f32).max(1.0);
    for r in 0..width {
        for c in 0..width {
            if data[r * width + c] {
                let x = rect.left() + pad + c as f32 * cell;
                let y = rect.top() + pad + r as f32 * cell;
                painter.rect_filled(
                    Rect::from_min_size(Pos2::new(x, y), Vec2::splat(cell + 0.3)),
                    CornerRadius::ZERO,
                    Color32::BLACK,
                );
            }
        }
    }
}

pub fn toggle_switch(ui: &mut Ui, on: &mut bool, accent: Color32) -> egui::Response {
    let desired = Vec2::new(40.0, 22.0);
    let (rect, mut resp) = ui.allocate_exact_size(desired, Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let how_on = ui.ctx().animate_bool_responsive(resp.id, *on);
    let bg = if *on { accent } else { Color32::from_gray(85) };
    let r = rect.height() * 0.5;
    ui.painter().rect_filled(rect, CornerRadius::same(r as u8), bg);
    let cx = egui::lerp(rect.left() + r..=rect.right() - r, how_on);
    ui.painter()
        .circle_filled(Pos2::new(cx, rect.center().y), r - 3.0, Color32::WHITE);
    resp
}

pub struct AssetTextures {
    cache: HashMap<String, TextureHandle>,
}

impl AssetTextures {
    pub fn new(ctx: &Context) -> Self {
        let mut cache = HashMap::new();
        for (key, bytes) in [
            ("logo", LOGO_BYTES),
            ("eco", ICON_ECO_BYTES),
            ("smart", ICON_SMART_BYTES),
            ("beast", ICON_BEAST_BYTES),
            ("gamemode", ICON_GAMEMODE_BYTES),
            ("xbox", ICON_XBOX_BYTES),
            ("ps5", ICON_PS5_BYTES),
        ] {
            if let Ok(img) = image::load_from_memory(bytes) {
                let rgba = img.to_rgba8();
                let size = [rgba.width() as usize, rgba.height() as usize];
                let cimg = ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
                let handle = ctx.load_texture(key, cimg, TextureOptions::LINEAR);
                cache.insert(key.to_string(), handle);
            }
        }
        Self { cache }
    }

    pub fn get(&self, key: &str) -> Option<&TextureHandle> {
        self.cache.get(key)
    }
}
