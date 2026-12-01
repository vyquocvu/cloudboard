mod cache;
mod dns;
mod overview;
mod settings;

use crate::app::CloudboardApp;
use crate::state::{ActiveTab, StatusKind};
use eframe::egui;

pub fn render_app(app: &mut CloudboardApp, ctx: &egui::Context) {
    render_top_bar(app, ctx);
    render_status_bar(app, ctx);
    render_zones_sidebar(app, ctx);

    egui::CentralPanel::default().show(ctx, |ui| {
        if app.active_tab == ActiveTab::Settings {
            settings::render(app, ui, ctx);
            return;
        }

        if app.selected_zone().is_none() {
            ui.centered_and_justified(|ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(40.0);
                    if app.config.api_token.trim().is_empty() {
                        ui.heading("Welcome to Cloudboard");
                        ui.add_space(8.0);
                        ui.label("Configure a scoped Cloudflare API Token in Settings to load your zones.");
                        ui.add_space(12.0);
                        if ui.button("Open Settings").clicked() {
                            app.active_tab = ActiveTab::Settings;
                        }
                    } else if app.pending_requests > 0 {
                        ui.spinner();
                        ui.label("Loading Cloudflare zones...");
                    } else {
                        ui.heading("No Zone Selected");
                        ui.label("Select a zone from the sidebar or click Refresh.");
                    }
                });
            });
            return;
        }

        // Zone tab navigation
        ui.horizontal(|ui| {
            ui.selectable_value(&mut app.active_tab, ActiveTab::Overview, "Overview");
            ui.selectable_value(
                &mut app.active_tab,
                ActiveTab::Dns,
                format!("DNS Records ({})", app.dns_records.len()),
            );
            ui.selectable_value(&mut app.active_tab, ActiveTab::Cache, "Cache");
        });
        ui.separator();

        match app.active_tab {
            ActiveTab::Overview => overview::render(app, ui, ctx),
            ActiveTab::Dns => dns::render(app, ui, ctx),
            ActiveTab::Cache => cache::render(app, ui, ctx),
            ActiveTab::Settings => settings::render(app, ui, ctx),
        }
    });
}

fn render_top_bar(app: &mut CloudboardApp, ctx: &egui::Context) {
    egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new("Cloudboard")
                    .strong()
                    .size(17.0)
                    .color(egui::Color32::from_rgb(243, 128, 32)),
            );
            ui.label(
                egui::RichText::new("Unofficial Dashboard for Cloudflare")
                    .small()
                    .weak(),
            );

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let theme_label = if app.config.dark_mode {
                    "Light Mode"
                } else {
                    "Dark Mode"
                };
                if ui.button(theme_label).clicked() {
                    app.config.dark_mode = !app.config.dark_mode;
                    if app.config.dark_mode {
                        ctx.set_visuals(egui::Visuals::dark());
                    } else {
                        ctx.set_visuals(egui::Visuals::light());
                    }
                    let _ = app.config.save();
                }

                let settings_selected = app.active_tab == ActiveTab::Settings;
                if ui.selectable_label(settings_selected, "Settings").clicked() {
                    app.active_tab = if settings_selected {
                        ActiveTab::Overview
                    } else {
                        ActiveTab::Settings
                    };
                }

                if ui.button("Refresh").clicked() {
                    app.fetch_zones(ctx);
                    if let Some(zone_id) = app.selected_zone_id.clone() {
                        app.fetch_dns_records(&zone_id, ctx);
                        app.fetch_dev_mode(&zone_id, ctx);
                    }
                }
            });
        });
        ui.add_space(4.0);
    });
}

fn render_zones_sidebar(app: &mut CloudboardApp, ctx: &egui::Context) {
    let mut newly_selected: Option<String> = None;

    egui::SidePanel::left("zones_sidebar")
        .resizable(true)
        .default_width(250.0)
        .min_width(190.0)
        .show(ctx, |ui| {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.heading("Zones");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new(format!("{}", app.zones.len())).weak());
                });
            });

            ui.add_space(4.0);
            ui.add(
                egui::TextEdit::singleline(&mut app.zone_filter)
                    .hint_text("Filter zones...")
                    .desired_width(f32::INFINITY),
            );
            ui.add_space(6.0);

            let query = app.zone_filter.trim().to_lowercase();
            egui::ScrollArea::vertical()
                .id_salt("zones_scroll")
                .show(ui, |ui| {
                    for zone in &app.zones {
                        if !query.is_empty() && !zone.name.to_lowercase().contains(&query) {
                            continue;
                        }
                        let is_selected = app.selected_zone_id.as_deref() == Some(&zone.id);
                        let status_color = match zone.status.as_str() {
                            "active" => egui::Color32::from_rgb(46, 204, 113),
                            "pending" => egui::Color32::from_rgb(241, 196, 15),
                            _ => egui::Color32::from_rgb(149, 165, 166),
                        };

                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("●").color(status_color).small());
                            if ui
                                .selectable_label(is_selected, egui::RichText::new(&zone.name))
                                .clicked()
                            {
                                newly_selected = Some(zone.id.clone());
                            }
                        });
                    }
                });
        });

    if let Some(zone_id) = newly_selected {
        if app.active_tab == ActiveTab::Settings {
            app.active_tab = ActiveTab::Overview;
        }
        app.select_zone(zone_id, ctx);
    }
}

fn render_status_bar(app: &CloudboardApp, ctx: &egui::Context) {
    egui::TopBottomPanel::bottom("status_bar").show(ctx, |ui| {
        ui.horizontal(|ui| {
            if app.pending_requests > 0 {
                ui.spinner();
                ui.label(format!("Syncing ({})...", app.pending_requests));
                ui.separator();
            }

            if let Some(status) = &app.status {
                let color = match status.kind {
                    StatusKind::Info => ui.visuals().text_color(),
                    StatusKind::Success => egui::Color32::from_rgb(46, 204, 113),
                    StatusKind::Error => egui::Color32::from_rgb(231, 76, 60),
                };
                ui.label(egui::RichText::new(&status.text).color(color));
            } else {
                ui.label(egui::RichText::new("Ready").weak());
            }
        });
    });
}
