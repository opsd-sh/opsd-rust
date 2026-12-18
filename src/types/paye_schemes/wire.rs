use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct CreatePayeSchemeRequest {
    pub(super) employer_type: crate::types::EmployerType,
    pub(super) utr: Option<String>,

    pub(super) name: String,
    pub(super) employer_reference: String,
    pub(super) accounts_office_reference: String,
    pub(super) tax_year_start: i32,
    pub(super) employment_allowance: crate::types::EmploymentAllowance,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct PayeScheme {
    pub(super) employer_type: crate::types::EmployerType,
    pub(super) utr: Option<String>,
    pub(super) rollover_generation: u64,

    pub(super) id: String,
    pub(super) name: String,
    pub(super) employer_reference: String,
    pub(super) accounts_office_reference: String,
    pub(super) tax_year_start: Option<i32>,
    pub(super) employment_allowance: Option<crate::types::EmploymentAllowance>,
    #[serde(with = "time::serde::rfc3339")]
    pub(super) created_at: OffsetDateTime,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct UpdatePayeSchemeRequest {
    pub expected_generation: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub employer_type: Option<crate::types::EmployerType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub employer_reference: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accounts_office_reference: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub employment_allowance: Option<crate::types::EmploymentAllowance>,
    #[serde(
        default,
        skip_serializing_if = "crate::types::FieldUpdate::is_unchanged"
    )]
    pub utr: crate::types::FieldUpdate<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct PayeSchemeSummary {
    pub(super) id: crate::types::PayeSchemeId,
    pub(super) name: String,
    pub(super) employer_type: crate::types::EmployerType,
    pub(super) rollover_generation: u64,
    pub(super) tax_year_start: Option<i32>,
    pub(super) employment_allowance: Option<crate::types::EmploymentAllowance>,
    #[serde(with = "time::serde::rfc3339")]
    pub(super) created_at: OffsetDateTime,
}
