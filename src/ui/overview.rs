use crate::app::CloudboardApp;
use crate::state::ActiveTab;
use eframe::egui;

pub fn render(app: &mut CloudboardApp, ui: &mut egui::Ui, ctx: &egui::Context) {
    let Some(zone) = app.selected_zone().cloned() else {
        return;
    };

    let mut toggle_dev_mode: Option<bool> = None;
    let mut go_to_cache = false;
    let mut go_to_dns = false;

    egui::ScrollArea::vertical()
        .id_salt("overview_scroll")
        .show(ui, |ui| {
            ui.add_space(6.0);
            ui.heading(&zone.name);
            ui.add_space(8.0);

            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.label(egui::RichText::new("Zone Information").strong());
                ui.add_space(4.0);
                egui::Grid::new("zone_info_grid")
                    .num_columns(2)
                    .spacing([18.0, 6.0])
                    .show(ui, |ui| {
                        ui.label(egui::RichText::new("Zone ID").weak());
                        ui.horizontal(|ui| {
                            ui.monospace(&zone.id);
                            if ui.small_button("Copy").clicked() {
                                ui.ctx().copy_text(zone.id.clone());
                            }
                        });
                        ui.end_row();

                        ui.label(egui::RichText::new("Status").weak());
                        ui.label(&zone.status);
                        ui.end_row();

                        ui.label(egui::RichText::new("Plan").weak());
                        ui.label(
                            zone.plan
                                .as_ref()
                                .map(|p| p.name.as_str())
                                .unwrap_or("Unknown"),
                        );
                        ui.end_row();

                        ui.label(egui::RichText::new("Paused").weak());
                        ui.label(if zone.paused { "Yes" } else { "No" });
                        ui.end_row();

                        ui.label(egui::RichText::new("Name Servers").weak());
                        ui.vertical(|ui| {
                            if zone.name_servers.is_empty() {
                                ui.label("—");
                            } else {
                                for ns in &zone.name_servers {
                                    ui.monospace(ns);
                                }
                            }
                        });
                        ui.end_row();
                    });
            });

            ui.add_space(12.0);

            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.label(egui::RichText::new("Quick Actions").strong());
                ui.add_space(6.0);

                ui.horizontal(|ui| {
                    ui.label("Development Mode (bypasses cache for 3 hours):");
                    match app.dev_mode_enabled {
                        Some(enabled) => {
                            let label = if enabled {
                                "ON — Turn Off"
                            } else {
                                "OFF — Turn On"
                            };
                            if ui.button(label).clicked() {
                                toggle_dev_mode = Some(!enabled);
                            }
                        }
                        None => {
                            ui.label(egui::RichText::new("Unavailable (requires Zone Settings:Edit)").weak());
                        }
                    }
                });

                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button("Manage DNS Records").clicked() {
                        go_to_dns = true;
                    }
                    if ui.button("Purge Cache").clicked() {
                        go_to_cache = true;
                    }
                });
            });
        });

    if let Some(enabled) = toggle_dev_mode {
        app.set_dev_mode(&zone.id, enabled, ctx);
    }
    if go_to_dns {
        app.active_tab = ActiveTab::Dns;
    }
    if go_to_cache {
        app.active_tab = ActiveTab::Cache;
    }
}
