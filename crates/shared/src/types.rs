use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AccessLevel {
    CallCentreAgent,
    Patroller,
    SectorLead,
    Admin,
    SystemAdmin,
}

impl AccessLevel {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::CallCentreAgent => "call_centre_agent",
            Self::Patroller => "patroller",
            Self::SectorLead => "sector_lead",
            Self::Admin => "admin",
            Self::SystemAdmin => "system_admin",
        }
    }

    pub fn is_ops(self) -> bool {
        matches!(
            self,
            Self::SystemAdmin | Self::Admin | Self::SectorLead | Self::CallCentreAgent
        )
    }

    pub fn is_system_admin(self) -> bool {
        matches!(self, Self::SystemAdmin)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PatrolType {
    Foot,
    Vehicle,
    Static,
    SectorMonitoring,
    Ops,
    Responding,
}

impl PatrolType {
    pub fn requires_vehicle(self) -> bool {
        matches!(
            self,
            Self::Vehicle | Self::SectorMonitoring | Self::Ops | Self::Responding
        )
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Foot => "Foot",
            Self::Vehicle => "Vehicle",
            Self::Static => "Static",
            Self::SectorMonitoring => "Sector monitoring",
            Self::Ops => "OPS",
            Self::Responding => "Responding",
        }
    }

    pub fn all() -> &'static [PatrolType] {
        &[
            Self::Foot,
            Self::Vehicle,
            Self::Static,
            Self::SectorMonitoring,
            Self::Ops,
            Self::Responding,
        ]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PatrolState {
    Active,
    StoodDown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PatrolRole {
    Primary,
    Joined,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StandDownReason {
    ShiftEnd,
    Emergency,
    VehicleIssue,
    Personal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ServiceType {
    Police,
    Ambulance,
    Fire,
    ArmedResponse,
    Hospital,
    OpsRoom,
    Vet,
    Tow,
    PoisonControl,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StatsPeriod {
    Today,
    #[serde(rename = "7d")]
    D7,
    #[serde(rename = "30d")]
    D30,
    Month,
    All,
    Custom,
}

impl StatsPeriod {
    pub fn as_query(self) -> &'static str {
        match self {
            Self::Today => "today",
            Self::D7 => "7d",
            Self::D30 => "30d",
            Self::Month => "month",
            Self::All => "all",
            Self::Custom => "custom",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginRequest {
    pub call_sign: String,
    pub password: String,
    pub device_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginResponse {
    pub device_token: String,
    pub patroller: PatrollerProfile,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatrollerProfile {
    pub patroller_id: String,
    pub call_sign: String,
    pub name: String,
    pub access_level: AccessLevel,
    pub organization: String,
    pub sector: String,
    pub province: String,
    pub cpf_id: String,
    pub sector_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResumeRequest {
    pub device_token: String,
    pub device_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommencePatrolRequest {
    pub joined_patroller_call_signs: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guest_names: Option<Vec<String>>,
    pub patrol_type: PatrolType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub patrol_vehicle: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub odometer_start: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivePatrolGuest {
    pub id: String,
    pub display_name: String,
    #[serde(default)]
    pub note: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JoinedPatroller {
    pub call_sign: String,
    pub name: String,
    pub start_time: String,
    #[serde(default)]
    pub end_time: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivePatrolResponse {
    pub patrol_id: String,
    pub primary_patroller_call_sign: String,
    pub joined_patrollers: Vec<JoinedPatroller>,
    #[serde(default)]
    pub guests: Vec<ActivePatrolGuest>,
    pub patrol_type: PatrolType,
    #[serde(default)]
    pub patrol_vehicle: Option<String>,
    #[serde(default)]
    pub odometer_start: Option<f64>,
    pub start_time: String,
    pub sars_compliant: bool,
    pub state: PatrolState,
    pub my_role: PatrolRole,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StandDownRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub odometer_end: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub distance_km: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<StandDownReason>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StandDownResponse {
    pub patrol_id: String,
    pub end_time: String,
    #[serde(default)]
    pub distance_km: Option<f64>,
    pub sars_compliant: bool,
    pub record_seal_hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CapturePatrolRequest {
    pub patrol_type: PatrolType,
    pub start_time: String,
    pub end_time: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub distance_km: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub patrol_vehicle: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<StandDownReason>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guest_names: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CapturePatrolResponse {
    pub patrol_id: String,
    pub start_time: String,
    pub end_time: String,
    pub distance_km: f64,
    pub patrol_type: PatrolType,
    pub sars_compliant: bool,
    pub record_seal_hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JoinablePatrolSummary {
    pub patrol_id: String,
    pub primary_patroller_call_sign: String,
    pub primary_patroller_name: String,
    pub patrol_type: PatrolType,
    #[serde(default)]
    pub vehicle_registration: Option<String>,
    pub start_time: String,
    pub joined_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddPatrolGuestRequest {
    pub display_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddPatrolMembersRequest {
    pub call_signs: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StandDownMemberRequest {
    pub call_sign: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResidentRecord {
    pub resident_id: String,
    pub name: String,
    pub phone: String,
    pub address: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NextOfKinRecord {
    pub name: String,
    pub relationship: String,
    pub phone: String,
    #[serde(default)]
    pub alternate_phone: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemberRecord {
    pub member_id: String,
    pub name: String,
    pub call_sign: String,
    pub phone: String,
    pub address: String,
    pub sector: String,
    pub access_level: AccessLevel,
    pub is_on_duty: bool,
    #[serde(default)]
    pub next_of_kin: Vec<NextOfKinRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmergencyServiceRecord {
    pub service_id: String,
    pub name: String,
    pub service_type: ServiceType,
    pub primary_number: String,
    #[serde(default)]
    pub secondary_number: Option<String>,
    #[serde(default)]
    pub address: Option<String>,
    pub priority: i64,
    pub verified_at: String,
    pub sensitive: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VehicleRecord {
    pub id: String,
    pub registration: String,
    pub description: Option<String>,
    pub last_odometer: f64,
    pub status: String,
    pub sector_id: Option<String>,
    pub cpf_id: String,
    #[serde(default)]
    pub patroller_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatrollerStats {
    pub period: StatsPeriod,
    #[serde(rename = "periodStart", alias = "period_start")]
    pub period_start: String,
    #[serde(rename = "totalKm", alias = "total_km")]
    pub total_km: f64,
    #[serde(rename = "totalHours", alias = "total_hours")]
    pub total_hours: f64,
    #[serde(rename = "completedPatrols", alias = "completed_patrols")]
    pub completed_patrols: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateIncidentRequest {
    pub category: String,
    pub type_keys: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phase: Option<String>,
    pub date: String,
    pub time: String,
    pub suburb_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub street: Option<String>,
    pub description: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attendance: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub received_from: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateIncidentResponse {
    pub ob_number: String,
    pub danger_level: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObSuburb {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub aliases: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObMetaResponse {
    pub suburbs: Vec<ObSuburb>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddressLookupHit {
    pub address: String,
    pub ob_number: String,
    pub status: String,
    pub occurred_at: String,
    #[serde(default)]
    pub last_seen: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddressLookupResult {
    #[serde(default)]
    pub vehicles: Vec<serde_json::Value>,
    #[serde(default)]
    pub persons: Vec<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardKpis {
    pub total_km: f64,
    pub total_hours: f64,
    pub completed_patrols: i64,
    pub active_patrols: i64,
    pub unique_members: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardMemberStats {
    pub patroller_id: String,
    pub call_sign: String,
    pub name: String,
    pub patrol_count: i64,
    pub hours: f64,
    pub km: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardOverview {
    pub period: StatsPeriod,
    pub period_start: String,
    pub period_end: String,
    pub kpis: DashboardKpis,
    #[serde(default)]
    pub members: Vec<DashboardMemberStats>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChangePasswordRequest {
    pub current_password: String,
    pub new_password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OkResponse {
    pub ok: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResultsResponse<T> {
    pub results: Vec<T>,
    #[serde(default)]
    pub has_more: Option<bool>,
    #[serde(default)]
    pub next_offset: Option<i64>,
}
