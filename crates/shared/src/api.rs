use crate::errors::{is_session_auth_failure, ApiError, ApiErrorBody};
use crate::types::*;
use serde::de::DeserializeOwned;
use serde::Serialize;
use std::sync::Arc;

/// Transport injected by `patrol-log-platform` (web fetch / native reqwest).
/// `?Send` so wasm `gloo-net` futures work in the browser.
#[async_trait::async_trait(?Send)]
pub trait HttpTransport: Send + Sync {
    async fn send(
        &self,
        method: &str,
        url: &str,
        headers: Vec<(String, String)>,
        body: Option<String>,
    ) -> Result<(u16, String), String>;
}

pub struct ApiClient<T: HttpTransport> {
    transport: T,
    base_url: String,
    get_token: Arc<dyn Fn() -> Option<String> + Send + Sync>,
    on_unauthorized: Arc<dyn Fn() + Send + Sync>,
}

impl<T: HttpTransport + Clone> Clone for ApiClient<T> {
    fn clone(&self) -> Self {
        Self {
            transport: self.transport.clone(),
            base_url: self.base_url.clone(),
            get_token: Arc::clone(&self.get_token),
            on_unauthorized: Arc::clone(&self.on_unauthorized),
        }
    }
}

impl<T: HttpTransport> ApiClient<T> {
    pub fn new(
        transport: T,
        base_url: impl Into<String>,
        get_token: impl Fn() -> Option<String> + Send + Sync + 'static,
        on_unauthorized: impl Fn() + Send + Sync + 'static,
    ) -> Self {
        Self {
            transport,
            base_url: base_url.into().trim_end_matches('/').to_string(),
            get_token: Arc::new(get_token),
            on_unauthorized: Arc::new(on_unauthorized),
        }
    }

    pub fn set_base_url(&mut self, base_url: impl Into<String>) {
        self.base_url = base_url.into().trim_end_matches('/').to_string();
    }

    async fn request<R: DeserializeOwned>(
        &self,
        method: &str,
        path: &str,
        body: Option<impl Serialize>,
    ) -> Result<R, ApiError> {
        let mut headers = vec![("Content-Type".into(), "application/json".into())];
        let token = (self.get_token)();
        if let Some(ref t) = token {
            headers.push(("Authorization".into(), format!("Bearer {t}")));
        }
        let body_str = body
            .map(|b| serde_json::to_string(&b).unwrap_or_else(|_| "{}".into()));
        let url = format!("{}{path}", self.base_url);
        let (status, text) = self
            .transport
            .send(method, &url, headers, body_str)
            .await
            .map_err(|message| ApiError {
                status: 503,
                body: ApiErrorBody {
                    error: "API_UNAVAILABLE".into(),
                    message,
                    details: None,
                },
            })?;

        let parsed: Option<serde_json::Value> = if text.is_empty() {
            None
        } else {
            serde_json::from_str(&text).ok()
        };

        if !(200..300).contains(&status) {
            let err_body = parsed
                .as_ref()
                .and_then(|v| serde_json::from_value::<ApiErrorBody>(v.clone()).ok())
                .unwrap_or_else(|| ApiErrorBody {
                    error: "API_UNAVAILABLE".into(),
                    message: if text.is_empty() {
                        format!("HTTP {status}")
                    } else {
                        text.chars().take(160).collect()
                    },
                    details: None,
                });
            if token.is_some() && is_session_auth_failure(status, Some(err_body.error.as_str())) {
                (self.on_unauthorized)();
            }
            return Err(ApiError {
                status,
                body: err_body,
            });
        }

        if text.is_empty() {
            return serde_json::from_str("null").map_err(|e| ApiError {
                status,
                body: ApiErrorBody {
                    error: "API_UNAVAILABLE".into(),
                    message: e.to_string(),
                    details: None,
                },
            });
        }
        serde_json::from_str(&text).map_err(|e| ApiError {
            status,
            body: ApiErrorBody {
                error: "API_UNAVAILABLE".into(),
                message: e.to_string(),
                details: None,
            },
        })
    }

