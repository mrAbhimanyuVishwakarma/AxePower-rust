use axepower_core::models::BatteryHistoryPoint;
use axepower_core::services::skins::{hex, CompiledSkin};
use egui::{
    Color32, ColorImage, Context, CornerRadius, FontId, Frame, Margin, Pos2, Rect, Sense, Shape,
    Stroke, TextureHandle, TextureOptions, Ui, Vec2,
};
use std::collections::HashMap;

pub const LOGO_BYTES: &[u8] = include_bytes!("../../../assets/logo.png");
pub const AXE_MARK_BYTES: &[u8] = include_bytes!("../../../assets/icons/axe_mark.png");
pub const ICON_ECO_BYTES: &[u8] = include_bytes!("../../../assets/icon_saver.png");
pub const ICON_SMART_BYTES: &[u8] = include_bytes!("../../../assets/icon_smart.png");
pub const ICON_BEAST_BYTES: &[u8] = include_bytes!("../../../assets/icon_beast.png");
pub const ICON_GAMEMODE_BYTES: &[u8] = include_bytes!("../../../assets/icons/gamemode_badge.png");
pub const ICON_XBOX_BYTES: &[u8] = include_bytes!("../../../assets/xbox-controller.png");
pub const ICON_PS5_BYTES: &[u8] = include_bytes!("../../../assets/ps5-controller.png");

// Original AxePower mini-icons for Eco / Smart / Beast mode bullet points.
pub const MINI_BAT_ECO: &[u8] = include_bytes!("../../../assets/icons/battery_eco.png");
pub const MINI_THERMO_SMART: &[u8] = include_bytes!("../../../assets/icons/thermostat_smart.png");
pub const MINI_VOL_ECO: &[u8] = include_bytes!("../../../assets/icons/volume_eco.png");
pub const MINI_PERF_SMART: &[u8] = include_bytes!("../../../assets/icons/performance_smart.png");
pub const MINI_BAT_SMART: &[u8] = include_bytes!("../../../assets/icons/battery_smart.png");
pub const MINI_PERF_BEAST: &[u8] = include_bytes!("../../../assets/icons/performance_beast.png");
pub const MINI_THERMO_BEAST: &[u8] = include_bytes!("../../../assets/icons/thermometer_beast.png");
pub const MINI_BOLT_BEAST: &[u8] = include_bytes!("../../../assets/icons/bolt_beast.png");

pub fn c32(argb: &str) -> Color32 {
    match hex::parse(argb) {
        Ok(c) => Color32::from_rgba_unmultiplied(c.r, c.g, c.b, c.a),
        Err(_) => Color32::WHITE,
    }
}

#[derive(Clone)]
pub struct SkinPalette {
    pub is_light: bool,
    pub window: Color32,
    pub sidebar: Color32,
    pub card: Color32,
    pub card_elevated: Color32,
    pub hover: Color32,
    pub border: Color32,
    pub divider: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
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
}

impl SkinPalette {
    pub fn from_compiled(s: &CompiledSkin) -> Self {
        Self {
            is_light: s.is_light,
            window: c32(&s.window),
            sidebar: c32(&s.sidebar),
            card: c32(&s.card),
            card_elevated: c32(&s.card_elevated),
            hover: c32(&s.hover),
            border: c32(&s.border),
            divider: c32(&s.divider),
            text_primary: c32(&s.text_primary),
            text_secondary: c32(&s.text_secondary),
            text_muted: c32(&s.text_muted),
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
        // Keep active fg_stroke at text_primary so RichText::strong() never renders black.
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
        style.spacing.item_spacing = Vec2::new(8.0, 6.0);
        style.spacing.button_padding = Vec2::new(11.0, 6.0);
        style.spacing.window_margin = Margin::same(10);
        ctx.set_style(style);
    }
}

/// Crisp vector icon primitives drawn natively with egui Painter (zero missing Unicode boxes!).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VecIcon {
    Dashboard,
    AutoSwitch,
    GameMode,
    OverlayHud,
    Battery,
    Music,
    Phone,
    Monitor,
    LanDrop,
    PhoneLink,
    Update,
    SystemCare,
    Trash,
    Debloat,
    Terminal,
    Tools,
    Shield,
    Settings,
    Profile,
    Check,
    Dot,
    Star,
    Display,
    Cpu,
    Gpu,
    Timer,
    ChevronDown,
    ChevronRight,
    ChevronUp,
    Play,
    Pause,
    Prev,
    Next,
    Collapse,
}

