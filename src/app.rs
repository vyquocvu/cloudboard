use crate::api::client::CloudflareClient;
use crate::api::models::{CreateDnsRecord, DnsRecord, Zone};
use crate::config::AppConfig;
use crate::state::{ActiveTab, AppEvent, NewDnsForm, StatusKind, StatusMessage};
use crate::ui;
use eframe::egui;
use std::sync::mpsc::{self, Receiver, Sender};
use tokio::runtime::Runtime;

pub struct CloudboardApp {
    pub rt: Runtime,
    pub tx: Sender<AppEvent>,
    pub rx: Receiver<AppEvent>,

    pub config: AppConfig,
    pub token_input: String,
    pub token_verified: Option<String>,

    pub active_tab: ActiveTab,
    pub zone_filter: String,
    pub zones: Vec<Zone>,
    pub selected_zone_id: Option<String>,

    pub dns_filter: String,
    pub dns_records: Vec<DnsRecord>,
    pub new_dns: NewDnsForm,

    pub dev_mode_enabled: Option<bool>,
    pub purge_urls_input: String,
    pub confirm_purge_all: bool,

    pub pending_requests: usize,
    pub status: Option<StatusMessage>,
}

impl CloudboardApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let config = AppConfig::load();
        if config.dark_mode {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
        } else {
            cc.egui_ctx.set_visuals(egui::Visuals::light());
        }

        let rt = Runtime::new().expect("Failed to initialize Tokio runtime");
        let (tx, rx) = mpsc::channel();
        let has_token = !config.api_token.trim().is_empty();
        let token_input = config.api_token.clone();

        let mut app = Self {
            rt,
            tx,
            rx,
            config,
            token_input,
            token_verified: None,
            active_tab: if has_token {
                ActiveTab::Overview
            } else {
                ActiveTab::Settings
            },
            zone_filter: String::new(),
            zones: Vec::new(),
            selected_zone_id: None,
            dns_filter: String::new(),
            dns_records: Vec::new(),
            new_dns: NewDnsForm::default(),
            dev_mode_enabled: None,
            purge_urls_input: String::new(),
            confirm_purge_all: false,
            pending_requests: 0,
            status: None,
        };

        if has_token {
            app.fetch_zones(&cc.egui_ctx);
        }

        app
    }

    pub fn selected_zone(&self) -> Option<&Zone> {
        let id = self.selected_zone_id.as_deref()?;
        self.zones.iter().find(|z| z.id == id)
    }

    pub fn set_status(&mut self, kind: StatusKind, text: impl Into<String>) {
        self.status = Some(StatusMessage {
            kind,
            text: text.into(),
        });
    }

    fn build_client(&mut self) -> Option<CloudflareClient> {
        if self.config.api_token.trim().is_empty() {
            self.set_status(
                StatusKind::Error,
                "API Token is empty. Add your scoped Cloudflare API Token in Settings.",
            );
            return None;
        }
        match CloudflareClient::new(&self.config.api_token) {
            Ok(client) => Some(client),
            Err(err) => {
                self.set_status(StatusKind::Error, err.to_string());
                None
            }
        }
    }

    pub fn verify_token(&mut self, ctx: &egui::Context) {
        self.config.api_token = self.token_input.trim().to_string();
        let Some(client) = self.build_client() else {
            return;
        };
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        self.pending_requests += 1;
        self.rt.spawn(async move {
            let res = client.verify_token().await.map_err(|e| e.to_string());
            let _ = tx.send(AppEvent::TokenVerified(res));
            ctx.request_repaint();
        });
    }

    pub fn fetch_zones(&mut self, ctx: &egui::Context) {
        let Some(client) = self.build_client() else {
            return;
        };
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        self.pending_requests += 1;
        self.rt.spawn(async move {
            let res = client.list_zones().await.map_err(|e| e.to_string());
            let _ = tx.send(AppEvent::ZonesLoaded(res));
            ctx.request_repaint();
        });
    }

    pub fn select_zone(&mut self, zone_id: String, ctx: &egui::Context) {
        self.selected_zone_id = Some(zone_id.clone());
        self.dns_records.clear();
        self.dev_mode_enabled = None;
        self.confirm_purge_all = false;
        self.fetch_dns_records(&zone_id, ctx);
        self.fetch_dev_mode(&zone_id, ctx);
    }

    pub fn fetch_dns_records(&mut self, zone_id: &str, ctx: &egui::Context) {
        let Some(client) = self.build_client() else {
            return;
        };
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        let zone_id = zone_id.to_string();
        self.pending_requests += 1;
        self.rt.spawn(async move {
            let res = client
                .list_dns_records(&zone_id)
                .await
                .map_err(|e| e.to_string());
            let _ = tx.send(AppEvent::DnsLoaded {
                zone_id,
                result: res,
            });
            ctx.request_repaint();
        });
    }

    pub fn create_dns_record(&mut self, zone_id: &str, payload: CreateDnsRecord, ctx: &egui::Context) {
        let Some(client) = self.build_client() else {
            return;
        };
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        let zone_id = zone_id.to_string();
        self.pending_requests += 1;
        self.rt.spawn(async move {
            let res = client
                .create_dns_record(&zone_id, &payload)
                .await
                .map_err(|e| e.to_string());
            let _ = tx.send(AppEvent::DnsCreated {
                zone_id,
                result: res,
            });
            ctx.request_repaint();
        });
    }

    pub fn toggle_dns_proxy(
        &mut self,
        zone_id: &str,
        record_id: &str,
        proxied: bool,
        ctx: &egui::Context,
    ) {
        let Some(client) = self.build_client() else {
            return;
        };
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        let zone_id = zone_id.to_string();
        let record_id = record_id.to_string();
        self.pending_requests += 1;
        self.rt.spawn(async move {
            let res = client
                .toggle_dns_proxy(&zone_id, &record_id, proxied)
                .await
                .map_err(|e| e.to_string());
            let _ = tx.send(AppEvent::DnsUpdated {
                zone_id,
                result: res,
            });
            ctx.request_repaint();
        });
    }

    pub fn delete_dns_record(&mut self, zone_id: &str, record_id: &str, ctx: &egui::Context) {
        let Some(client) = self.build_client() else {
            return;
        };
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        let zone_id = zone_id.to_string();
        let record_id = record_id.to_string();
        self.pending_requests += 1;
        self.rt.spawn(async move {
            let res = client
                .delete_dns_record(&zone_id, &record_id)
                .await
                .map(|_| ())
                .map_err(|e| e.to_string());
            let _ = tx.send(AppEvent::DnsDeleted {
                zone_id,
                record_id,
                result: res,
            });
            ctx.request_repaint();
        });
    }

    pub fn fetch_dev_mode(&mut self, zone_id: &str, ctx: &egui::Context) {
        let Some(client) = self.build_client() else {
            return;
        };
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        let zone_id = zone_id.to_string();
        self.pending_requests += 1;
        self.rt.spawn(async move {
            let res = client
                .get_development_mode(&zone_id)
                .await
                .map_err(|e| e.to_string());
            let _ = tx.send(AppEvent::DevModeLoaded {
                zone_id,
                result: res,
            });
            ctx.request_repaint();
        });
    }

    pub fn set_dev_mode(&mut self, zone_id: &str, enabled: bool, ctx: &egui::Context) {
        let Some(client) = self.build_client() else {
            return;
        };
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        let zone_id = zone_id.to_string();
        self.pending_requests += 1;
        self.rt.spawn(async move {
            let res = client
                .set_development_mode(&zone_id, enabled)
                .await
                .map_err(|e| e.to_string());
            let _ = tx.send(AppEvent::DevModeUpdated {
                zone_id,
                result: res,
            });
            ctx.request_repaint();
        });
    }

    pub fn purge_everything(&mut self, zone_id: &str, ctx: &egui::Context) {
        let Some(client) = self.build_client() else {
            return;
        };
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        let zone_id = zone_id.to_string();
        self.pending_requests += 1;
        self.rt.spawn(async move {
            let res = client
                .purge_everything(&zone_id)
                .await
                .map(|_| ())
                .map_err(|e| e.to_string());
            let _ = tx.send(AppEvent::CachePurged {
                zone_id,
                summary: "Purged entire cache".to_string(),
                result: res,
            });
            ctx.request_repaint();
        });
    }

    pub fn purge_urls(&mut self, zone_id: &str, urls: Vec<String>, ctx: &egui::Context) {
        let Some(client) = self.build_client() else {
            return;
        };
        let count = urls.len();
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        let zone_id = zone_id.to_string();
        self.pending_requests += 1;
        self.rt.spawn(async move {
            let res = client
                .purge_urls(&zone_id, urls)
                .await
                .map(|_| ())
                .map_err(|e| e.to_string());
            let _ = tx.send(AppEvent::CachePurged {
                zone_id,
                summary: format!("Purged {count} URL(s)"),
                result: res,
            });
            ctx.request_repaint();
        });
    }

    fn drain_events(&mut self, ctx: &egui::Context) {
        while let Ok(event) = self.rx.try_recv() {
            self.pending_requests = self.pending_requests.saturating_sub(1);
            match event {
                AppEvent::TokenVerified(Ok(res)) => {
                    self.token_verified = Some(format!("{} ({})", res.status, res.id));
                    self.set_status(StatusKind::Success, "API token verified successfully.");
                    self.fetch_zones(ctx);
                }
                AppEvent::TokenVerified(Err(err)) => {
                    self.token_verified = None;
                    self.set_status(StatusKind::Error, format!("Token verification failed: {err}"));
                }
                AppEvent::ZonesLoaded(Ok(zones)) => {
                    let count = zones.len();
                    self.zones = zones;
                    if self.selected_zone_id.is_none() {
                        if let Some(first_id) = self.zones.first().map(|z| z.id.clone()) {
                            self.select_zone(first_id, ctx);
                        }
                    }
                    self.set_status(StatusKind::Success, format!("Loaded {count} zone(s)."));
                }
                AppEvent::ZonesLoaded(Err(err)) => {
                    self.set_status(StatusKind::Error, format!("Failed to load zones: {err}"));
                }
                AppEvent::DnsLoaded { zone_id, result } => {
                    if self.selected_zone_id.as_deref() == Some(&zone_id) {
                        match result {
                            Ok(records) => {
                                let count = records.len();
                                self.dns_records = records;
                                self.set_status(
                                    StatusKind::Info,
                                    format!("Loaded {count} DNS record(s)."),
                                );
                            }
                            Err(err) => {
                                self.set_status(
                                    StatusKind::Error,
                                    format!("Failed to load DNS records: {err}"),
                                );
                            }
                        }
                    }
                }
                AppEvent::DnsCreated { zone_id, result } => {
                    if self.selected_zone_id.as_deref() == Some(&zone_id) {
                        match result {
                            Ok(record) => {
                                self.set_status(
                                    StatusKind::Success,
                                    format!("Created {} record '{}'.", record.record_type, record.name),
                                );
                                self.dns_records.push(record);
                                self.new_dns.name.clear();
                                self.new_dns.content.clear();
                                self.new_dns.comment.clear();
                            }
                            Err(err) => {
                                self.set_status(
                                    StatusKind::Error,
                                    format!("Failed to create DNS record: {err}"),
                                );
                            }
                        }
                    }
                }
                AppEvent::DnsUpdated { zone_id, result } => {
                    if self.selected_zone_id.as_deref() == Some(&zone_id) {
                        match result {
                            Ok(updated) => {
                                if let Some(existing) =
                                    self.dns_records.iter_mut().find(|r| r.id == updated.id)
                                {
                                    *existing = updated.clone();
                                }
                                self.set_status(
                                    StatusKind::Success,
                                    format!(
                                        "Updated proxy for '{}' to {}.",
                                        updated.name,
                                        if updated.proxied { "Proxied" } else { "DNS Only" }
                                    ),
                                );
                            }
                            Err(err) => {
                                self.set_status(
                                    StatusKind::Error,
                                    format!("Failed to update DNS record: {err}"),
                                );
                            }
                        }
                    }
                }
                AppEvent::DnsDeleted {
                    zone_id,
                    record_id,
                    result,
                } => {
                    if self.selected_zone_id.as_deref() == Some(&zone_id) {
                        match result {
                            Ok(()) => {
                                self.dns_records.retain(|r| r.id != record_id);
                                self.set_status(StatusKind::Success, "DNS record deleted.");
                            }
                            Err(err) => {
                                self.set_status(
                                    StatusKind::Error,
                                    format!("Failed to delete DNS record: {err}"),
                                );
                            }
                        }
                    }
                }
                AppEvent::DevModeLoaded { zone_id, result } => {
                    if self.selected_zone_id.as_deref() == Some(&zone_id) {
                        match result {
                            Ok(val) => self.dev_mode_enabled = Some(val),
                            Err(_) => self.dev_mode_enabled = None,
                        }
                    }
                }
                AppEvent::DevModeUpdated { zone_id, result } => {
                    if self.selected_zone_id.as_deref() == Some(&zone_id) {
                        match result {
                            Ok(val) => {
                                self.dev_mode_enabled = Some(val);
                                self.set_status(
                                    StatusKind::Success,
                                    format!(
                                        "Development Mode turned {}.",
                                        if val { "ON" } else { "OFF" }
                                    ),
                                );
                            }
                            Err(err) => {
                                self.set_status(
                                    StatusKind::Error,
                                    format!("Failed to update Development Mode: {err}"),
                                );
                            }
                        }
                    }
                }
                AppEvent::CachePurged {
                    zone_id,
                    summary,
                    result,
                } => {
                    if self.selected_zone_id.as_deref() == Some(&zone_id) {
                        match result {
                            Ok(()) => {
                                self.confirm_purge_all = false;
                                self.set_status(StatusKind::Success, summary);
                            }
                            Err(err) => {
                                self.set_status(
                                    StatusKind::Error,
                                    format!("Cache purge failed: {err}"),
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}

impl eframe::App for CloudboardApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.drain_events(ctx);
        ui::render_app(self, ctx);
    }
}
