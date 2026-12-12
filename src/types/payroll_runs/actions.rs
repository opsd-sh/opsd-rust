use crate::types::HmrcPassword;
use serde::{Deserialize, Serialize};
/// Finalise and submit a draft or reopened run. Read its state afterwards;
/// returning successfully does not establish HMRC business acceptance.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FinalizePayrollRunRequest {
    /// IRmark returned with the filing calculation approved by the caller.
    pub expected_irmark: String,
    pub expected_version: u64,
    pub sender_id: String,
    pub password: HmrcPassword,
}
pub type RetryPayrollRunRequest = crate::types::RetrySubmissionRequest;
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub enum ResumePayrollRunRequest {
    Polling {
        expected_version: u64,
    },
    Reconciliation {
        expected_version: u64,
        password: HmrcPassword,
    },
}