    async fn request_unit(
        &self,
        method: &str,
        path: &str,
        body: Option<impl Serialize>,
    ) -> Result<(), ApiError> {
        let _: serde_json::Value = self.request(method, path, body).await?;
        Ok(())
    }

    // ── Auth ──────────────────────────────────────────────
    pub async fn login(&self, body: &LoginRequest) -> Result<LoginResponse, ApiError> {
        self.request("POST", "/auth/login", Some(body)).await
    }

    pub async fn resume(&self, body: &ResumeRequest) -> Result<LoginResponse, ApiError> {
        self.request("POST", "/auth/resume", Some(body)).await
    }

    pub async fn logout(&self) -> Result<(), ApiError> {
        self.request_unit("POST", "/auth/logout", None::<()>).await
    }

    pub async fn me(&self) -> Result<PatrollerProfile, ApiError> {
        self.request("GET", "/auth/me", None::<()>).await
    }

    pub async fn change_password(&self, body: &ChangePasswordRequest) -> Result<(), ApiError> {
        self.request_unit("POST", "/auth/change-password", Some(body))
            .await
    }

    // ── Patrols ───────────────────────────────────────────
    pub async fn commence_patrol(
        &self,
        body: &CommencePatrolRequest,
    ) -> Result<ActivePatrolResponse, ApiError> {
        self.request("POST", "/patrols/commence", Some(body)).await
    }

    pub async fn capture_patrol(
        &self,
        body: &CapturePatrolRequest,
    ) -> Result<CapturePatrolResponse, ApiError> {
        self.request("POST", "/patrols/capture", Some(body)).await
    }

    pub async fn active_patrol(&self) -> Result<Option<ActivePatrolResponse>, ApiError> {
        self.request("GET", "/patrols/active/me", None::<()>).await
    }

    pub async fn joinable_patrols(&self) -> Result<ResultsResponse<JoinablePatrolSummary>, ApiError> {
        self.request("GET", "/patrols/active", None::<()>).await
    }

    pub async fn join_patrol(&self, patrol_id: &str) -> Result<ActivePatrolResponse, ApiError> {
        self.request(
            "POST",
            &format!("/patrols/{patrol_id}/join"),
            Some(&serde_json::json!({})),
        )
        .await
    }

    pub async fn my_patrol_stats(
        &self,
        period: StatsPeriod,
    ) -> Result<PatrollerStats, ApiError> {
        self.request(
            "GET",
            &format!("/patrols/stats/me?period={}", period.as_query()),
            None::<()>,
        )
        .await
    }

    pub async fn stand_down(
        &self,
        patrol_id: &str,
        body: &StandDownRequest,
    ) -> Result<StandDownResponse, ApiError> {
        self.request(
            "POST",
            &format!("/patrols/{patrol_id}/stand-down"),
            Some(body),
        )
        .await
    }

    pub async fn stand_down_member(
        &self,
        patrol_id: &str,
        body: &StandDownMemberRequest,
    ) -> Result<ActivePatrolResponse, ApiError> {
        self.request(
            "POST",
            &format!("/patrols/{patrol_id}/members/stand-down"),
            Some(body),
        )
        .await
    }

    pub async fn add_patrol_members(
        &self,
        patrol_id: &str,
        body: &AddPatrolMembersRequest,
    ) -> Result<ActivePatrolResponse, ApiError> {
        self.request(
            "POST",
            &format!("/patrols/{patrol_id}/members"),
            Some(body),
        )
        .await
    }

    pub async fn add_patrol_guest(
        &self,
        patrol_id: &str,
        body: &AddPatrolGuestRequest,
    ) -> Result<ActivePatrolResponse, ApiError> {
        self.request(
            "POST",
            &format!("/patrols/{patrol_id}/guests"),
            Some(body),
        )
        .await
    }

