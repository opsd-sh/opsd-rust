use serde::{Deserialize, Serialize};

use super::{domain::*, wire};
use crate::types::{EmployeeId, ParseError};

/// Request accepted when creating an employee.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(
    try_from = "wire::CreateEmployeeRequest",
    into = "wire::CreateEmployeeRequest"
)]
pub struct CreateEmployeeRequest {
    pub title: Option<String>,
    pub passport_number: Option<String>,
    pub date_of_birth: crate::types::DateOfBirth,
    pub sex: crate::types::EmployeeSex,
    pub address: crate::types::EmployeeAddress,
    pub national_insurance_number: Option<String>,

    pub forenames: EmployeeForenames,
    pub surname: EmployeeSurname,
}

/// Optional comparison performed atomically with an employee update.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum ExpectedNumber {
    #[default]
    Unchecked,
    Missing,
    Value(String),
}

impl ExpectedNumber {
    pub(crate) fn unchecked(&self) -> bool {
        matches!(self, Self::Unchecked)
    }
}

impl Serialize for ExpectedNumber {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Value(value) => serializer.serialize_str(value),
            Self::Missing => serializer.serialize_none(),
            Self::Unchecked => Err(serde::ser::Error::custom("omit unchecked expectations")),
        }
    }
}

impl<'de> Deserialize<'de> for ExpectedNumber {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Ok(Option::<String>::deserialize(d)?.map_or(Self::Missing, Self::Value))
    }
}

/// Change employee details; the server enforces edits allowed by payroll history.
#[derive(Default, Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(
    try_from = "wire::UpdateEmployeeRequest",
    into = "wire::UpdateEmployeeRequest"
)]
pub struct UpdateEmployeeRequest {
    pub expected_passport_number: ExpectedNumber,
    pub expected_national_insurance_number: ExpectedNumber,
    #[serde(
        default,
        skip_serializing_if = "crate::types::FieldUpdate::is_unchanged"
    )]
    pub title: crate::types::FieldUpdate<String>,
    #[serde(
        default,
        skip_serializing_if = "crate::types::FieldUpdate::is_unchanged"
    )]
    pub passport_number: crate::types::FieldUpdate<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_of_birth: Option<crate::types::DateOfBirth>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sex: Option<crate::types::EmployeeSex>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<crate::types::EmployeeAddress>,
    #[serde(
        default,
        skip_serializing_if = "crate::types::FieldUpdate::is_unchanged"
    )]
    pub national_insurance_number: crate::types::FieldUpdate<String>,

    pub forenames: Option<EmployeeForenames>,
    pub surname: Option<EmployeeSurname>,
}

/// Minimal employee identity returned by list, create and update.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(try_from = "wire::EmployeeSummary", into = "wire::EmployeeSummary")]
pub struct EmployeeSummary {
    pub id: EmployeeId,
    pub forenames: EmployeeForenames,
    pub surname: EmployeeSurname,
}

impl TryFrom<wire::EmployeeSummary> for EmployeeSummary {
    type Error = ParseError;
    fn try_from(value: wire::EmployeeSummary) -> Result<Self, Self::Error> {
        Ok(Self {
            id: value.id,
            forenames: EmployeeForenames::parse(value.forenames)?,
            surname: EmployeeSurname::parse(&value.surname)?,
        })
    }
}

impl From<EmployeeSummary> for wire::EmployeeSummary {
    fn from(value: EmployeeSummary) -> Self {
        Self {
            id: value.id,
            forenames: value
                .forenames
                .as_slice()
                .iter()
                .map(ToString::to_string)
                .collect(),
            surname: value.surname.to_string(),
        }
    }
}

/// Identity of the employee created.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(transparent)]
pub struct CreateEmployeeResponse {
    pub employee: EmployeeSummary,
}

/// Identity of the employee after the change.
pub type UpdateEmployeeResponse = CreateEmployeeResponse;

/// Full details returned by an individual employee read.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(try_from = "wire::Employee", into = "wire::Employee")]
pub struct GetEmployeeResponse {
    pub employee: Employee,
}

