//! The ThemeCraft program: one native window over [`App`].

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use craft_dialogs::service::{FilePanels, FileService};
use craft_host::Wake;
use craft_settings::Location;
use craft_theme_store::{SuiteClient, SuiteDir, SuiteWatch};
use craft_themecraft::app::App;
use craft_themecraft::docket::{THEMECRAFT, install_fonts};
use craft_themecraft::model::studio::Studio;

const APP_ID: &str = "ai.storyteller.themecraft";
/// How long closing the window waits for the last change to be saved.
const LAST_SAVE: Duration = Duration::from_secs(3);

/// The app in its window, with the file dialogs that need one.
struct Window {
    app: App,
    panels: FilePanels,
}

impl Window {
    fn new(cc: &eframe::CreationContext<'_>) -> Window {
        install_fonts(&cc.egui_ctx);
        let wake = |ctx: egui::Context| move || ctx.request_repaint();
        let watch = SuiteWatch::start(SuiteDir::resolve(false), wake(cc.egui_ctx.clone()));
        let (files, panels) = FileService::new(Wake::new(wake(cc.egui_ctx.clone())));
        let studio = Studio::new(SuiteClient::new(watch), Arc::new(files), Location::Auto);
        Window { app: App::new(studio), panels }
    }
}

impl eframe::App for Window {
    fn logic(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        self.panels.pump(Some(&*frame));
        self.app.logic(ctx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.app.show(ui);
    }

    fn on_exit(&mut self) {
        self.app.finish(LAST_SAVE);
    }
}

fn options() -> eframe::NativeOptions {
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("ThemeCraft")
        .with_app_id(APP_ID)
        .with_inner_size([1440.0, 900.0])
        .with_min_inner_size([1024.0, 640.0])
        .with_clamp_size_to_monitor_size(true);
    // The top bar is the title bar; macOS keeps its own buttons over it.
    viewport = if cfg!(target_os = "macos") {
        viewport.with_fullsize_content_view(true).with_titlebar_shown(false).with_title_shown(false)
    } else {
        viewport.with_decorations(false)
    };
    if let Ok(icon) = eframe::icon_data::from_png_bytes(THEMECRAFT) {
        viewport = viewport.with_icon(icon);
    }
    eframe::NativeOptions {
        viewport,
        persist_window: true,
        wgpu_options: within_adapter_limits(eframe::WgpuConfiguration::default()),
        system_font_fallback: false,
        ..Default::default()
    }
}

/// Asks wgpu for no more than the GPU offers: creating the device fails when the adapter is short of any one of
/// egui's default limits, though its shaders need far less.
fn within_adapter_limits(mut config: eframe::WgpuConfiguration) -> eframe::WgpuConfiguration {
    if let eframe::egui_wgpu::WgpuSetup::CreateNew(setup) = &mut config.wgpu_setup {
        let wanted = Arc::clone(&setup.device_descriptor);
        setup.device_descriptor = Arc::new(move |adapter| {
            let mut descriptor = wanted(adapter);
            descriptor.required_limits = descriptor.required_limits.or_worse_values_from(&adapter.limits());
            descriptor
        });
    }
    config
}

fn main() -> ExitCode {
    match eframe::run_native(APP_ID, options(), Box::new(|cc| Ok(Box::new(Window::new(cc))))) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            log::error!("ThemeCraft could not open its window: {error}");
            ExitCode::FAILURE
        }
    }
}
