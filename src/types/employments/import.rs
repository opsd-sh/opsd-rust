//! A continuing job and its balances from the previous payroll system.
use crate::types::{
    EmployeeId, EmploymentDate, EmploymentNiMethod, NiCategory, NonNegativePence,
    NormalWeeklyHoursBand, PayScheduleId, PayeSchemeId, PostgraduateLoan, StudentLoan,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImportEmploymentRequest {
    pub employee_id: EmployeeId,
    pub paye_scheme_id: PayeSchemeId,
    pub pay_schedule_id: PayScheduleId,
    pub monthly_gross_pay_pence: NonNegativePence,
    pub start_date: EmploymentDate,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ni_method: Option<EmploymentNiMethod>,
    pub ni_category: NiCategory,
    pub normal_weekly_hours_band: NormalWeeklyHoursBand,
    pub student_loan: StudentLoan,
    pub postgraduate_loan: PostgraduateLoan,
    pub payroll_import: PayrollImport,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PayrollImport {
    #[serde(flatten)]
    pub payroll_id: ImportPayrollId,
    /// Use the same UUID on every attempt of one import. Required for a generated payroll ID.
    #[serde(
        default,
        deserialize_with = "supplied",
        skip_serializing_if = "Option::is_none"
    )]
    pub idempotency_key: Option<uuid::Uuid>,
    pub tax_year_start: i32,
    /// Payday covered by the latest accepted figures for this employment.
    pub last_payment_date: EmploymentDate,
    pub tax_code: String,
    pub tax_treatment: ImportedTaxTreatment,
    /// This employment's year-to-date amounts, in pence.
    pub gross_pay_pence: i64,
    pub taxable_pay_pence: i64,
    pub income_tax_pence: i64,
    pub net_pay_pence: i64,
    /// Figures for the single NI category supplied on the employment.
    pub ni: ImportedNi,
    /// Required when the old software paid this director under AL this year.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub director_history: Option<DirectorHistory>,
}

/// How a continuing employment will be identified on its next payroll submission.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub enum ImportPayrollId {
    /// Exact ID reported by the previous software, including any leading zeros.
    #[serde(rename = "payroll_id")]
    Previous(String),
    /// Use the new Opsd employment's ID when no previous payroll ID is available.
    #[serde(rename = "generate_payroll_id", with = "generate_payroll_id")]
    Generate,
}

// The API represents this choice as the literal `"generate_payroll_id": true`.
mod generate_payroll_id {
    use serde::{Deserialize, Deserializer, Serializer, de::Error};

    pub fn serialize<S: Serializer>(serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_bool(true)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<(), D::Error> {
        if bool::deserialize(deserializer)? {
            Ok(())
        } else {
            Err(D::Error::custom("generate_payroll_id must be true"))
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(tag = "basis", rename_all = "snake_case", deny_unknown_fields)]
pub enum ImportedTaxTreatment {
    Cumulative {
        previous_employment_taxable_pay_pence: i64,
        previous_employment_tax_paid_pence: i64,
    },
    NonCumulative {},
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ImportedNi {
    pub gross_earnings_pence: i64,
    pub employee_ni_pence: i64,
    pub employer_ni_pence: i64,
    pub at_lel_pence: i64,
    pub above_lel_to_pt_pence: i64,
    pub above_pt_to_uel_pence: i64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DirectorHistory {
    pub appointment_week_reported: bool,
    pub annual_assessment_applied: bool,
    /// This year's NI figures from paydays before appointment.
    pub before_appointment: ImportedNi,
}

/// External payroll balances for one employment.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct PayrollImportOpening {
    pub tax_year_start: i32,
    pub payroll_id: String,
    pub last_payment_date: EmploymentDate,
    pub gross_pay_pence: i64,
    pub taxable_pay_pence: i64,
    pub income_tax_pence: i64,
    pub net_pay_pence: i64,
    pub ni: ImportedNi,
    pub director_history: Option<DirectorHistory>,
}

/// Supply the fields to correct. An explicit null clears director history.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PayrollImportAmendment {
    #[serde(
        default,
        deserialize_with = "supplied",
        skip_serializing_if = "Option::is_none"
    )]
    pub payroll_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "supplied",
        skip_serializing_if = "Option::is_none"
    )]
    pub last_payment_date: Option<EmploymentDate>,
    #[serde(
        default,
        deserialize_with = "supplied",
        skip_serializing_if = "Option::is_none"
    )]
    pub gross_pay_pence: Option<i64>,
    #[serde(
        default,
        deserialize_with = "supplied",
        skip_serializing_if = "Option::is_none"
    )]
    pub taxable_pay_pence: Option<i64>,
    #[serde(
        default,
        deserialize_with = "supplied",
        skip_serializing_if = "Option::is_none"
    )]
    pub income_tax_pence: Option<i64>,
    #[serde(
        default,
        deserialize_with = "supplied",
        skip_serializing_if = "Option::is_none"
    )]
    pub net_pay_pence: Option<i64>,
    #[serde(
        default,
        deserialize_with = "supplied",
        skip_serializing_if = "Option::is_none"
    )]
    pub ni: Option<ImportedNi>,
    #[serde(
        default,
        deserialize_with = "supplied",
        skip_serializing_if = "Option::is_none"
    )]
    pub director_history: Option<Option<DirectorHistory>>,
}

fn supplied<'de, T: Deserialize<'de>, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<T>, D::Error> {
    T::deserialize(d).map(Some)
}

#[cfg(all(test, feature = "client"))]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    fn import_with(fields: Value) -> Value {
        let mut import = json!({
            "tax_year_start":2026, "last_payment_date":"2026-10-30", "tax_code":"BR",
            "tax_treatment":{"basis":"non_cumulative"}, "gross_pay_pence":0, "taxable_pay_pence":0,
            "income_tax_pence":0, "net_pay_pence":0, "ni":ImportedNi::default()
        });
        import
            .as_object_mut()
            .unwrap()
            .extend(fields.as_object().unwrap().clone());
        import
    }

    #[test]
    fn import_payroll_id_choices_round_trip_with_the_original_key() {
        let key = "941aa24f-3dfd-4c9a-9265-e5e6ca94889e";
        for fields in [
            json!({"payroll_id":"00042"}),
            json!({"payroll_id":"00042","idempotency_key":key}),
            json!({"generate_payroll_id":true,"idempotency_key":key}),
        ] {
            let input = import_with(fields);
            let import: PayrollImport = serde_json::from_value(input.clone()).unwrap();
            assert_eq!(serde_json::to_value(import).unwrap(), input);
        }
    }

    #[test]
    fn invalid_import_id_choices_are_rejected() {
        for fields in [
            json!({}),
            json!({"generate_payroll_id":false}),
            json!({"generate_payroll_id":null}),
            json!({"payroll_id":"00042","generate_payroll_id":true}),
            json!({"payroll_id":"00042","idempotency_key":"invalid"}),
            json!({"payroll_id":"00042","idempotency_key":null}),
            json!({"payroll_id":"00042","misspelt_field":true}),
        ] {
            assert!(
                serde_json::from_value::<PayrollImport>(import_with(fields.clone())).is_err(),
                "{fields}"
            );
        }
    }
}
