//! Documents.
//!
//! Written by `tools/generate.py` from bexio's API description. Don't edit it by hand.

#![allow(clippy::too_many_arguments, unused_imports)]

use crate::client::{Payload, json_payload, segment};
use crate::{Bexio, Result, lenient};
use laravel::http::Method;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The operations on documents. Get it with [`Bexio::documents`].
#[derive(Debug, Clone)]
pub struct Documents {
    pub(crate) bexio: Bexio,
}

impl Documents {
    /// Retrieving pdf for employee for given month
    ///
    /// `GET /4.0/payroll/employees/{employeeId}/paystub-pdf/{year}/{month}`
    ///
    /// Scopes: `payroll_paystub_show`.
    ///
    /// Deprecated by bexio.
    pub async fn download_salary_certificate(
        &self,
        employee_id: &str,
        year: i64,
        month: i64,
    ) -> Result<DownloadSalaryCertificateAnswer> {
        let path = format!(
            "/4.0/payroll/employees/{employee_id}/paystub-pdf/{year}/{month}",
            employee_id = segment(employee_id)
        );
        self.bexio
            .json(Method::GET, &path, &[], Payload::None)
            .await
    }

    /// Download paystub pdf for employee for given month
    ///
    /// `GET /4.0/payroll/employees/{employeeId}/paystub-pdf-download/{year}/{month}`
    ///
    /// Scopes: `payroll_paystub_show`.
    pub async fn download_paystub(
        &self,
        employee_id: &str,
        year: i64,
        month: i64,
    ) -> Result<Vec<u8>> {
        let path = format!(
            "/4.0/payroll/employees/{employee_id}/paystub-pdf-download/{year}/{month}",
            employee_id = segment(employee_id)
        );
        self.bexio
            .bytes(Method::GET, &path, &[], Payload::None)
            .await
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct DownloadSalaryCertificateAnswer {
    /// `location`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub location: Option<String>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}
