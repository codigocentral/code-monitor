//! Optional HTTP push client for forwarding periodic audit snapshots.
//!
//! When `[push]` is enabled, `monitor-server` sends each completed
//! [`AuditReport`] to the configured ingest endpoint (compatible with
//! `POST /api/v1/ingest` in `code-monitor-web`) using `X-Ingest-Token`
//! authentication. This allows agents behind NAT to report without exposing
//! inbound ports.

use anyhow::Result;
use chrono::{DateTime, Utc};
use reqwest::header::{HeaderValue, CONTENT_TYPE};
use serde::{Deserialize, Serialize};
use std::time::Duration;
use sysinfo::SystemExt;

use crate::audit::AuditReport;
use crate::config::{validate_push_url, PushConfig};

/// HTTP header carrying the per-tenant ingest token.
pub const INGEST_TOKEN_HEADER: &str = "X-Ingest-Token";

const USER_AGENT: &str = concat!("monitor-server/", env!("CARGO_PKG_VERSION"));

/// JSON payload sent to `POST /api/v1/ingest`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PushPayload {
    pub host_name: String,
    pub version: String,
    pub audit_up: bool,
    pub completed_at: i64,
    pub recorded_at: String,
    pub duration_seconds: f64,
    pub snapshot: shared::findings::HostSnapshot,
    pub findings: Vec<shared::findings::Finding>,
}

impl PushPayload {
    /// Build a push payload from a completed [`AuditReport`].
    pub fn from_report(report: &AuditReport, configured_host_name: Option<&str>) -> Self {
        let host_name = resolve_host_name(configured_host_name, &report.snapshot);
        let recorded_at = DateTime::<Utc>::from_timestamp(report.completed_at, 0)
            .unwrap_or_else(Utc::now)
            .to_rfc3339();

        Self {
            host_name,
            version: env!("CARGO_PKG_VERSION").to_string(),
            audit_up: true,
            completed_at: report.completed_at,
            recorded_at,
            duration_seconds: report.duration_seconds,
            snapshot: report.snapshot.clone(),
            findings: report.findings.clone(),
        }
    }
}

fn resolve_host_name(
    configured: Option<&str>,
    snapshot: &shared::findings::HostSnapshot,
) -> String {
    if let Some(name) = configured.map(str::trim).filter(|s| !s.is_empty()) {
        return name.to_string();
    }
    if let Some(name) = snapshot
        .system
        .as_ref()
        .map(|s| s.hostname.trim())
        .filter(|s| !s.is_empty())
    {
        return name.to_string();
    }
    if let Some(name) = sysinfo::System::new()
        .host_name()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
    {
        return name;
    }
    "unknown".to_string()
}

/// Remove userinfo, query parameters, and fragments before logging a URL.
fn sanitize_url(url: &reqwest::Url) -> String {
    let host = url.host_str().unwrap_or("unknown");
    match url.port() {
        Some(port) => format!("{}://{}:{}{}", url.scheme(), host, port, url.path()),
        None => format!("{}://{}{}", url.scheme(), host, url.path()),
    }
}

fn redact_token(message: &str, token: &str) -> String {
    if token.is_empty() {
        return message.to_string();
    }
    message.replace(token, "[REDACTED]")
}

/// Authenticated HTTP client that pushes completed audit reports.
#[derive(Clone)]
pub struct PushClient {
    http: reqwest::Client,
    url: reqwest::Url,
    sanitized_url: String,
    token: String,
    token_header: HeaderValue,
    host_name: Option<String>,
    timeout: Duration,
}

impl std::fmt::Debug for PushClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PushClient")
            .field("url", &self.sanitized_url)
            .field("token", &"[REDACTED]")
            .field("host_name", &self.host_name)
            .field("timeout", &self.timeout)
            .finish()
    }
}

impl PushClient {
    /// Construct a [`PushClient`] from `[push]` configuration.
    ///
    /// Returns `Ok(None)` when push mode is disabled.
    pub fn from_config(cfg: &PushConfig) -> Result<Option<Self>> {
        if !cfg.enabled {
            return Ok(None);
        }

        let url = cfg
            .url
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| anyhow::anyhow!("push.url must be configured when push.enabled=true"))?;

