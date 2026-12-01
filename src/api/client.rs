use crate::api::models::{
    CfResponse, CreateDnsRecord, DeleteDnsRecordResult, DnsRecord, PatchDnsRecordProxy,
    PurgeCacheResult, PurgeEverythingPayload, PurgeFilesPayload, TokenVerifyResult,
    UpdateZoneSetting, Zone, ZoneSettingValue,
};
use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION, CONTENT_TYPE};
use serde::de::DeserializeOwned;
use thiserror::Error;

const BASE_URL: &str = "https://api.cloudflare.com/client/v4";

#[derive(Debug, Error)]
pub enum ApiError {
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),
    #[error("Invalid API token header")]
    InvalidToken,
    #[error("Cloudflare API error: {0}")]
    Cloudflare(String),
    #[error("Empty result returned by Cloudflare API")]
    EmptyResult,
}

#[derive(Clone)]
pub struct CloudflareClient {
    http: reqwest::Client,
}

impl CloudflareClient {
    pub fn new(api_token: &str) -> Result<Self, ApiError> {
        let mut headers = HeaderMap::new();
        let bearer = format!("Bearer {}", api_token.trim());
        let auth_val = HeaderValue::from_str(&bearer).map_err(|_| ApiError::InvalidToken)?;
        headers.insert(AUTHORIZATION, auth_val);
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));

        let http = reqwest::Client::builder()
            .default_headers(headers)
            .user_agent("cloudboard/0.1.0")
            .build()?;

        Ok(Self { http })
    }

    async fn parse_response<T: DeserializeOwned>(
        resp: reqwest::Response,
    ) -> Result<T, ApiError> {
        let status = resp.status();
        let envelope: CfResponse<T> = resp.json().await?;
        if !envelope.success || !status.is_success() {
            let msg = if envelope.errors.is_empty() {
                format!("HTTP {status}")
            } else {
                envelope
                    .errors
                    .iter()
                    .map(|e| format!("[{}] {}", e.code, e.message))
                    .collect::<Vec<_>>()
                    .join("; ")
            };
            return Err(ApiError::Cloudflare(msg));
        }
        envelope.result.ok_or(ApiError::EmptyResult)
    }

    pub async fn verify_token(&self) -> Result<TokenVerifyResult, ApiError> {
        let resp = self
            .http
            .get(format!("{BASE_URL}/user/tokens/verify"))
            .send()
            .await?;
        Self::parse_response(resp).await
    }

    pub async fn list_zones(&self) -> Result<Vec<Zone>, ApiError> {
        let resp = self
            .http
            .get(format!("{BASE_URL}/zones?per_page=50&order=name&direction=asc"))
            .send()
            .await?;
        Self::parse_response(resp).await
    }

    pub async fn list_dns_records(&self, zone_id: &str) -> Result<Vec<DnsRecord>, ApiError> {
        let resp = self
            .http
            .get(format!(
                "{BASE_URL}/zones/{zone_id}/dns_records?per_page=100&order=type&direction=asc"
            ))
            .send()
            .await?;
        Self::parse_response(resp).await
    }

    pub async fn create_dns_record(
        &self,
        zone_id: &str,
        payload: &CreateDnsRecord,
    ) -> Result<DnsRecord, ApiError> {
        let resp = self
            .http
            .post(format!("{BASE_URL}/zones/{zone_id}/dns_records"))
            .json(payload)
            .send()
            .await?;
        Self::parse_response(resp).await
    }

    pub async fn toggle_dns_proxy(
        &self,
        zone_id: &str,
        record_id: &str,
        proxied: bool,
    ) -> Result<DnsRecord, ApiError> {
        let resp = self
            .http
            .patch(format!("{BASE_URL}/zones/{zone_id}/dns_records/{record_id}"))
            .json(&PatchDnsRecordProxy { proxied })
            .send()
            .await?;
        Self::parse_response(resp).await
    }

    pub async fn delete_dns_record(
        &self,
        zone_id: &str,
        record_id: &str,
    ) -> Result<DeleteDnsRecordResult, ApiError> {
        let resp = self
            .http
            .delete(format!("{BASE_URL}/zones/{zone_id}/dns_records/{record_id}"))
            .send()
            .await?;
        Self::parse_response(resp).await
    }

    pub async fn get_development_mode(&self, zone_id: &str) -> Result<bool, ApiError> {
        let resp = self
            .http
            .get(format!("{BASE_URL}/zones/{zone_id}/settings/development_mode"))
            .send()
            .await?;
        let setting: ZoneSettingValue = Self::parse_response(resp).await?;
        Ok(setting.value.as_str() == Some("on"))
    }

    pub async fn set_development_mode(
        &self,
        zone_id: &str,
        enabled: bool,
    ) -> Result<bool, ApiError> {
        let value = if enabled { "on" } else { "off" }.to_string();
        let resp = self
            .http
            .patch(format!("{BASE_URL}/zones/{zone_id}/settings/development_mode"))
            .json(&UpdateZoneSetting { value })
            .send()
            .await?;
        let setting: ZoneSettingValue = Self::parse_response(resp).await?;
        Ok(setting.value.as_str() == Some("on"))
    }

    pub async fn purge_everything(&self, zone_id: &str) -> Result<PurgeCacheResult, ApiError> {
        let resp = self
            .http
            .post(format!("{BASE_URL}/zones/{zone_id}/purge_cache"))
            .json(&PurgeEverythingPayload {
                purge_everything: true,
            })
            .send()
            .await?;
        Self::parse_response(resp).await
    }

    pub async fn purge_urls(
        &self,
        zone_id: &str,
        files: Vec<String>,
    ) -> Result<PurgeCacheResult, ApiError> {
        let resp = self
            .http
            .post(format!("{BASE_URL}/zones/{zone_id}/purge_cache"))
            .json(&PurgeFilesPayload { files })
            .send()
            .await?;
        Self::parse_response(resp).await
    }
}