    pub async fn remove_patrol_guest(
        &self,
        patrol_id: &str,
        guest_id: &str,
    ) -> Result<ActivePatrolResponse, ApiError> {
        self.request(
            "DELETE",
            &format!("/patrols/{patrol_id}/guests/{guest_id}"),
            None::<()>,
        )
        .await
    }

    // ── Directory ─────────────────────────────────────────
    pub async fn residents(
        &self,
        q: Option<&str>,
        offset: Option<i64>,
        limit: Option<i64>,
    ) -> Result<ResultsResponse<ResidentRecord>, ApiError> {
        let mut params = vec![];
        if let Some(q) = q.filter(|s| !s.is_empty()) {
            params.push(format!("q={}", urlencoding_lite(q)));
        }
        if let Some(o) = offset {
            params.push(format!("offset={o}"));
        }
        if let Some(l) = limit {
            params.push(format!("limit={l}"));
        }
        let qs = if params.is_empty() {
            String::new()
        } else {
            format!("?{}", params.join("&"))
        };
        self.request("GET", &format!("/directory/residents{qs}"), None::<()>)
            .await
    }

    pub async fn members(
        &self,
        q: Option<&str>,
    ) -> Result<ResultsResponse<MemberRecord>, ApiError> {
        let path = match q.filter(|s| !s.is_empty()) {
            Some(q) => format!("/directory/members?q={}", urlencoding_lite(q)),
            None => "/directory/members".into(),
        };
        self.request("GET", &path, None::<()>).await
    }

    pub async fn emergency_contacts(
        &self,
    ) -> Result<ResultsResponse<EmergencyServiceRecord>, ApiError> {
        self.request("GET", "/directory/emergency-contacts", None::<()>)
            .await
    }

    pub async fn vehicles(&self) -> Result<ResultsResponse<VehicleRecord>, ApiError> {
        self.request("GET", "/vehicles", None::<()>).await
    }

    pub async fn create_own_vehicle(
        &self,
        registration: &str,
        description: Option<&str>,
        last_odometer: Option<f64>,
    ) -> Result<VehicleRecord, ApiError> {
        self.request(
            "POST",
            "/vehicles",
            Some(&serde_json::json!({
                "registration": registration,
                "description": description,
                "last_odometer": last_odometer,
            })),
        )
        .await
    }

    // ── OB / incidents ────────────────────────────────────
    pub async fn ob_meta(&self) -> Result<ObMetaResponse, ApiError> {
        self.request("GET", "/ob/meta", None::<()>).await
    }

    pub async fn lookup_address(&self, q: &str) -> Result<AddressLookupResult, ApiError> {
        self.request(
            "GET",
            &format!("/ob/lookup?q={}", urlencoding_lite(q)),
            None::<()>,
        )
        .await
    }

    pub async fn create_incident(
        &self,
        body: &CreateIncidentRequest,
    ) -> Result<CreateIncidentResponse, ApiError> {
        self.request("POST", "/ob/entries", Some(body)).await
    }

    // ── Admin ─────────────────────────────────────────────
    pub async fn admin_get<R: DeserializeOwned>(&self, path: &str) -> Result<R, ApiError> {
        self.request("GET", path, None::<()>).await
    }

    pub async fn admin_post<B: Serialize, R: DeserializeOwned>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<R, ApiError> {
        self.request("POST", path, Some(body)).await
    }

    pub async fn admin_patch<B: Serialize, R: DeserializeOwned>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<R, ApiError> {
        self.request("PATCH", path, Some(body)).await
    }

    pub async fn admin_delete<R: DeserializeOwned>(&self, path: &str) -> Result<R, ApiError> {
        self.request("DELETE", path, None::<()>).await
    }

    pub async fn dashboard_overview(
        &self,
        period: StatsPeriod,
    ) -> Result<DashboardOverview, ApiError> {
        self.request(
            "GET",
            &format!("/admin/dashboard/overview?period={}", period.as_query()),
            None::<()>,
        )
        .await
    }
}

fn urlencoding_lite(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}