pub fn draw_vec_icon(ui: &mut Ui, icon: VecIcon, size: f32, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    paint_vec_icon(ui.painter(), rect, icon, color);
}

pub fn paint_vec_icon(painter: &egui::Painter, rect: Rect, icon: VecIcon, color: Color32) {
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.42;
    let st = Stroke::new((r * 0.22).max(1.2), color);
    match icon {
        VecIcon::Dashboard => {
            let b = Rect::from_center_size(c, Vec2::new(r * 1.9, r * 1.45));
            painter.rect_stroke(b, CornerRadius::same(2), st, egui::StrokeKind::Inside);
        }
        VecIcon::AutoSwitch | VecIcon::Update => {
            painter.circle_stroke(c, r * 0.85, st);
            let tip = Pos2::new(c.x + r * 0.82, c.y - r * 0.22);
            painter.line_segment([tip, Pos2::new(tip.x - r * 0.35, tip.y - r * 0.28)], st);
            painter.line_segment([tip, Pos2::new(tip.x + r * 0.25, tip.y - r * 0.32)], st);
        }
        VecIcon::GameMode => {
            let body = Rect::from_center_size(c, Vec2::new(r * 2.0, r * 1.2));
            painter.rect_stroke(body, CornerRadius::same(4), st, egui::StrokeKind::Inside);
            painter.line_segment([Pos2::new(c.x - r * 0.55, c.y), Pos2::new(c.x - r * 0.2, c.y)], st);
            painter.line_segment([Pos2::new(c.x - r * 0.37, c.y - r * 0.2), Pos2::new(c.x - r * 0.37, c.y + r * 0.2)], st);
            painter.circle_filled(Pos2::new(c.x + r * 0.42, c.y - r * 0.1), (r * 0.14).max(1.0), color);
            painter.circle_filled(Pos2::new(c.x + r * 0.22, c.y + r * 0.14), (r * 0.14).max(1.0), color);
        }
        VecIcon::OverlayHud => {
            let b = Rect::from_center_size(c, Vec2::new(r * 1.9, r * 1.45));
            painter.rect_stroke(b, CornerRadius::same(2), st, egui::StrokeKind::Inside);
            painter.line_segment([Pos2::new(c.x - r * 0.5, c.y + r * 0.35), Pos2::new(c.x - r * 0.5, c.y - r * 0.1)], st);
            painter.line_segment([Pos2::new(c.x, c.y + r * 0.35), Pos2::new(c.x, c.y - r * 0.35)], st);
            painter.line_segment([Pos2::new(c.x + r * 0.5, c.y + r * 0.35), Pos2::new(c.x + r * 0.5, c.y - r * 0.0)], st);
        }
        VecIcon::Battery => {
            let b = Rect::from_center_size(Pos2::new(c.x - r * 0.08, c.y), Vec2::new(r * 1.65, r * 1.05));
            painter.rect_stroke(b, CornerRadius::same(2), st, egui::StrokeKind::Inside);
            painter.rect_filled(Rect::from_min_size(Pos2::new(b.right() + 1.0, c.y - r * 0.24), Vec2::new(r * 0.26, r * 0.48)), CornerRadius::same(1), color);
            painter.rect_filled(b.shrink(2.0), CornerRadius::same(1), color);
        }
        VecIcon::Music => {
            let p1 = Pos2::new(c.x - r * 0.25, c.y + r * 0.55);
            let p2 = Pos2::new(c.x + r * 0.55, c.y + r * 0.35);
            painter.circle_filled(p1, r * 0.28, color);
            painter.circle_filled(p2, r * 0.28, color);
            painter.line_segment([Pos2::new(p1.x + r * 0.22, p1.y), Pos2::new(p1.x + r * 0.22, c.y - r * 0.65)], st);
            painter.line_segment([Pos2::new(p2.x + r * 0.22, p2.y), Pos2::new(p2.x + r * 0.22, c.y - r * 0.85)], st);
            painter.line_segment([Pos2::new(p1.x + r * 0.22, c.y - r * 0.65), Pos2::new(p2.x + r * 0.22, c.y - r * 0.85)], st);
        }
        VecIcon::Phone => {
            let b = Rect::from_center_size(c, Vec2::new(r * 1.15, r * 1.9));
            painter.rect_stroke(b, CornerRadius::same(2), st, egui::StrokeKind::Inside);
            painter.circle_filled(Pos2::new(c.x, b.bottom() - 2.4), 1.1, color);
        }
        VecIcon::Monitor | VecIcon::Display => {
            let b = Rect::from_center_size(Pos2::new(c.x, c.y - r * 0.15), Vec2::new(r * 1.95, r * 1.25));
            painter.rect_stroke(b, CornerRadius::same(2), st, egui::StrokeKind::Inside);
            painter.line_segment([Pos2::new(c.x, b.bottom()), Pos2::new(c.x, c.y + r * 0.78)], st);
            painter.line_segment([Pos2::new(c.x - r * 0.45, c.y + r * 0.78), Pos2::new(c.x + r * 0.45, c.y + r * 0.78)], st);
        }
        VecIcon::LanDrop => {
            let b = Rect::from_center_size(Pos2::new(c.x, c.y + r * 0.12), Vec2::new(r * 1.85, r * 1.3));
            painter.rect_stroke(b, CornerRadius::same(2), st, egui::StrokeKind::Inside);
            painter.line_segment([Pos2::new(b.left(), b.top()), Pos2::new(b.left() + r * 0.7, b.top() - r * 0.35)], st);
            painter.line_segment([Pos2::new(b.left() + r * 0.7, b.top() - r * 0.35), Pos2::new(b.left() + r * 1.0, b.top())], st);
        }
        VecIcon::PhoneLink => {
            painter.circle_stroke(Pos2::new(c.x - r * 0.32, c.y + r * 0.15), r * 0.45, st);
            painter.circle_stroke(Pos2::new(c.x + r * 0.32, c.y - r * 0.15), r * 0.45, st);
        }
        VecIcon::SystemCare => {
            let b = Rect::from_center_size(Pos2::new(c.x, c.y + r * 0.12), Vec2::new(r * 1.85, r * 1.35));
            painter.rect_stroke(b, CornerRadius::same(2), st, egui::StrokeKind::Inside);
            painter.line_segment([Pos2::new(b.left(), c.y - r * 0.1), Pos2::new(b.right(), c.y - r * 0.1)], st);
            painter.line_segment([Pos2::new(c.x - r * 0.35, b.top()), Pos2::new(c.x - r * 0.35, b.top() - r * 0.32)], st);
            painter.line_segment([Pos2::new(c.x + r * 0.35, b.top()), Pos2::new(c.x + r * 0.35, b.top() - r * 0.32)], st);
        }
        VecIcon::Trash => {
            let b = Rect::from_center_size(Pos2::new(c.x, c.y + r * 0.16), Vec2::new(r * 1.3, r * 1.35));
            painter.rect_stroke(b, CornerRadius::same(2), st, egui::StrokeKind::Inside);
            painter.line_segment([Pos2::new(c.x - r * 0.85, b.top()), Pos2::new(c.x + r * 0.85, b.top())], st);
            painter.line_segment([Pos2::new(c.x - r * 0.25, b.top() - r * 0.3), Pos2::new(c.x + r * 0.25, b.top() - r * 0.3)], st);
        }
        VecIcon::Debloat => {
            painter.line_segment([Pos2::new(c.x - r * 0.55, c.y - r * 0.6), Pos2::new(c.x + r * 0.55, c.y + r * 0.6)], st);
            painter.line_segment([Pos2::new(c.x + r * 0.55, c.y - r * 0.6), Pos2::new(c.x - r * 0.55, c.y + r * 0.6)], st);
            painter.circle_stroke(c, r * 0.85, st);
        }
        VecIcon::Terminal => {
            let b = Rect::from_center_size(c, Vec2::new(r * 1.9, r * 1.45));
            painter.rect_stroke(b, CornerRadius::same(2), st, egui::StrokeKind::Inside);
            painter.line_segment([Pos2::new(c.x - r * 0.52, c.y - r * 0.26), Pos2::new(c.x - r * 0.15, c.y)], st);
            painter.line_segment([Pos2::new(c.x - r * 0.52, c.y + r * 0.26), Pos2::new(c.x - r * 0.15, c.y)], st);
            painter.line_segment([Pos2::new(c.x + r * 0.05, c.y + r * 0.28), Pos2::new(c.x + r * 0.52, c.y + r * 0.28)], st);
        }
        VecIcon::Tools => {
            painter.line_segment([Pos2::new(c.x - r * 0.65, c.y + r * 0.65), Pos2::new(c.x + r * 0.5, c.y - r * 0.5)], Stroke::new(st.width * 1.2, color));
            painter.circle_stroke(Pos2::new(c.x + r * 0.5, c.y - r * 0.5), r * 0.34, st);
        }
        VecIcon::Shield => {
            let pts = vec![
                Pos2::new(c.x, c.y - r * 0.9),
                Pos2::new(c.x + r * 0.78, c.y - r * 0.52),
                Pos2::new(c.x + r * 0.62, c.y + r * 0.38),
                Pos2::new(c.x, c.y + r * 0.9),
                Pos2::new(c.x - r * 0.62, c.y + r * 0.38),
                Pos2::new(c.x - r * 0.78, c.y - r * 0.52),
            ];
            painter.add(Shape::closed_line(pts, st));
        }
        VecIcon::Settings => {
            painter.circle_stroke(c, r * 0.65, st);
            painter.circle_stroke(c, r * 0.25, st);
            for i in 0..6 {
                let a = (i as f32) * std::f32::consts::TAU / 6.0;
                painter.line_segment(
                    [
                        Pos2::new(c.x + a.cos() * r * 0.68, c.y + a.sin() * r * 0.68),
                        Pos2::new(c.x + a.cos() * r * 0.98, c.y + a.sin() * r * 0.98),
                    ],
                    st,
                );
            }
        }
        VecIcon::Profile => {
            painter.circle_stroke(Pos2::new(c.x, c.y - r * 0.32), r * 0.38, st);
            painter.line_segment([Pos2::new(c.x - r * 0.68, c.y + r * 0.72), Pos2::new(c.x - r * 0.32, c.y + r * 0.25)], st);
            painter.line_segment([Pos2::new(c.x - r * 0.32, c.y + r * 0.25), Pos2::new(c.x + r * 0.32, c.y + r * 0.25)], st);
            painter.line_segment([Pos2::new(c.x + r * 0.32, c.y + r * 0.25), Pos2::new(c.x + r * 0.68, c.y + r * 0.72)], st);
        }
        VecIcon::Check => {
            let s = Stroke::new((r * 0.32).max(1.8), color);
            painter.line_segment([Pos2::new(c.x - r * 0.65, c.y + r * 0.05), Pos2::new(c.x - r * 0.12, c.y + r * 0.56)], s);
            painter.line_segment([Pos2::new(c.x - r * 0.12, c.y + r * 0.56), Pos2::new(c.x + r * 0.72, c.y - r * 0.52)], s);
        }
        VecIcon::Dot => {
            painter.circle_filled(c, (r * 0.62).max(3.0), color);
        }
        VecIcon::Star => {
            let mut pts = Vec::with_capacity(10);
            for i in 0..10 {
                let rad = if i % 2 == 0 { r * 0.92 } else { r * 0.42 };
                let ang = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::TAU / 10.0;
                pts.push(Pos2::new(c.x + ang.cos() * rad, c.y + ang.sin() * rad));
            }
            painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        VecIcon::Cpu => {
            let b = Rect::from_center_size(c, Vec2::splat(r * 1.35));
            painter.rect_stroke(b, CornerRadius::same(2), st, egui::StrokeKind::Inside);
            painter.rect_filled(b.shrink(r * 0.36), CornerRadius::same(1), color);
        }
        VecIcon::Gpu => {
            let b = Rect::from_center_size(c, Vec2::new(r * 1.9, r * 1.15));
            painter.rect_stroke(b, CornerRadius::same(2), st, egui::StrokeKind::Inside);
            painter.circle_stroke(Pos2::new(c.x - r * 0.35, c.y), r * 0.28, st);
            painter.circle_stroke(Pos2::new(c.x + r * 0.35, c.y), r * 0.28, st);
        }
        VecIcon::Timer => {
            painter.circle_stroke(Pos2::new(c.x, c.y + r * 0.08), r * 0.78, st);
            painter.line_segment([Pos2::new(c.x - r * 0.3, c.y - r * 0.85), Pos2::new(c.x + r * 0.3, c.y - r * 0.85)], st);
            painter.line_segment([Pos2::new(c.x, c.y + r * 0.08), Pos2::new(c.x, c.y - r * 0.38)], st);
            painter.line_segment([Pos2::new(c.x, c.y + r * 0.08), Pos2::new(c.x + r * 0.35, c.y + r * 0.25)], st);
        }
        VecIcon::ChevronDown => {
            painter.line_segment([Pos2::new(c.x - r * 0.55, c.y - r * 0.22), Pos2::new(c.x, c.y + r * 0.32)], st);
            painter.line_segment([Pos2::new(c.x, c.y + r * 0.32), Pos2::new(c.x + r * 0.55, c.y - r * 0.22)], st);
        }
        VecIcon::ChevronUp => {
            painter.line_segment([Pos2::new(c.x - r * 0.55, c.y + r * 0.22), Pos2::new(c.x, c.y - r * 0.32)], st);
            painter.line_segment([Pos2::new(c.x, c.y - r * 0.32), Pos2::new(c.x + r * 0.55, c.y + r * 0.22)], st);
        }
        VecIcon::ChevronRight => {
            painter.line_segment([Pos2::new(c.x - r * 0.22, c.y - r * 0.52), Pos2::new(c.x + r * 0.32, c.y)], st);
            painter.line_segment([Pos2::new(c.x + r * 0.32, c.y), Pos2::new(c.x - r * 0.22, c.y + r * 0.52)], st);
        }
        VecIcon::Play => {
            let pts = vec![
                Pos2::new(c.x - r * 0.48, c.y - r * 0.68),
                Pos2::new(c.x + r * 0.68, c.y),
                Pos2::new(c.x - r * 0.48, c.y + r * 0.68),
            ];
            painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        VecIcon::Pause => {
            painter.rect_filled(Rect::from_center_size(Pos2::new(c.x - r * 0.34, c.y), Vec2::new(r * 0.38, r * 1.25)), CornerRadius::same(1), color);
            painter.rect_filled(Rect::from_center_size(Pos2::new(c.x + r * 0.34, c.y), Vec2::new(r * 0.38, r * 1.25)), CornerRadius::same(1), color);
        }
        VecIcon::Prev => {
            painter.rect_filled(Rect::from_center_size(Pos2::new(c.x - r * 0.55, c.y), Vec2::new(r * 0.22, r * 1.1)), CornerRadius::ZERO, color);
            let pts = vec![
                Pos2::new(c.x + r * 0.55, c.y - r * 0.58),
                Pos2::new(c.x - r * 0.32, c.y),
                Pos2::new(c.x + r * 0.55, c.y + r * 0.58),
            ];
            painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        VecIcon::Next => {
            painter.rect_filled(Rect::from_center_size(Pos2::new(c.x + r * 0.55, c.y), Vec2::new(r * 0.22, r * 1.1)), CornerRadius::ZERO, color);
            let pts = vec![
                Pos2::new(c.x - r * 0.55, c.y - r * 0.58),
                Pos2::new(c.x + r * 0.32, c.y),
                Pos2::new(c.x - r * 0.55, c.y + r * 0.58),
            ];
            painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        VecIcon::Collapse => {
            painter.line_segment([Pos2::new(c.x - r * 0.55, c.y - r * 0.6), Pos2::new(c.x - r * 0.55, c.y + r * 0.6)], st);
            painter.line_segment([Pos2::new(c.x + r * 0.5, c.y - r * 0.45), Pos2::new(c.x - r * 0.05, c.y)], st);
            painter.line_segment([Pos2::new(c.x - r * 0.05, c.y), Pos2::new(c.x + r * 0.5, c.y + r * 0.45)], st);
        }
    }
}

/// Big crisp vector battery indicator matching original AxePower's header ("79% | AC POWER").
pub fn draw_big_battery_badge(ui: &mut Ui, pct: i32, is_plugged_in: bool, color: Color32) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 12.0;
        let (rect, _) = ui.allocate_exact_size(Vec2::new(50.0, 24.0), Sense::hover());
        let p = ui.painter_at(rect);
        let body = Rect::from_min_size(rect.min, Vec2::new(44.0, 24.0));
        let nub = Rect::from_min_size(Pos2::new(body.right() + 1.5, rect.center().y - 5.5), Vec2::new(4.5, 11.0));
        p.rect_stroke(body, CornerRadius::same(5), Stroke::new(2.4_f32, color), egui::StrokeKind::Inside);
        p.rect_filled(nub, CornerRadius::same(2), color);
        let inner_max_w = body.width() - 8.0;
        let fill_w = (inner_max_w * (pct.clamp(0, 100) as f32 / 100.0)).max(2.0);
        let fill = Rect::from_min_size(Pos2::new(body.left() + 4.0, body.top() + 4.0), Vec2::new(fill_w, body.height() - 8.0));
        p.rect_filled(fill, CornerRadius::same(3), color);
        let mode_label = if is_plugged_in { "AC POWER" } else { "ON BATTERY" };
        ui.label(
            egui::RichText::new(format!("{pct}%  |  {mode_label}"))
                .size(16.0)
                .strong()
                .color(color),
        );
    });
}

pub fn card_frame(p: &SkinPalette) -> Frame {
    let border = if p.has_rim {
        Color32::from_white_alpha(58)
    } else {
        p.border
    };
    Frame::new()
        .fill(p.card)
        .stroke(Stroke::new(1.0_f32, border))
        .corner_radius(CornerRadius::same(14))
        .inner_margin(Margin::same(14))
}

pub fn elevated_card_frame(p: &SkinPalette, highlight: Option<Color32>) -> Frame {
    let (fill, border, width) = if let Some(col) = highlight {
        let tint = Color32::from_rgba_unmultiplied(
            ((p.card_elevated.r() as u16 * 8 + col.r() as u16) / 9) as u8,
            ((p.card_elevated.g() as u16 * 8 + col.g() as u16) / 9) as u8,
            ((p.card_elevated.b() as u16 * 8 + col.b() as u16) / 9) as u8,
            p.card_elevated.a(),
        );
        (tint, col, 1.8_f32)
    } else {
        let b = if p.has_rim {
            Color32::from_white_alpha(64)
        } else {
            p.border
        };
        (p.card_elevated, b, 1.0_f32)
    };
    Frame::new()
        .fill(fill)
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
        .stroke(Stroke::new(
            1.0_f32,
            Color32::from_rgba_unmultiplied(fg.r(), fg.g(), fg.b(), 100),
        ))
        .corner_radius(CornerRadius::same(99))
        .inner_margin(Margin::symmetric(9, 2))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).size(11.0).strong().color(fg));
        });
}

