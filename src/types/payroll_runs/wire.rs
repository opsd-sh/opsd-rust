use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct CreatePayrollRunRequest {
    pub(super) paye_scheme_id: String,
    pub(super) pay_schedule_id: String,
    pub(super) payment_date: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct PayrollRun {
    pub(super) id: String,
    pub(super) paye_scheme_id: String,
    pub(super) pay_schedule_id: String,
    pub(super) payment_date: String,
    #[serde(flatten)]
    pub(super) status: super::PayrollRunStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) payday_has_passed: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) late_reporting_reason: Option<crate::types::LateReportingReason>,
    pub(super) version: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) filing_access: Option<super::FilingAccess>,
    #[serde(
        default,
        with = "time::serde::rfc3339::option",
        skip_serializing_if = "Option::is_none"
    )]
    pub(super) retry_not_before: Option<OffsetDateTime>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) retry_delay_source: Option<String>,
    pub(super) available_actions: Vec<crate::types::SubmissionAction>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) preparation_failure: Option<String>,
    pub(super) revision_id: Option<crate::types::PayrollRevisionId>,
    pub(super) employment_count: u64,
    #[serde(with = "time::serde::rfc3339::option")]
    pub(super) finalized_at: Option<OffsetDateTime>,
    pub(super) finalized_by_user_id: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    pub(super) created_at: OffsetDateTime,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct PayrollRunDetails {
    #[serde(flatten)]
    pub(super) run: PayrollRun,
    pub(super) employment_ids: Vec<String>,
    pub(super) payments: Vec<super::PayrollPayment>,
    pub(super) calculation: Option<super::PayrollCalculation>,
}
