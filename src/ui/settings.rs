use crate::app::CloudboardApp;
use crate::config::AppConfig;
use crate::state::StatusKind;
use eframe::egui;

pub fn render(app: &mut CloudboardApp, ui: &mut egui::Ui, ctx: &egui::Context) {
    let mut do_verify = false;

    ui.add_space(6.0);
    ui.heading("Settings & Authentication");
    ui.add_space(8.0);

    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.label(egui::RichText::new("Cloudflare API Token (Local-first)").strong());
        ui.label("Stored only on this device. Avoid Global API Keys — use a scoped API Token.");
        ui.add_space(6.0);

        ui.horizontal(|ui| {
            ui.label("API Token:");
            ui.add(
                egui::TextEdit::singleline(&mut app.token_input)
                    .password(true)
                    .hint_text("Paste your Cloudflare API Token")
                    .desired_width(420.0),
            );
        });

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.button("Save & Verify Token").clicked() {
                app.config.api_token = app.token_input.trim().to_string();
                match app.config.save() {
                    Ok(()) => {
                        app.set_status(StatusKind::Info, "Saved token locally. Verifying...");
                        do_verify = true;
                    }
                    Err(err) => app.set_status(StatusKind::Error, err),
                }
            }

            if ui.button("Clear Token").clicked() {
                app.token_input.clear();
                app.config.api_token.clear();
                app.token_verified = None;
                app.zones.clear();
                app.selected_zone_id = None;
                app.dns_records.clear();
                let _ = app.config.save();
                app.set_status(StatusKind::Info, "API Token cleared.");
            }
        });

        if let Some(info) = &app.token_verified {
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new(format!("Verified status: {info}"))
                    .color(egui::Color32::from_rgb(46, 204, 113)),
            );
        }

        if let Some(path) = AppConfig::config_path() {
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new(format!("Config file: {}", path.display()))
                    .small()
                    .weak(),
            );
        }
    });

    ui.add_space(12.0);

    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.label(egui::RichText::new("Recommended Minimum Token Permissions").strong());
        ui.add_space(4.0);
        ui.label("• Zone → Zone → Read (list zones and details)");
        ui.label("• Zone → DNS → Edit (view, add, toggle proxy, delete DNS records)");
        ui.label("• Zone → Cache Purge → Purge (purge everything or specific URLs)");
        ui.label("• Zone → Zone Settings → Edit (toggle Development Mode)");
    });

    if do_verify {
        app.verify_token(ctx);
    }
}
