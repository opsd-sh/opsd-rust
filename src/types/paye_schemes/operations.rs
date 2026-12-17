use serde::{Deserialize, Serialize};

use super::{domain::*, wire};
use crate::types::{ParseError, PayeSchemeId};

/// Request accepted when creating a PAYE scheme.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(
    try_from = "wire::CreatePayeSchemeRequest",
    into = "wire::CreatePayeSchemeRequest"
)]
pub struct CreatePayeSchemeRequest {
    pub employer_type: crate::types::EmployerType,
    /// Corporation Tax UTR for a company or Self Assessment UTR for a sole trader.
    pub utr: Option<String>,

    pub name: PayeSchemeName,
    pub employer_reference: EmployerReference,
    pub accounts_office_reference: AccountsOfficeReference,
    pub tax_year_start: i32,
    pub employment_allowance: crate::types::EmploymentAllowance,
}

/// Response returned after creating a PAYE scheme.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(try_from = "wire::PayeScheme", into = "wire::PayeScheme")]
pub struct CreatePayeSchemeResponse {
    pub scheme: PayeScheme,
}

/// Response returned when listing a business's PAYE schemes.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(try_from = "Vec<wire::PayeScheme>", into = "Vec<wire::PayeScheme>")]
pub struct ListPayeSchemesResponse {
    pub schemes: Vec<PayeScheme>,
}

impl TryFrom<wire::CreatePayeSchemeRequest> for CreatePayeSchemeRequest {
    type Error = ParseError;

    fn try_from(value: wire::CreatePayeSchemeRequest) -> Result<Self, Self::Error> {
        Ok(Self {
            employer_type: value.employer_type,
            utr: value.utr,
            tax_year_start: value.tax_year_start,
            employment_allowance: value.employment_allowance,
            name: PayeSchemeName::parse(&value.name)?,
            employer_reference: EmployerReference::parse(&value.employer_reference)?,
            accounts_office_reference: AccountsOfficeReference::parse(
                &value.accounts_office_reference,
            )?,
        })
    }
}

impl From<CreatePayeSchemeRequest> for wire::CreatePayeSchemeRequest {
    fn from(value: CreatePayeSchemeRequest) -> Self {
        Self {
            employer_type: value.employer_type,
            utr: value.utr,
            tax_year_start: value.tax_year_start,
            employment_allowance: value.employment_allowance,
            name: value.name.to_string(),
            employer_reference: value.employer_reference.to_string(),
            accounts_office_reference: value.accounts_office_reference.to_string(),
        }
    }
}

fn scheme_from_wire(value: wire::PayeScheme) -> Result<PayeScheme, ParseError> {
    Ok(PayeScheme {
        employer_type: value.employer_type,
        utr: value.utr,
        rollover_generation: value.rollover_generation,
        id: PayeSchemeId::parse(&value.id)?,
        name: PayeSchemeName::parse(&value.name)?,
        employer_reference: EmployerReference::parse(&value.employer_reference)?,
        accounts_office_reference: AccountsOfficeReference::parse(
            &value.accounts_office_reference,
        )?,
        tax_year_start: value.tax_year_start,
        employment_allowance: value.employment_allowance,
        created_at: value.created_at,
    })
}

fn scheme_into_wire(value: PayeScheme) -> wire::PayeScheme {
    wire::PayeScheme {
        employer_type: value.employer_type,
        utr: value.utr,
        rollover_generation: value.rollover_generation,
        id: value.id.to_string(),
        name: value.name.to_string(),
        employer_reference: value.employer_reference.to_string(),
        accounts_office_reference: value.accounts_office_reference.to_string(),
        tax_year_start: value.tax_year_start,
        employment_allowance: value.employment_allowance,
        created_at: value.created_at,
    }
}

impl TryFrom<wire::PayeScheme> for CreatePayeSchemeResponse {
    type Error = ParseError;

    fn try_from(value: wire::PayeScheme) -> Result<Self, Self::Error> {
        Ok(Self {
            scheme: scheme_from_wire(value)?,
        })
    }
}

impl From<CreatePayeSchemeResponse> for wire::PayeScheme {
    fn from(value: CreatePayeSchemeResponse) -> Self {
        scheme_into_wire(value.scheme)
    }
}

impl TryFrom<Vec<wire::PayeScheme>> for ListPayeSchemesResponse {
    type Error = ParseError;

    fn try_from(values: Vec<wire::PayeScheme>) -> Result<Self, Self::Error> {
        Ok(Self {
            schemes: values
                .into_iter()
                .map(scheme_from_wire)
                .collect::<Result<_, _>>()?,
        })
    }
}

impl From<ListPayeSchemesResponse> for Vec<wire::PayeScheme> {
    fn from(value: ListPayeSchemesResponse) -> Self {
        value.schemes.into_iter().map(scheme_into_wire).collect()
    }
}

/// A partial change to a scheme. Use the generation returned by the last review.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(
    try_from = "wire::UpdatePayeSchemeRequest",
    into = "wire::UpdatePayeSchemeRequest"
)]
pub struct UpdatePayeSchemeRequest {
    pub expected_generation: u64,
    pub name: Option<PayeSchemeName>,
    pub employer_type: Option<crate::types::EmployerType>,
    pub employer_reference: Option<EmployerReference>,
    pub accounts_office_reference: Option<AccountsOfficeReference>,
    pub employment_allowance: Option<crate::types::EmploymentAllowance>,
    /// A type change with a saved UTR requires an explicit replacement or clear.
    pub utr: crate::types::FieldUpdate<String>,
}

impl UpdatePayeSchemeRequest {
    pub fn new(expected_generation: u64) -> Self {
        Self {
            expected_generation,
            name: None,
            employer_type: None,
            employer_reference: None,
            accounts_office_reference: None,
            employment_allowance: None,
            utr: crate::types::FieldUpdate::Unchanged,
        }
    }
}

impl From<UpdatePayeSchemeRequest> for wire::UpdatePayeSchemeRequest {
    fn from(patch: UpdatePayeSchemeRequest) -> Self {
        Self {
            expected_generation: patch.expected_generation,
            name: patch.name.map(|v| v.to_string()),
            employer_type: patch.employer_type,
            employer_reference: patch.employer_reference.map(|v| v.to_string()),
            accounts_office_reference: patch.accounts_office_reference.map(|v| v.to_string()),
            employment_allowance: patch.employment_allowance,
            utr: patch.utr,
        }
    }
}

impl TryFrom<wire::UpdatePayeSchemeRequest> for UpdatePayeSchemeRequest {
    type Error = ParseError;
    fn try_from(patch: wire::UpdatePayeSchemeRequest) -> Result<Self, ParseError> {
        Ok(Self {
            expected_generation: patch.expected_generation,
            name: patch
                .name
                .as_deref()
                .map(PayeSchemeName::parse)
                .transpose()?,
            employer_type: patch.employer_type,
            employer_reference: patch
                .employer_reference
                .as_deref()
                .map(EmployerReference::parse)
                .transpose()?,
            accounts_office_reference: patch
                .accounts_office_reference
                .as_deref()
                .map(AccountsOfficeReference::parse)
                .transpose()?,
            employment_allowance: patch.employment_allowance,
            utr: patch.utr,
        })
    }
}

/// The same complete scheme representation is returned after creation and editing.
pub type UpdatePayeSchemeResponse = CreatePayeSchemeResponse;