        let token = cfg
            .token
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| {
                anyhow::anyhow!(
                    "push.token (or CODE_MONITOR_PUSH_TOKEN) must be configured when push.enabled=true"
                )
            })?;

        let host_name = cfg
            .host_name
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToOwned::to_owned);

        let timeout = Duration::from_secs(cfg.timeout_seconds.max(1));

        Self::new(url, token, host_name, timeout).map(Some)
    }

    /// Construct a [`PushClient`] with explicit parameters.
    pub fn new(
        url: &str,
        token: &str,
        host_name: Option<String>,
        timeout: Duration,
    ) -> Result<Self> {
        let parsed_url = validate_push_url(url)?;
        let token_trimmed = token.trim();
        if token_trimmed.is_empty() {
            anyhow::bail!("push token must not be empty");
        }
        if timeout.is_zero() {
            anyhow::bail!("push timeout must be greater than zero");
        }

        let mut token_header = HeaderValue::from_str(token_trimmed)
            .map_err(|_| anyhow::anyhow!("push token contains invalid HTTP header characters"))?;
        token_header.set_sensitive(true);

        let http = reqwest::Client::builder()
            .timeout(timeout)
            .user_agent(USER_AGENT)
            .build()
            .map_err(|e| anyhow::anyhow!("failed to initialize HTTP push client: {e}"))?;

        let sanitized_url = sanitize_url(&parsed_url);

        Ok(Self {
            http,
            url: parsed_url,
            sanitized_url,
            token: token_trimmed.to_string(),
            token_header,
            host_name: host_name
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty()),
            timeout,
        })
    }

    /// Safe URL representation (without query parameters or userinfo) for logs.
    pub fn sanitized_url(&self) -> &str {
        &self.sanitized_url
    }

    /// Send a single completed audit report to the configured ingest endpoint.
    ///
    /// Never panics and never includes the authentication token in returned errors.
    #[cfg_attr(all(test, feature = "unit-doubles"), allow(dead_code))]
    pub async fn send_report(&self, report: &AuditReport) -> Result<()> {
        let payload = PushPayload::from_report(report, self.host_name.as_deref());

        let response = self
            .http
            .post(self.url.clone())
            .header(INGEST_TOKEN_HEADER, self.token_header.clone())
            .header(CONTENT_TYPE, HeaderValue::from_static("application/json"))
            .json(&payload)
            .send()
            .await
            .map_err(|err| {
                if err.is_timeout() {
                    anyhow::anyhow!(
                        "push to {} timed out after {:.2}s",
                        self.sanitized_url,
                        self.timeout.as_secs_f64()
                    )
                } else {
                    let detail = redact_token(&err.without_url().to_string(), &self.token);
                    anyhow::anyhow!("push to {} failed: {}", self.sanitized_url, detail)
                }
            })?;

        let status = response.status();
        if !status.is_success() {
            anyhow::bail!(
                "push to {} rejected with HTTP {}",
                self.sanitized_url,
                status
            );
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::extract::State;
    use axum::http::{HeaderMap, StatusCode};
    use axum::routing::post;
    use axum::{Json, Router};
    use shared::findings::HostSnapshot;
    use shared::types::{
        BindScope, ContainerInfo, DiskInfo, ListeningPortInfo, MemoryPressure, SwapInfo, SystemInfo,
    };
    use std::sync::{Arc, Mutex};
    use tokio::net::TcpListener;

    #[derive(Clone, Default)]
    struct CapturedRequest {
        ingest_token: Option<String>,
        content_type: Option<String>,
        body: Option<serde_json::Value>,
    }

    fn sample_report() -> AuditReport {
        let now = chrono::DateTime::parse_from_rfc3339("2026-10-29T12:00:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let snapshot = HostSnapshot {
            system: Some(SystemInfo {
                hostname: "snapshot-host-01".to_string(),
                os: "Linux".to_string(),
                kernel_version: "6.8".to_string(),
                uptime_seconds: 3600,
                cpu_count: 4,
                cpu_usage_percent: 37.5,
                memory_total_bytes: 8 * (1 << 30),
                memory_used_bytes: 4 * (1 << 30),
                memory_available_bytes: 4 * (1 << 30),
                disk_info: vec![DiskInfo {
                    device: "/dev/sda1".to_string(),
                    mount_point: "/".to_string(),
                    filesystem_type: "ext4".to_string(),
                    total_bytes: 100_000,
                    used_bytes: 42_000,
                    available_bytes: 58_000,
                    usage_percent: 42.0,
                }],
                timestamp: now,
                swap: SwapInfo {
                    total_bytes: 2 * (1 << 30),
                    used_bytes: 128 * (1 << 20),
                    in_pages_per_sec: 0.0,
                    out_pages_per_sec: 0.0,
                },
                memory_pressure: Some(MemoryPressure {
                    some_avg60: 1.5,
                    full_avg60: 0.2,
                    full_total_seconds: 1.0,
                }),
            }),
            containers: Some(vec![ContainerInfo {
                id: "c1".to_string(),
                name: "web".to_string(),
                image: "nginx:1.27".to_string(),
                status: "Up 1 hour".to_string(),
                state: "running".to_string(),
                health: "healthy".to_string(),
                cpu_percent: 1.2,
                memory_usage_bytes: 64 * (1 << 20),
                memory_limit_bytes: 512 * (1 << 20),
                memory_percent: Some(12.5),
                restart_count: 0,
                network_rx_bytes: 0,
                network_tx_bytes: 0,
                networks: vec![],
                memory_limit_set: true,
                health_detail: None,
                swap_bytes: Some(0),
                image_version: None,
            }]),
            ports: Some(vec![ListeningPortInfo {
                address: "0.0.0.0".to_string(),
                port: 5432,
                protocol: "tcp".to_string(),
                bind_scope: BindScope::AllInterfaces,
                pid: Some(123),
                process_name: "postgres".to_string(),
                sensitive: true,
            }]),
            ..Default::default()
        };

        AuditReport::new(snapshot, now, 0.42)
    }

    async fn spawn_test_server(app: Router) -> (String, tokio::task::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let handle = tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        (format!("http://{addr}/api/v1/ingest"), handle)
    }

    #[tokio::test]
    async fn push_success_sends_expected_headers_and_ingest_payload() {
        let captured = Arc::new(Mutex::new(CapturedRequest::default()));
        let state = captured.clone();

        let app = Router::new()
            .route(
                "/api/v1/ingest",
                post(
                    |State(store): State<Arc<Mutex<CapturedRequest>>>,
                     headers: HeaderMap,
                     Json(body): Json<serde_json::Value>| async move {
                        let mut slot = store.lock().unwrap();
                        slot.ingest_token = headers
                            .get(INGEST_TOKEN_HEADER)
                            .and_then(|v| v.to_str().ok())
                            .map(ToOwned::to_owned);
                        slot.content_type = headers
                            .get(CONTENT_TYPE)
                            .and_then(|v| v.to_str().ok())
                            .map(ToOwned::to_owned);
                        slot.body = Some(body);
                        (
                            StatusCode::OK,
                            Json(serde_json::json!({ "status": "online" })),
                        )
                    },
                ),
            )
            .with_state(state);

        let (url, server_handle) = spawn_test_server(app).await;
        let report = sample_report();

        let client = PushClient::new(
            &url,
            "cm_ing_test_token_value",
            Some("edge-node-01".to_string()),
            Duration::from_secs(5),
        )
        .unwrap();

        client.send_report(&report).await.unwrap();
        server_handle.abort();

        let req = captured.lock().unwrap().clone();
        assert_eq!(req.ingest_token.as_deref(), Some("cm_ing_test_token_value"));
        assert_eq!(req.content_type.as_deref(), Some("application/json"));

        let body = req.body.expect("request body should be captured");
        assert_eq!(body["host_name"], "edge-node-01");
        assert_eq!(body["version"], env!("CARGO_PKG_VERSION"));
        assert_eq!(body["audit_up"], true);
        assert_eq!(body["completed_at"], report.completed_at);
        assert_eq!(body["recorded_at"], "2026-10-29T12:00:00+00:00");
        assert_eq!(body["duration_seconds"], 0.42);
        assert_eq!(body["snapshot"]["system"]["hostname"], "snapshot-host-01");
        assert_eq!(body["snapshot"]["system"]["cpu_usage_percent"], 37.5);
        assert_eq!(body["snapshot"]["containers"][0]["state"], "running");
        assert_eq!(body["findings"][0]["check"], "datastore_exposed");
        assert_eq!(body["findings"][0]["severity"], "warning");
        assert_eq!(body["findings"][0]["target"], "0.0.0.0:5432");
        assert!(body["findings"][0]["guidance"]["why_en"].as_str().is_some());
    }

    #[test]
    fn push_payload_host_name_precedence_uses_config_then_snapshot_then_os() {
        let report = sample_report();

        let explicit = PushPayload::from_report(&report, Some("custom-host"));
        assert_eq!(explicit.host_name, "custom-host");

        let from_snapshot = PushPayload::from_report(&report, None);
        assert_eq!(from_snapshot.host_name, "snapshot-host-01");

        let mut no_system = report.clone();
        no_system.snapshot.system = None;
        let from_os = PushPayload::from_report(&no_system, None);
        assert!(!from_os.host_name.trim().is_empty());
    }

    #[tokio::test]
    async fn push_http_errors_return_clean_error_without_leaking_token() {
        let secret_token = "super-sensitive-ingest-token-never-log-me";
        let report = sample_report();

        for status in [
            StatusCode::UNAUTHORIZED,
            StatusCode::FORBIDDEN,
            StatusCode::INTERNAL_SERVER_ERROR,
        ] {
            let token_echo = secret_token.to_string();
            let app = Router::new().route(
                "/api/v1/ingest",
                post(move || {
                    let body = format!("rejected token={token_echo}");
                    async move { (status, body) }
                }),
            );

            let (url, server_handle) = spawn_test_server(app).await;
            let client = PushClient::new(
                &url,
                secret_token,
                Some("node-1".to_string()),
                Duration::from_secs(5),
            )
            .unwrap();

            let err = client
                .send_report(&report)
                .await
                .expect_err("non-2xx status must return Err");
            server_handle.abort();

            let msg = err.to_string();
            assert!(
                msg.contains(&status.as_u16().to_string()),
                "error should mention HTTP status {status}: {msg}"
            );
            assert!(
                !msg.contains(secret_token),
                "error message must never leak the token: {msg}"
            );
        }
    }

    #[tokio::test]
    async fn push_timeout_returns_clean_error_without_leaking_token() {
        let secret_token = "timeout-secret-token-xyz";
        let app = Router::new().route(
            "/api/v1/ingest",
            post(|| async {
                tokio::time::sleep(Duration::from_millis(500)).await;
                StatusCode::OK
            }),
        );

        let (url, server_handle) = spawn_test_server(app).await;
        let client = PushClient::new(
            &url,
            secret_token,
            Some("slow-node".to_string()),
            Duration::from_millis(80),
        )
        .unwrap();

        let err = client
            .send_report(&sample_report())
            .await
            .expect_err("slow server must trigger timeout");
        server_handle.abort();

        let msg = err.to_string();
        assert!(msg.contains("timed out"), "unexpected error: {msg}");
        assert!(
            !msg.contains(secret_token),
            "timeout error must never leak the token: {msg}"
        );
    }

    #[test]
    fn push_client_validation_and_redaction() {
        // Disabled config yields Ok(None) even without url/token.
        assert!(PushClient::from_config(&PushConfig::default())
            .unwrap()
            .is_none());

        // Enabled config without url or token returns Err.
        let missing_url = PushConfig {
            enabled: true,
            token: Some("secret-tok".to_string()),
            ..Default::default()
        };
        assert!(PushClient::from_config(&missing_url).is_err());

        let missing_token = PushConfig {
            enabled: true,
            url: Some("https://ingest.example/api/v1/ingest".to_string()),
            ..Default::default()
        };
        assert!(PushClient::from_config(&missing_token).is_err());

        // Non-http(s) URLs are rejected.
        assert!(PushClient::new(
            "ftp://ingest.example/upload",
            "tok",
            None,
            Duration::from_secs(5)
        )
        .is_err());
        assert!(
            PushClient::new("file:///etc/passwd", "tok", None, Duration::from_secs(5)).is_err()
        );

        // Header-unsafe token is rejected without leaking the token.
        let bad_token = "bad-secret\r\ninjected";
        let err = PushClient::new(
            "https://ingest.example/api/v1/ingest",
            bad_token,
            None,
            Duration::from_secs(5),
        )
        .unwrap_err()
        .to_string();
        assert!(!err.contains("bad-secret"));

        // Valid client sanitizes query strings and redacts token in Debug.
        let client = PushClient::new(
            "https://ingest.example:8443/api/v1/ingest?secret=1",
            "live-secret-token",
            Some("node-a".to_string()),
            Duration::from_secs(10),
        )
        .unwrap();
        assert_eq!(
            client.sanitized_url(),
            "https://ingest.example:8443/api/v1/ingest"
        );
        let debug_out = format!("{client:?}");
        assert!(!debug_out.contains("live-secret-token"));
        assert!(!debug_out.contains("secret=1"));
        assert!(debug_out.contains("[REDACTED]"));
    }
}
