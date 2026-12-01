use crate::api::models::{DnsRecord, TokenVerifyResult, Zone};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveTab {
    Overview,
    Dns,
    Cache,
    Settings,
}

#[derive(Debug, Clone)]
pub enum StatusKind {
    Info,
    Success,
    Error,
}

#[derive(Debug, Clone)]
pub struct StatusMessage {
    pub kind: StatusKind,
    pub text: String,
}

#[derive(Debug)]
pub enum AppEvent {
    TokenVerified(Result<TokenVerifyResult, String>),
    ZonesLoaded(Result<Vec<Zone>, String>),
    DnsLoaded {
        zone_id: String,
        result: Result<Vec<DnsRecord>, String>,
    },
    DnsCreated {
        zone_id: String,
        result: Result<DnsRecord, String>,
    },
    DnsUpdated {
        zone_id: String,
        result: Result<DnsRecord, String>,
    },
    DnsDeleted {
        zone_id: String,
        record_id: String,
        result: Result<(), String>,
    },
    DevModeLoaded {
        zone_id: String,
        result: Result<bool, String>,
    },
    DevModeUpdated {
        zone_id: String,
        result: Result<bool, String>,
    },
    CachePurged {
        zone_id: String,
        summary: String,
        result: Result<(), String>,
    },
}

#[derive(Debug, Clone)]
pub struct NewDnsForm {
    pub record_type: String,
    pub name: String,
    pub content: String,
    pub ttl: u32,
    pub proxied: bool,
    pub priority: String,
    pub comment: String,
}

impl Default for NewDnsForm {
    fn default() -> Self {
        Self {
            record_type: "A".to_string(),
            name: String::new(),
            content: String::new(),
            ttl: 1,
            proxied: true,
            priority: "10".to_string(),
            comment: String::new(),
        }
    }
}
