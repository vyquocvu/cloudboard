use crate::api::models::CreateDnsRecord;
use crate::app::CloudboardApp;
use crate::state::StatusKind;
use eframe::egui;
use egui_extras::{Column, TableBuilder};

const RECORD_TYPES: &[&str] = &["A", "AAAA", "CNAME", "TXT", "MX", "NS"];

pub fn render(app: &mut CloudboardApp, ui: &mut egui::Ui, ctx: &egui::Context) {
    let Some(zone_id) = app.selected_zone_id.clone() else {
        return;
    };

    let mut create_payload: Option<CreateDnsRecord> = None;
    let mut toggle_proxy_action: Option<(String, bool)> = None;
    let mut delete_action: Option<String> = None;

    // Add DNS Record form
    egui::CollapsingHeader::new("Add DNS Record")
        .default_open(false)
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                egui::ComboBox::from_id_salt("new_dns_type")
                    .selected_text(&app.new_dns.record_type)
                    .width(70.0)
                    .show_ui(ui, |ui| {
                        for rtype in RECORD_TYPES {
                            ui.selectable_value(
                                &mut app.new_dns.record_type,
                                (*rtype).to_string(),
                                *rtype,
                            );
                        }
                    });

                ui.add(
                    egui::TextEdit::singleline(&mut app.new_dns.name)
                        .hint_text("Name (e.g. @ or api)")
                        .desired_width(180.0),
                );
                ui.add(
                    egui::TextEdit::singleline(&mut app.new_dns.content)
                        .hint_text("Content (IP / target / text)")
                        .desired_width(240.0),
                );

                if app.new_dns.record_type == "MX" {
                    ui.add(
                        egui::TextEdit::singleline(&mut app.new_dns.priority)
                            .hint_text("Priority")
                            .desired_width(60.0),
                    );
                }

                let supports_proxy = matches!(
                    app.new_dns.record_type.as_str(),
                    "A" | "AAAA" | "CNAME"
                );
                if supports_proxy {
                    ui.checkbox(&mut app.new_dns.proxied, "Proxied");
                }

                if ui.button("Create").clicked() {
                    let name = app.new_dns.name.trim().to_string();
                    let content = app.new_dns.content.trim().to_string();
                    if name.is_empty() || content.is_empty() {
                        app.set_status(
                            StatusKind::Error,
                            "DNS record Name and Content are required.",
                        );
                    } else {
                        let priority = if app.new_dns.record_type == "MX" {
                            app.new_dns.priority.trim().parse::<u16>().ok().or(Some(10))
                        } else {
                            None
                        };
                        let comment = if app.new_dns.comment.trim().is_empty() {
                            None
                        } else {
                            Some(app.new_dns.comment.trim().to_string())
                        };
                        create_payload = Some(CreateDnsRecord {
                            record_type: app.new_dns.record_type.clone(),
                            name,
                            content,
                            ttl: app.new_dns.ttl,
                            proxied: supports_proxy && app.new_dns.proxied,
                            priority,
                            comment,
                        });
                    }
                }
            });
        });

    ui.add_space(6.0);

    // Filter bar
    ui.horizontal(|ui| {
        ui.label("Search:");
        ui.add(
            egui::TextEdit::singleline(&mut app.dns_filter)
                .hint_text("Filter by type, name, or content...")
                .desired_width(280.0),
        );
        if ui.button("Reload DNS").clicked() {
            app.fetch_dns_records(&zone_id, ctx);
        }
    });

    ui.add_space(6.0);

    let filter = app.dns_filter.trim().to_lowercase();
    let filtered: Vec<_> = app
        .dns_records
        .iter()
        .filter(|r| {
            filter.is_empty()
                || r.record_type.to_lowercase().contains(&filter)
                || r.name.to_lowercase().contains(&filter)
                || r.content.to_lowercase().contains(&filter)
        })
        .cloned()
        .collect();

    TableBuilder::new(ui)
        .striped(true)
        .resizable(true)
        .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
        .column(Column::initial(65.0).at_least(50.0))
        .column(Column::initial(220.0).at_least(120.0))
        .column(Column::remainder().at_least(180.0))
        .column(Column::initial(110.0).at_least(90.0))
        .column(Column::initial(70.0).at_least(55.0))
        .column(Column::initial(75.0).at_least(65.0))
        .header(24.0, |mut header| {
            header.col(|ui| {
                ui.strong("Type");
            });
            header.col(|ui| {
                ui.strong("Name");
            });
            header.col(|ui| {
                ui.strong("Content");
            });
            header.col(|ui| {
                ui.strong("Proxy");
            });
            header.col(|ui| {
                ui.strong("TTL");
            });
            header.col(|ui| {
                ui.strong("Action");
            });
        })
        .body(|mut body| {
            for record in &filtered {
                body.row(26.0, |mut row| {
                    row.col(|ui| {
                        ui.monospace(&record.record_type);
                    });
                    row.col(|ui| {
                        ui.label(&record.name);
                    });
                    row.col(|ui| {
                        ui.monospace(&record.content);
                    });
                    row.col(|ui| {
                        if record.proxiable {
                            let label = if record.proxied {
                                egui::RichText::new("● Proxied")
                                    .color(egui::Color32::from_rgb(243, 128, 32))
                            } else {
                                egui::RichText::new("○ DNS Only").weak()
                            };
                            if ui.button(label).clicked() {
                                toggle_proxy_action = Some((record.id.clone(), !record.proxied));
                            }
                        } else {
                            ui.label(egui::RichText::new("DNS Only").weak());
                        }
                    });
                    row.col(|ui| {
                        if record.ttl == 1 {
                            ui.label("Auto");
                        } else {
                            ui.label(format!("{}s", record.ttl));
                        }
                    });
                    row.col(|ui| {
                        if ui
                            .button(
                                egui::RichText::new("Delete")
                                    .color(egui::Color32::from_rgb(231, 76, 60)),
                            )
                            .clicked()
                        {
                            delete_action = Some(record.id.clone());
                        }
                    });
                });
            }
        });

    if let Some(payload) = create_payload {
        app.create_dns_record(&zone_id, payload, ctx);
    }
    if let Some((record_id, new_proxied)) = toggle_proxy_action {
        app.toggle_dns_proxy(&zone_id, &record_id, new_proxied, ctx);
    }
    if let Some(record_id) = delete_action {
        app.delete_dns_record(&zone_id, &record_id, ctx);
    }
}
