//! Unimal One — Windows Portable (100% Pure Rust).
//!
//! Nol WebView2/Kotlin/JVM/Electron/Tauri (UI-HC-03). Engine `unimal-core`
//! dipanggil in-process. Flag CLI `--version` dan `--self-check` keluar
//! sebelum jendela GPU dibuka agar lulus smoke test CI tanpa display.

mod platform;
mod portable;
mod state;
mod theme;
mod ui;

use std::sync::mpsc::channel;

use platform::single_instance::SingleInstance;
use platform::tray::{spawn, TrayCmd};
use state::app_state::App;
use state::bridge;

const APP_NAME: &str = "unimal-one";
const APP_VERSION: &str = "1.0.0";

fn print_version() {
    println!("{APP_NAME} {APP_VERSION}");
}

fn print_help() {
    println!("{APP_NAME} {APP_VERSION}");
    println!("Usage: {APP_NAME} [--version|--self-check|--help]");
    println!("  --version     print version and exit");
    println!("  --self-check  run engine self-check and exit (0=ok, 1=fail)");
}

/// Menjalankan pemeriksaan mandiri engine tanpa membuka GUI.
fn run_self_check() -> i32 {
    let paths = portable::current();
    if let Err(err) = paths.ensure_dirs() {
        eprintln!("self-check: gagal membuat direktori data: {err}");
        return 1;
    }
    let engine = match bridge::open_engine(&paths.data_dir, &paths.cache_dir, APP_VERSION) {
        Ok(engine) => engine,
        Err(err) => {
            eprintln!("self-check: engine gagal dibuka ({})", err.code());
            return 1;
        }
    };
    let mut all_ok = true;
    for item in engine.self_check() {
        let mark = if item.ok { "OK" } else { "FAIL" };
        if !item.ok {
            all_ok = false;
        }
        println!("{mark} {}: {}", item.name, item.detail);
    }
    engine.shutdown();
    if all_ok {
        0
    } else {
        1
    }
}

struct EframeApp {
    app: App,
}

impl eframe::App for EframeApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Repaint berkala ringan agar event engine/async terpantau;
        // bukan repaint konstan.
        ctx.request_repaint_after(std::time::Duration::from_millis(200));
        ui::shell::show(&mut self.app, ctx);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.app.shutdown_all();
    }
}

fn viewport_icon() -> Option<egui::IconData> {
    let bytes = include_bytes!("../assets/icon-256.png");
    let image = image::load_from_memory(bytes).ok()?;
    let rgba = image.to_rgba8();
    let (width, height) = (rgba.width(), rgba.height());
    Some(egui::IconData {
        rgba: rgba.into_raw(),
        width,
        height,
    })
}

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--version" || a == "-V") {
        print_version();
        return Ok(());
    }
    if args.iter().any(|a| a == "--help" || a == "-h") {
        print_help();
        return Ok(());
    }
    if args.iter().any(|a| a == "--self-check") {
        std::process::exit(run_self_check());
    }

    // Single-instance: instance kedua keluar dengan tenang.
    let Some(single) = SingleInstance::acquire() else {
        eprintln!("{APP_NAME} sudah berjalan (single-instance).");
        return Ok(());
    };

    let paths = portable::current();
    if let Err(err) = paths.ensure_dirs() {
        eprintln!("gagal membuat direktori data: {err}");
        return Ok(());
    }
    let engine_result = bridge::open_engine(&paths.data_dir, &paths.cache_dir, APP_VERSION);

    // Tray (Windows): channel perintah ke loop utama.
    let (tray_tx, tray_rx) = channel::<TrayCmd>();
    let tray_started = spawn(tray_tx);
    let tray_rx = if tray_started { Some(tray_rx) } else { None };

    let icon = viewport_icon();
    let options = eframe::NativeOptions {
        viewport_builder: Some(Box::new(move |builder| {
            let builder = builder
                .with_title("Unimal One")
                .with_inner_size([1220.0, 780.0])
                .with_min_inner_size([900.0, 560.0]);
            match &icon {
                Some(icon_data) => builder.with_icon(std::sync::Arc::new(egui::IconData {
                    rgba: icon_data.rgba.clone(),
                    width: icon_data.width,
                    height: icon_data.height,
                })),
                None => builder,
            }
        })),
        ..Default::default()
    };

    eframe::run_native(
        "Unimal One",
        options,
        Box::new(move |cc| {
            let app = App::new(cc, paths, engine_result, Some(single), tray_rx);
            Ok(Box::new(EframeApp { app }) as Box<dyn eframe::App>)
        }),
    )
}