/// White pill primary CTA with a real vector checkmark (zero tofu square!).
pub fn primary_apply_button(ui: &mut Ui, p: &SkinPalette, label: &str, checked: bool, width: f32) -> egui::Response {
    let desired = Vec2::new(width, 46.0);
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());
    let hovered = resp.hovered();
    let bg = if hovered {
        Color32::from_rgb(235, 240, 250)
    } else {
        p.cta_bg
    };
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, CornerRadius::same(23), bg);
    let font = FontId::proportional(16.0);
    let galley = painter.layout_no_wrap(label.to_string(), font, p.cta_fg);
    let icon_w = if checked { 18.0 } else { 0.0 };
    let total_w = icon_w + galley.size().x;
    let start_x = rect.center().x - total_w * 0.5;
    if checked {
        paint_vec_icon(
            &painter,
            Rect::from_center_size(Pos2::new(start_x + 6.0, rect.center().y), Vec2::splat(16.0)),
            VecIcon::Check,
            p.cta_fg,
        );
    }
    painter.galley(
        Pos2::new(start_x + icon_w, rect.center().y - galley.size().y * 0.5),
        galley,
        p.cta_fg,
    );
    resp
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
    .min_size(Vec2::new(0.0, 30.0));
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
    painter.rect_stroke(
        rect,
        CornerRadius::same(6),
        Stroke::new(1.0_f32, grid_color),
        egui::StrokeKind::Inside,
    );

    for frac in [0.25_f32, 0.5_f32, 0.75_f32] {
        let y = rect.bottom() - rect.height() * frac;
        painter.line_segment(
            [Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)],
            Stroke::new(0.5_f32, grid_color),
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

    let fill_col = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 36);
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
    painter.add(Shape::line(pts, Stroke::new(1.8_f32, color)));
}

