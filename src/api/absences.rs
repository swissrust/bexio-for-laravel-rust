//! Absences.
//!
//! Written by `tools/generate.py` from bexio's API description. Don't edit it by hand.

#![allow(clippy::too_many_arguments, unused_imports)]

use crate::client::{Payload, json_payload, segment};
use crate::{Bexio, Result, lenient};
use laravel::http::Method;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The operations on absences. Get it with [`Bexio::absences`].
#[derive(Debug, Clone)]
pub struct Absences {
    pub(crate) bexio: Bexio,
}

impl Absences {
    /// Retrieving absences of employee for given year
    ///
    /// `GET /4.0/payroll/employees/{employeeId}/absences`
    ///
    /// Scopes: `payroll_absence_show`.
    pub async fn list(&self, employee_id: &str, params: &ListParams) -> Result<AbsenceList> {
        let path = format!(
            "/4.0/payroll/employees/{employee_id}/absences",
            employee_id = segment(employee_id)
        );
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Create absence for employee
    ///
    /// `POST /4.0/payroll/employees/{employeeId}/absences`
    ///
    /// Scopes: `payroll_absence_edit`.
    pub async fn create(&self, employee_id: &str, body: &AbsenceInput) -> Result<Absence> {
        let path = format!(
            "/4.0/payroll/employees/{employee_id}/absences",
            employee_id = segment(employee_id)
        );
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Retrieving absence for employee with given absence id
    ///
    /// `GET /4.0/payroll/employees/{employeeId}/absences/{absenceId}`
    ///
    /// Scopes: `payroll_absence_show`.
    pub async fn show(&self, employee_id: &str, absence_id: &str) -> Result<Absence> {
        let path = format!(
            "/4.0/payroll/employees/{employee_id}/absences/{absence_id}",
            employee_id = segment(employee_id),
            absence_id = segment(absence_id)
        );
        self.bexio
            .json(Method::GET, &path, &[], Payload::None)
            .await
    }

    /// Updating existing absence
    ///
    /// `PUT /4.0/payroll/employees/{employeeId}/absences/{absenceId}`
    ///
    /// Scopes: `payroll_absence_edit`.
    pub async fn update(
        &self,
        employee_id: &str,
        absence_id: &str,
        body: &AbsenceUpdate,
    ) -> Result<()> {
        let path = format!(
            "/4.0/payroll/employees/{employee_id}/absences/{absence_id}",
            employee_id = segment(employee_id),
            absence_id = segment(absence_id)
        );
        self.bexio
            .json::<serde_json::Value>(Method::PUT, &path, &[], json_payload(body)?)
            .await?;
        Ok(())
    }

    /// Deleting employee absence with given id
    ///
    /// `DELETE /4.0/payroll/employees/{employeeId}/absences/{absenceId}`
    ///
    /// Scopes: `payroll_absence_edit`.
    pub async fn delete(&self, employee_id: &str, absence_id: &str) -> Result<()> {
        let path = format!(
            "/4.0/payroll/employees/{employee_id}/absences/{absence_id}",
            employee_id = segment(employee_id),
            absence_id = segment(absence_id)
        );
        self.bexio
            .json::<serde_json::Value>(Method::DELETE, &path, &[], Payload::None)
            .await?;
        Ok(())
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Absence {
    /// Currently supported reasons: Injury, Sickness, MaternityLeave, MilitaryLeave, Vacation, InterruptionOfWork. New reasons might be added in the future.
    #[serde(default, deserialize_with = "lenient::text")]
    pub reason: Option<String>,
    /// `start_date`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub start_date: Option<String>,
    /// `end_date`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub end_date: Option<String>,
    /// `half_day`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub half_day: Option<bool>,
    /// `continued_pay`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub continued_pay: Option<f64>,
    /// `disability`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub disability: Option<f64>,
    /// `paid_hours`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub paid_hours: Option<f64>,
    /// `id`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub id: Option<String>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What to ask for. Everything is optional: `Default::default()` asks for bexio's defaults.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ListParams {
    /// Year of absence
    pub business_year: Option<i64>,
}

impl ListParams {
    fn to_query(&self) -> Vec<(String, String)> {
        let mut query = Vec::new();
        if let Some(value) = &self.business_year {
            query.push(("businessYear".to_owned(), value.to_string()));
        }
        query
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AbsenceListItem {
    /// Currently supported reasons: Injury, Sickness, MaternityLeave, MilitaryLeave, Vacation, InterruptionOfWork. New reasons might be added in the future.
    #[serde(default, deserialize_with = "lenient::text")]
    pub reason: Option<String>,
    /// `start_date`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub start_date: Option<String>,
    /// `end_date`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub end_date: Option<String>,
    /// `half_day`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub half_day: Option<bool>,
    /// `continued_pay`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub continued_pay: Option<f64>,
    /// `disability`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub disability: Option<f64>,
    /// `paid_hours`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub paid_hours: Option<f64>,
    /// `id`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub id: Option<String>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AbsenceList {
    /// `data`.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub data: Option<Vec<Absence>>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What to send.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct AbsenceInput {
    /// Currently supported reasons: Injury, Sickness, MaternityLeave, MilitaryLeave, Vacation, InterruptionOfWork. New reasons might be added in the future.
    pub reason: String,
    /// `start_date`.
    pub start_date: String,
    /// `end_date`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    /// `half_day`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub half_day: Option<bool>,
    /// `continued_pay`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub continued_pay: Option<f64>,
    /// `disability`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disability: Option<f64>,
    /// `paid_hours`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paid_hours: Option<f64>,
}

impl AbsenceInput {
    /// With what bexio requires. Set the rest on the fields.
    pub fn new(reason: impl Into<String>, start_date: impl Into<String>) -> Self {
        Self {
            reason: reason.into(),
            start_date: start_date.into(),
            ..Self::default()
        }
    }
}

/// What to send.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct AbsenceUpdate {
    /// Currently supported reasons: Injury, Sickness, MaternityLeave, MilitaryLeave, Vacation, InterruptionOfWork. New reasons might be added in the future.
    pub reason: String,
    /// `start_date`.
    pub start_date: String,
    /// `end_date`.
    pub end_date: String,
    /// `half_day`.
    pub half_day: bool,
    /// `continued_pay`.
    pub continued_pay: f64,
    /// `disability`.
    pub disability: f64,
    /// `paid_hours`.
    pub paid_hours: f64,
}

impl AbsenceUpdate {
    /// With what bexio requires. Set the rest on the fields.
    pub fn new(
        reason: impl Into<String>,
        start_date: impl Into<String>,
        end_date: impl Into<String>,
        half_day: bool,
        continued_pay: f64,
        disability: f64,
        paid_hours: f64,
    ) -> Self {
        Self {
            reason: reason.into(),
            start_date: start_date.into(),
            end_date: end_date.into(),
            half_day,
            continued_pay,
            disability,
            paid_hours,
        }
    }
}
