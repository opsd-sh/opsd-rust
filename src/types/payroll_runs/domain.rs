use std::{fmt, str::FromStr};

use time::{Date, Month, OffsetDateTime};

use crate::types::{EmploymentId, ParseError, PayeSchemeId, PayrollRunId, UserId};

/// Contractual date on which employees in a payroll run are paid.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct PayrollPaymentDate(Date);

impl PayrollPaymentDate {
    pub fn parse(value: &str) -> Result<Self, ParseError> {
        let invalid = || ParseError::new("payment date must be a valid date in YYYY-MM-DD format");
        let bytes = value.as_bytes();
        if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
            return Err(invalid());
        }
        let year = value
            .get(0..4)
            .ok_or_else(invalid)?
            .parse()
            .map_err(|_| invalid())?;
        let month = value
            .get(5..7)
            .ok_or_else(invalid)?
            .parse::<u8>()
            .map_err(|_| invalid())?;
        let day = value
            .get(8..10)
            .ok_or_else(invalid)?
            .parse()
            .map_err(|_| invalid())?;
        let month = Month::try_from(month).map_err(|_| invalid())?;
        Date::from_calendar_date(year, month, day)
            .map(Self)
            .map_err(|_| invalid())
    }

    pub const fn from_date(value: Date) -> Self {
        Self(value)
    }

    pub const fn as_date(self) -> Date {
        self.0
    }
}

impl TryFrom<String> for PayrollPaymentDate {
    type Error = ParseError;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::parse(&value)
    }
}
impl From<PayrollPaymentDate> for String {
    fn from(value: PayrollPaymentDate) -> Self {
        value.to_string()
    }
}
impl FromStr for PayrollPaymentDate {
    type Err = ParseError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::parse(value)
    }
}

impl fmt::Display for PayrollPaymentDate {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

/// Durable payroll lifecycle. Finalized does not mean HMRC has accepted it.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum PayrollRunStatus {
    Draft,
    Reopened,
    Cancelled,
    Accepted,
    Finalized {
        submission: crate::types::SubmissionProgress,
    },
}
/// Billing entitlement and suspension at the time the run was read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct FilingAccess {
    pub agreement_covers_filing: bool,
    pub suspended: bool,
}
/// Payroll run for a PAYE scheme and contractual payment date.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PayrollRun {
    pub id: PayrollRunId,
    pub paye_scheme_id: PayeSchemeId,
    pub pay_schedule_id: crate::types::PayScheduleId,
    pub payment_date: PayrollPaymentDate,
    /// UK calendar comparison when the server read the run. Older servers omit it.
    pub payday_has_passed: Option<bool>,
    pub late_reporting_reason: Option<crate::types::LateReportingReason>,
    pub status: PayrollRunStatus,
    pub version: u64,
    /// Older servers omit filing access.
    pub filing_access: Option<FilingAccess>,
    /// Earliest filing time when a reopened run is still subject to a retry delay.
    pub retry_not_before: Option<OffsetDateTime>,
    /// `hmrc` when the reopened run's deadline is known to come from HMRC.
    pub retry_delay_source: Option<String>,
    pub available_actions: Vec<crate::types::SubmissionAction>,
    pub preparation_failure: Option<String>,
    pub revision_id: Option<crate::types::PayrollRevisionId>,
    pub employment_count: u64,
    pub finalized_at: Option<OffsetDateTime>,
    pub finalized_by_user_id: Option<UserId>,
    pub created_at: OffsetDateTime,
}

/// Payroll run together with its captured employment identifiers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PayrollRunDetails {
    pub run: PayrollRun,
    pub employment_ids: Vec<EmploymentId>,
    pub payments: Vec<super::PayrollPayment>,
    pub calculation: Option<super::PayrollCalculation>,
}

#[cfg(test)]
mod tests {
    use super::PayrollPaymentDate;

    #[test]
    fn payment_dates_require_valid_iso_calendar_dates() {
        assert_eq!(
            PayrollPaymentDate::parse("2026-09-30").unwrap().to_string(),
            "2026-09-30"
        );
        assert!(PayrollPaymentDate::parse("2026-02-29").is_err());
        assert!(PayrollPaymentDate::parse("30-09-2026").is_err());
    }
}
