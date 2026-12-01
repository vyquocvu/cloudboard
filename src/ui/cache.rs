use crate::app::CloudboardApp;
use crate::state::StatusKind;
use eframe::egui;

pub fn render(app: &mut CloudboardApp, ui: &mut egui::Ui, ctx: &egui::Context) {
    let Some(zone) = app.selected_zone().cloned() else {
        return;
    };

    let mut do_purge_all = false;
    let mut do_purge_urls: Option<Vec<String>> = None;

    ui.add_space(6.0);
    ui.heading(format!("Cache Management — {}", zone.name));
    ui.add_space(10.0);

    // Purge by URLs
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.label(egui::RichText::new("Purge by URL (Recommended)").strong());
        ui.label("Enter one full URL per line (up to 30 URLs per request).");
        ui.add_space(6.0);
        ui.add(
            egui::TextEdit::multiline(&mut app.purge_urls_input)
                .desired_rows(5)
                .desired_width(f32::INFINITY)
                .hint_text(format!("https://{}/assets/app.js\nhttps://{}/", zone.name, zone.name)),
        );
        ui.add_space(6.0);
        if ui.button("Purge Listed URLs").clicked() {
            let urls: Vec<String> = app
                .purge_urls_input
                .lines()
                .map(|l| l.trim().to_string())
                .filter(|l| !l.is_empty())
                .collect();
            if urls.is_empty() {
                app.set_status(StatusKind::Error, "Enter at least one URL to purge.");
            } else {
                do_purge_urls = Some(urls);
            }
        }
    });

    ui.add_space(14.0);

    // Purge Everything
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.label(
            egui::RichText::new("Purge Everything")
                .strong()
                .color(egui::Color32::from_rgb(231, 76, 60)),
        );
        ui.label("Evicts all cached files for this zone. Traffic will temporarily hit your origin server.");
        ui.add_space(6.0);

        if !app.confirm_purge_all {
            if ui.button("Purge Everything...").clicked() {
                app.confirm_purge_all = true;
            }
        } else {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Are you sure?").strong());
                if ui
                    .button(
                        egui::RichText::new("Confirm Purge All")
                            .color(egui::Color32::from_rgb(231, 76, 60)),
                    )
                    .clicked()
                {
                    do_purge_all = true;
                }
                if ui.button("Cancel").clicked() {
                    app.confirm_purge_all = false;
                }
            });
        }
    });

    if let Some(urls) = do_purge_urls {
        app.purge_urls(&zone.id, urls, ctx);
    }
    if do_purge_all {
        app.purge_everything(&zone.id, ctx);
    }
}
