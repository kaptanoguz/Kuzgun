//! Kuzgun's Android activity.
//!
//! The desktop binary stays the Linux, Windows, and macOS client. This crate
//! is the phone package. It draws the first screen. Linking a WhatsApp
//! account from the phone is the next step and is not in this build.

use eframe::egui;

/// The raven shipped with the desktop packages, drawn on the phone screen.
const MARK: &[u8] =
    include_bytes!("../../packaging/icons/hicolor/256x256/apps/io.github.kaptanoguz.Kuzgun.png");

/// What the phone screen says it can do. It must not claim an account is linked.
pub fn status_text() -> &'static str {
    "This is the Android build of Kuzgun. It opens on the phone. Linking a WhatsApp account from here comes next, and this build does not link one."
}

/// The first screen of the phone client.
pub struct PhoneApp;

impl PhoneApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        egui_extras::install_image_loaders(&cc.egui_ctx);
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = egui::Color32::from_rgb(11, 20, 26);
        visuals.window_fill = visuals.panel_fill;
        cc.egui_ctx.set_visuals(visuals);
        Self
    }
}

impl eframe::App for PhoneApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // The Android status bar covers the top of a native activity.
        ui.add_space(28.0);
        ui.vertical_centered(|ui| {
            ui.set_max_width(320.0);
            ui.add_space(48.0);
            ui.add(
                egui::Image::from_bytes("bytes://kuzgun.png", MARK)
                    .fit_to_exact_size(egui::vec2(160.0, 160.0)),
            );
            ui.add_space(24.0);
            ui.label(egui::RichText::new("Kuzgun").size(32.0));
            ui.add_space(16.0);
            ui.add(egui::Label::new(egui::RichText::new(status_text()).size(16.0)).wrap());
        });
    }
}

/// Android calls this once the native activity is up. `cargo apk` packages
/// the cdylib and points the activity at it.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default().with_max_level(log::LevelFilter::Info),
    );
    let options = eframe::NativeOptions {
        android_app: Some(app),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Kuzgun",
        options,
        Box::new(|cc| Ok(Box::new(PhoneApp::new(cc)))),
    );
}

#[cfg(test)]
mod tests {
    use super::status_text;

    #[test]
    fn the_phone_screen_does_not_claim_a_linked_account() {
        let text = status_text();
        assert!(text.contains("does not link"));
        assert!(!text.contains('@'));
    }
}