/// Filled area battery trend chart matching original AxePower v2.1.8.
pub fn draw_battery_chart(
    ui: &mut Ui,
    height: f32,
    points: &[BatteryHistoryPoint],
    current_pct: i32,
    p: &SkinPalette,
    labels: (&str, &str, &str),
) {
    let width = ui.available_width().max(120.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height + 18.0), Sense::hover());
    let chart = Rect::from_min_max(rect.min, Pos2::new(rect.right(), rect.bottom() - 16.0));
    let painter = ui.painter_at(rect);

    for (frac, lbl) in [(1.0_f32, "100%"), (0.5_f32, "50%"), (0.0_f32, "0%")] {
        let y = chart.bottom() - frac * (chart.height() - 10.0) - 4.0;
        painter.line_segment(
            [Pos2::new(chart.left() + 34.0, y), Pos2::new(chart.right(), y)],
            Stroke::new(0.6_f32, p.divider),
        );
        painter.text(
            Pos2::new(chart.left(), y),
            egui::Align2::LEFT_CENTER,
            lbl,
            FontId::proportional(9.5),
            p.text_muted,
        );
    }

    let plot_left = chart.left() + 36.0;
    let plot_w = (chart.right() - plot_left).max(20.0);
    let base_y = chart.bottom() - 4.0;
    let fill_col = Color32::from_rgba_unmultiplied(p.success.r(), p.success.g(), p.success.b(), 48);

    let pts: Vec<Pos2> = if points.len() >= 2 {
        let n = points.len();
        points
            .iter()
            .enumerate()
            .map(|(i, pt)| {
                let x = plot_left + (i as f32 / (n - 1) as f32) * plot_w;
                let y = chart.bottom()
                    - (pt.percentage.clamp(0, 100) as f32 / 100.0) * (chart.height() - 10.0)
                    - 4.0;
                Pos2::new(x, y)
            })
            .collect()
    } else {
        let y = chart.bottom()
            - (current_pct.clamp(0, 100) as f32 / 100.0) * (chart.height() - 10.0)
            - 4.0;
        vec![Pos2::new(plot_left, y), Pos2::new(chart.right(), y)]
    };

    let mut mesh = egui::Mesh::default();
    for i in 0..pts.len() - 1 {
        let a = pts[i];
        let b = pts[i + 1];
        let base_idx = mesh.vertices.len() as u32;
        mesh.colored_vertex(a, fill_col);
        mesh.colored_vertex(b, fill_col);
        mesh.colored_vertex(Pos2::new(b.x, base_y), fill_col);
        mesh.colored_vertex(Pos2::new(a.x, base_y), fill_col);
        mesh.add_triangle(base_idx, base_idx + 1, base_idx + 2);
        mesh.add_triangle(base_idx, base_idx + 2, base_idx + 3);
    }
    painter.add(Shape::mesh(mesh));
    painter.add(Shape::line(pts.clone(), Stroke::new(2.0_f32, p.success)));
    if let Some(last) = pts.last() {
        painter.circle_filled(*last, 3.5, p.success);
    }

    painter.text(
        Pos2::new(plot_left, rect.bottom() - 7.0),
        egui::Align2::LEFT_CENTER,
        labels.0,
        FontId::proportional(9.5),
        p.text_muted,
    );
    painter.text(
        Pos2::new(plot_left + plot_w * 0.5, rect.bottom() - 7.0),
        egui::Align2::CENTER_CENTER,
        labels.1,
        FontId::proportional(9.5),
        p.text_muted,
    );
    painter.text(
        Pos2::new(chart.right(), rect.bottom() - 7.0),
        egui::Align2::RIGHT_CENTER,
        labels.2,
        FontId::proportional(9.5),
        p.success,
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
            ("axe_mark", AXE_MARK_BYTES),
            ("eco", ICON_ECO_BYTES),
            ("smart", ICON_SMART_BYTES),
            ("beast", ICON_BEAST_BYTES),
            ("gamemode", ICON_GAMEMODE_BYTES),
            ("xbox", ICON_XBOX_BYTES),
            ("ps5", ICON_PS5_BYTES),
            ("mini_bat_eco", MINI_BAT_ECO),
            ("mini_thermo_smart", MINI_THERMO_SMART),
            ("mini_vol_eco", MINI_VOL_ECO),
            ("mini_perf_smart", MINI_PERF_SMART),
            ("mini_bat_smart", MINI_BAT_SMART),
            ("mini_perf_beast", MINI_PERF_BEAST),
            ("mini_thermo_beast", MINI_THERMO_BEAST),
            ("mini_bolt_beast", MINI_BOLT_BEAST),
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