impl TryFrom<wire::Employee> for GetEmployeeResponse {
    type Error = ParseError;
    fn try_from(value: wire::Employee) -> Result<Self, Self::Error> {
        Ok(Self {
            employee: employee_from_wire(value)?,
        })
    }
}

impl From<GetEmployeeResponse> for wire::Employee {
    fn from(value: GetEmployeeResponse) -> Self {
        employee_into_wire(value.employee)
    }
}

/// Employee names and IDs within a business.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(transparent)]
pub struct ListEmployeesResponse {
    pub employees: Vec<EmployeeSummary>,
}

impl TryFrom<wire::CreateEmployeeRequest> for CreateEmployeeRequest {
    type Error = ParseError;

    fn try_from(value: wire::CreateEmployeeRequest) -> Result<Self, Self::Error> {
        Ok(Self {
            title: value.title,
            passport_number: value.passport_number,
            date_of_birth: value.date_of_birth,
            sex: value.sex,
            address: value.address,
            national_insurance_number: value.national_insurance_number,

            forenames: EmployeeForenames::parse(value.forenames)?,
            surname: EmployeeSurname::parse(&value.surname)?,
        })
    }
}

impl From<CreateEmployeeRequest> for wire::CreateEmployeeRequest {
    fn from(value: CreateEmployeeRequest) -> Self {
        Self {
            title: value.title,
            passport_number: value.passport_number,
            date_of_birth: value.date_of_birth,
            sex: value.sex,
            address: value.address,
            national_insurance_number: value.national_insurance_number,

            forenames: value
                .forenames
                .as_slice()
                .iter()
                .map(ToString::to_string)
                .collect(),
            surname: value.surname.to_string(),
        }
    }
}

impl TryFrom<wire::UpdateEmployeeRequest> for UpdateEmployeeRequest {
    type Error = ParseError;

    fn try_from(value: wire::UpdateEmployeeRequest) -> Result<Self, Self::Error> {
        Ok(Self {
            expected_passport_number: value.expected_passport_number,
            expected_national_insurance_number: value.expected_national_insurance_number,
            title: value.title,
            passport_number: value.passport_number,
            date_of_birth: value.date_of_birth,
            sex: value.sex,
            address: value.address,
            national_insurance_number: value.national_insurance_number,

            forenames: value.forenames.map(EmployeeForenames::parse).transpose()?,
            surname: value
                .surname
                .map(|surname| EmployeeSurname::parse(&surname))
                .transpose()?,
        })
    }
}

impl From<UpdateEmployeeRequest> for wire::UpdateEmployeeRequest {
    fn from(value: UpdateEmployeeRequest) -> Self {
        Self {
            expected_passport_number: value.expected_passport_number,
            expected_national_insurance_number: value.expected_national_insurance_number,
            title: value.title,
            passport_number: value.passport_number,
            date_of_birth: value.date_of_birth,
            sex: value.sex,
            address: value.address,
            national_insurance_number: value.national_insurance_number,

            forenames: value.forenames.map(|forenames| {
                forenames
                    .as_slice()
                    .iter()
                    .map(ToString::to_string)
                    .collect()
            }),
            surname: value.surname.map(|surname| surname.to_string()),
        }
    }
}

fn employee_from_wire(value: wire::Employee) -> Result<Employee, ParseError> {
    Ok(Employee {
        title: value.title,
        passport_number: value.passport_number,
        date_of_birth: value.date_of_birth,
        sex: value.sex,
        address: value.address,
        national_insurance_number: value.national_insurance_number,

        id: EmployeeId::parse(&value.id)?,
        forenames: EmployeeForenames::parse(value.forenames)?,
        surname: EmployeeSurname::parse(&value.surname)?,
        created_at: value.created_at,
    })
}

fn employee_into_wire(value: Employee) -> wire::Employee {
    wire::Employee {
        title: value.title,
        passport_number: value.passport_number,
        date_of_birth: value.date_of_birth,
        sex: value.sex,
        address: value.address,
        national_insurance_number: value.national_insurance_number,

        id: value.id.to_string(),
        forenames: value
            .forenames
            .as_slice()
            .iter()
            .map(ToString::to_string)
            .collect(),
        surname: value.surname.to_string(),
        created_at: value.created_at,
    }
}
