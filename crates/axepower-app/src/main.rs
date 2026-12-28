mod app;
mod theme;
mod views;

use axepower_core::services::self_test::run_self_test;
use eframe::egui;

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a.eq_ignore_ascii_case("--self-test")) {
        for line in run_self_test() {
            println!("{line}");
        }
        return Ok(());
    }

    if args.iter().any(|a| a.eq_ignore_ascii_case("--version")) {
        println!("AxePower v{} (Pure Rust)", axepower_core::APP_VERSION);
        return Ok(());
    }

    let _ = tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .try_init();

    let icon_data = load_app_icon();
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([1240.0, 780.0])
        .with_min_inner_size([920.0, 620.0])
        .with_title("AxePower — Power Optimizer & Control Center");
    if let Some(icon) = icon_data {
        viewport = viewport.with_icon(icon);
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "AxePower",
        options,
        Box::new(|cc| Ok(Box::new(app::AxePowerApp::new(cc)))),
    )
}

fn load_app_icon() -> Option<egui::IconData> {
    let img = image::load_from_memory(theme::LOGO_BYTES).ok()?.to_rgba8();
    let (width, height) = img.dimensions();
    Some(egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    })
}
