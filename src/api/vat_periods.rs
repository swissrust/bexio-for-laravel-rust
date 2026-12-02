//! Vat Periods.
//!
//! Written by `tools/generate.py` from bexio's API description. Don't edit it by hand.

#![allow(clippy::too_many_arguments, unused_imports)]

use crate::client::{Payload, json_payload, segment};
use crate::{Bexio, Result, lenient};
use laravel::http::Method;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// How many results the methods that fetch everything ask for at a time.
const PAGE: i64 = 500;

/// The operations on vat periods. Get it with [`Bexio::vat_periods`].
#[derive(Debug, Clone)]
pub struct VatPeriods {
    pub(crate) bexio: Bexio,
}

impl VatPeriods {
    /// Fetch a list of vat periods
    ///
    /// This action fetches a list of all vat periods
    ///
    /// `GET /3.0/accounting/vat_periods`
    pub async fn list(&self, params: &ListParams) -> Result<Vec<VatPeriod>> {
        let path = "/3.0/accounting/vat_periods".to_owned();
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Every result of [`VatPeriods::list`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn list_all(&self, params: &ListParams) -> Result<Vec<VatPeriod>> {
        let mut params = params.clone();
        let mut all = Vec::new();

        loop {
            params.limit = Some(PAGE);
            params.offset = Some(all.len() as i64);
            let page = self.list(&params).await?;
            let last = (page.len() as i64) < PAGE;
            all.extend(page);

            if last {
                return Ok(all);
            }
        }
    }

    /// Fetch a vat period
    ///
    /// This action fetches a single vat period
    ///
    /// `GET /3.0/accounting/vat_periods/{vat_period_id}`
    pub async fn show(&self, vat_period_id: i64) -> Result<VatPeriod> {
        let path = format!("/3.0/accounting/vat_periods/{vat_period_id}");
        self.bexio
            .json(Method::GET, &path, &[], Payload::None)
            .await
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct VatPeriod {
    /// The id of the vat period
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// Start date of the vat period
    #[serde(default, deserialize_with = "lenient::text")]
    pub start: Option<String>,
    /// End date of the vat period
    #[serde(default, deserialize_with = "lenient::text")]
    pub end: Option<String>,
    /// `type`.
    ///
    /// One of: `quarter`, `semester`, `annual`.
    #[serde(rename = "type", default, deserialize_with = "lenient::text")]
    pub type_: Option<String>,
    /// `status`.
    ///
    /// One of: `open`, `closed`, `closed_with_message`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub status: Option<String>,
    /// Closed date of the vat period
    #[serde(default, deserialize_with = "lenient::text")]
    pub closed_at: Option<String>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What to ask for. Everything is optional: `Default::default()` asks for bexio's defaults.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ListParams {
    /// Limit the number of results (max is 2000)
    pub limit: Option<i64>,
    /// Skip over a number of elements by specifying an offset value for the query
    pub offset: Option<i64>,
}

impl ListParams {
    fn to_query(&self) -> Vec<(String, String)> {
        let mut query = Vec::new();
        if let Some(value) = &self.limit {
            query.push(("limit".to_owned(), value.to_string()));
        }
        if let Some(value) = &self.offset {
            query.push(("offset".to_owned(), value.to_string()));
        }
        query
    }
}
