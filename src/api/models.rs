use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize)]
pub struct CfResponse<T> {
    pub success: bool,
    #[serde(default)]
    pub errors: Vec<CfApiError>,
    pub result: Option<T>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CfApiError {
    pub code: i64,
    pub message: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TokenVerifyResult {
    pub id: String,
    pub status: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ZonePlan {
    pub name: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Zone {
    pub id: String,
    pub name: String,
    pub status: String,
    #[serde(default)]
    pub paused: bool,
    #[serde(default)]
    pub name_servers: Vec<String>,
    pub plan: Option<ZonePlan>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DnsRecord {
    pub id: String,
    #[serde(rename = "type")]
    pub record_type: String,
    pub name: String,
    pub content: String,
    #[serde(default)]
    pub proxied: bool,
    #[serde(default)]
    pub proxiable: bool,
    #[serde(default = "default_ttl")]
    pub ttl: u32,
    #[serde(default)]
    pub comment: Option<String>,
}

fn default_ttl() -> u32 {
    1
}

#[derive(Debug, Clone, Serialize)]
pub struct CreateDnsRecord {
    #[serde(rename = "type")]
    pub record_type: String,
    pub name: String,
    pub content: String,
    pub ttl: u32,
    pub proxied: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub priority: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PatchDnsRecordProxy {
    pub proxied: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DeleteDnsRecordResult {
    pub id: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ZoneSettingValue {
    pub id: String,
    pub value: serde_json::Value,
}

#[derive(Debug, Clone, Serialize)]
pub struct UpdateZoneSetting {
    pub value: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct PurgeEverythingPayload {
    pub purge_everything: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct PurgeFilesPayload {
    pub files: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PurgeCacheResult {
    pub id: String,
}
