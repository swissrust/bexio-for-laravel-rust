//! Employees.
//!
//! Written by `tools/generate.py` from bexio's API description. Don't edit it by hand.

#![allow(clippy::too_many_arguments, unused_imports)]

use crate::client::{Payload, json_payload, segment};
use crate::{Bexio, Result, lenient};
use laravel::http::Method;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The operations on employees. Get it with [`Bexio::employees`].
#[derive(Debug, Clone)]
pub struct Employees {
    pub(crate) bexio: Bexio,
}

impl Employees {
    /// Retrieves all active employees
    ///
    /// `GET /4.0/payroll/employees`
    ///
    /// Scopes: `payroll_employee_show`.
    pub async fn list(&self) -> Result<EmployeeList> {
        let path = "/4.0/payroll/employees".to_owned();
        self.bexio
            .json(Method::GET, &path, &[], Payload::None)
            .await
    }

    /// Create employee
    ///
    /// `POST /4.0/payroll/employees`
    ///
    /// Scopes: `payroll_employee_edit`.
    pub async fn create(&self, body: &EmployeeInput) -> Result<Employee> {
        let path = "/4.0/payroll/employees".to_owned();
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Retrieve a single employee on a specific date
    ///
    /// `GET /4.0/payroll/employees/{employeeId}`
    ///
    /// Scopes: `payroll_employee_show`.
    pub async fn show(&self, employee_id: &str, params: &ShowParams) -> Result<Employee> {
        let path = format!(
            "/4.0/payroll/employees/{employee_id}",
            employee_id = segment(employee_id)
        );
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Update employee
    ///
    /// `PATCH /4.0/payroll/employees/{employeeId}`
    ///
    /// Scopes: `payroll_employee_edit`.
    pub async fn update(&self, employee_id: &str, body: &EmployeeInput) -> Result<()> {
        let path = format!(
            "/4.0/payroll/employees/{employee_id}",
            employee_id = segment(employee_id)
        );
        self.bexio
            .json::<serde_json::Value>(Method::PATCH, &path, &[], json_payload(body)?)
            .await?;
        Ok(())
    }
}

/// What to ask for. Everything is optional: `Default::default()` asks for bexio's defaults.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ShowParams {
    /// Date of employee's state
    pub date: Option<String>,
}

impl ShowParams {
    fn to_query(&self) -> Vec<(String, String)> {
        let mut query = Vec::new();
        if let Some(value) = &self.date {
            query.push(("date".to_owned(), value.to_string()));
        }
        query
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct EmployeeAddress {
    /// `complementary_line`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub complementary_line: Option<String>,
    /// `street`.
    ///
    /// Deprecated by bexio.
    #[serde(default, deserialize_with = "lenient::text")]
    pub street: Option<String>,
    /// `street_name`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub street_name: Option<String>,
    /// `house_number`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub house_number: Option<String>,
    /// `postbox`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub postbox: Option<String>,
    /// `locality`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub locality: Option<String>,
    /// `zip_code`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub zip_code: Option<String>,
    /// `city`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub city: Option<String>,
    /// Country should be in ISO Alpha-2 format
    #[serde(default, deserialize_with = "lenient::text")]
    pub country: Option<String>,
    /// `canton`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub canton: Option<String>,
    /// `municipality_id`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub municipality_id: Option<String>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Employee {
    /// `id`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub id: Option<String>,
    /// `first_name`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub first_name: Option<String>,
    /// `last_name`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub last_name: Option<String>,
    /// `date_of_birth`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub date_of_birth: Option<String>,
    /// `ahv_number`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub ahv_number: Option<String>,
    /// `gender`.
    ///
    /// One of: `male`, `female`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub gender: Option<String>,
    /// Nation should be in ISO Alpha-2 format. Special values: '11' means 'unknown', '22' means 'stateless'.
    #[serde(default, deserialize_with = "lenient::text")]
    pub nationality: Option<String>,
    /// `stay_permit_category`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub stay_permit_category: Option<String>,
    /// `language`.
    ///
    /// One of: `de`, `it`, `fr`, `en`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub language: Option<String>,
    /// `marital_status`.
    ///
    /// One of: `unknown`, `single`, `married`, `separated`, `registered_partnership`, `partnership_dissolved_by_law`, `partnership_dissolved_by_death`, `partnership_dissolved_by_declaration_of_lost`, `widowed`, `divorced`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub marital_status: Option<String>,
    /// `email`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub email: Option<String>,
    /// `phone_number`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub phone_number: Option<String>,
    /// `hours_per_week`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub hours_per_week: Option<f64>,
    /// `employment_level`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub employment_level: Option<f64>,
    /// `annual_vacation_days_total`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub annual_vacation_days_total: Option<i64>,
    /// `address`.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub address: Option<EmployeeAddress>,
    /// `personal_number`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub personal_number: Option<String>,
    /// `iban`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub iban: Option<String>,
    /// `annual_vacation_days_used`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub annual_vacation_days_used: Option<i64>,
    /// `annual_vacation_days_left`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub annual_vacation_days_left: Option<i64>,
    /// `effective_working_hours_per_week`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub effective_working_hours_per_week: Option<i64>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct EmployeeListItemAddress {
    /// `complementary_line`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub complementary_line: Option<String>,
    /// `street`.
    ///
    /// Deprecated by bexio.
    #[serde(default, deserialize_with = "lenient::text")]
    pub street: Option<String>,
    /// `street_name`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub street_name: Option<String>,
    /// `house_number`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub house_number: Option<String>,
    /// `postbox`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub postbox: Option<String>,
    /// `locality`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub locality: Option<String>,
    /// `zip_code`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub zip_code: Option<String>,
    /// `city`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub city: Option<String>,
    /// Country should be in ISO Alpha-2 format
    #[serde(default, deserialize_with = "lenient::text")]
    pub country: Option<String>,
    /// `canton`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub canton: Option<String>,
    /// `municipality_id`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub municipality_id: Option<String>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct EmployeeListItem {
    /// `id`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub id: Option<String>,
    /// `first_name`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub first_name: Option<String>,
    /// `last_name`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub last_name: Option<String>,
    /// `date_of_birth`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub date_of_birth: Option<String>,
    /// `ahv_number`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub ahv_number: Option<String>,
    /// `gender`.
    ///
    /// One of: `male`, `female`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub gender: Option<String>,
    /// Nation should be in ISO Alpha-2 format. Special values: '11' means 'unknown', '22' means 'stateless'.
    #[serde(default, deserialize_with = "lenient::text")]
    pub nationality: Option<String>,
    /// `stay_permit_category`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub stay_permit_category: Option<String>,
    /// `language`.
    ///
    /// One of: `de`, `it`, `fr`, `en`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub language: Option<String>,
    /// `marital_status`.
    ///
    /// One of: `unknown`, `single`, `married`, `separated`, `registered_partnership`, `partnership_dissolved_by_law`, `partnership_dissolved_by_death`, `partnership_dissolved_by_declaration_of_lost`, `widowed`, `divorced`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub marital_status: Option<String>,
    /// `email`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub email: Option<String>,
    /// `phone_number`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub phone_number: Option<String>,
    /// `hours_per_week`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub hours_per_week: Option<f64>,
    /// `employment_level`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub employment_level: Option<f64>,
    /// `annual_vacation_days_total`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub annual_vacation_days_total: Option<i64>,
    /// `address`.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub address: Option<EmployeeListItemAddress>,
    /// `personal_number`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub personal_number: Option<String>,
    /// `iban`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub iban: Option<String>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct EmployeeList {
    /// `data`.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub data: Option<Vec<Employee>>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What to send.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct EmployeeInputAddress {
    /// `complementary_line`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub complementary_line: Option<String>,
    /// `street`.
    ///
    /// Deprecated by bexio.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub street: Option<String>,
    /// Requires 'house_number' if the value is not **NULL**
    #[serde(skip_serializing_if = "Option::is_none")]
    pub street_name: Option<String>,
    /// Requires 'street_name' if the value is not **NULL**
    #[serde(skip_serializing_if = "Option::is_none")]
    pub house_number: Option<String>,
    /// `postbox`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub postbox: Option<String>,
    /// `locality`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locality: Option<String>,
    /// `zip_code`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zip_code: Option<String>,
    /// `city`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    /// Country should be in ISO Alpha-2 format
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// `canton`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub canton: Option<String>,
    /// `municipality_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub municipality_id: Option<String>,
}

/// What to send.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct EmployeeInput {
    /// `email`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// `first_name`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    /// `last_name`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    /// `personal_number`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub personal_number: Option<String>,
    /// Nation should be in ISO Alpha-2 format. Special values: '11' means 'unknown', '22' means 'stateless'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nationality: Option<String>,
    /// `iban`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub iban: Option<String>,
    /// `ahv_number`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ahv_number: Option<String>,
    /// `marital_status`.
    ///
    /// One of: `unknown`, `single`, `married`, `separated`, `registered_partnership`, `partnership_dissolved_by_law`, `partnership_dissolved_by_death`, `partnership_dissolved_by_declaration_of_lost`, `widowed`, `divorced`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub marital_status: Option<String>,
    /// `gender`.
    ///
    /// One of: `male`, `female`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gender: Option<String>,
    /// `date_of_birth`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_of_birth: Option<String>,
    /// `address`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<EmployeeInputAddress>,
    /// `language`.
    ///
    /// One of: `de`, `it`, `fr`, `en`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// `phone_number`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// `annual_vacation_days`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub annual_vacation_days: Option<i64>,
}
