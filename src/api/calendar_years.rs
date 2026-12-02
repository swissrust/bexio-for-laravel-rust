//! Calendar Years.
//!
//! Written by `tools/generate.py` from bexio's API description. Don't edit it by hand.

#![allow(clippy::too_many_arguments, unused_imports)]

use crate::client::{Payload, json_payload, segment};
use crate::{Bexio, Result, Search, lenient};
use laravel::http::Method;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// How many results the methods that fetch everything ask for at a time.
const PAGE: i64 = 500;

/// The operations on calendar years. Get it with [`Bexio::calendar_years`].
#[derive(Debug, Clone)]
pub struct CalendarYears {
    pub(crate) bexio: Bexio,
}

impl CalendarYears {
    /// Fetch a list of calendar years
    ///
    /// This action fetches a list of all calendar years
    ///
    /// `GET /3.0/accounting/calendar_years`
    pub async fn list(&self, params: &ListParams) -> Result<Vec<CalendarYear>> {
        let path = "/3.0/accounting/calendar_years".to_owned();
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Every result of [`CalendarYears::list`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn list_all(&self, params: &ListParams) -> Result<Vec<CalendarYear>> {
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

    /// Create calendar year.
    ///
    /// This action creates a calendar year. If only year parameter is passed to request the next year is created with the same settings as the year before other way all parameters must be pass to request.
    ///
    /// `POST /3.0/accounting/calendar_years`
    pub async fn create(&self, body: &CalendarYearInput) -> Result<Vec<CalendarYear>> {
        let path = "/3.0/accounting/calendar_years".to_owned();
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Search calendar years
    ///
    /// This action fetches a list of all calendar years which matches the search criteria. If you want to search for end date use "like" instead of "=" cause if you search for equality, you will have to provide the date in the following format: "2018-12-31 23:59:59"
    ///
    /// `POST /3.0/accounting/calendar_years/search`
    pub async fn search(&self, search: &Search, params: &ListParams) -> Result<Vec<CalendarYear>> {
        let path = "/3.0/accounting/calendar_years/search".to_owned();
        self.bexio
            .json(
                Method::POST,
                &path,
                &params.to_query(),
                json_payload(search)?,
            )
            .await
    }

    /// Every result of [`CalendarYears::search`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn search_all(
        &self,
        search: &Search,
        params: &ListParams,
    ) -> Result<Vec<CalendarYear>> {
        let mut params = params.clone();
        let mut all = Vec::new();

        loop {
            params.limit = Some(PAGE);
            params.offset = Some(all.len() as i64);
            let page = self.search(search, &params).await?;
            let last = (page.len() as i64) < PAGE;
            all.extend(page);

            if last {
                return Ok(all);
            }
        }
    }

    /// Fetch a calendar year
    ///
    /// This action fetches a single calendar year
    ///
    /// `GET /3.0/accounting/calendar_years/{calendar_year_id}`
    pub async fn show(&self, calendar_year_id: i64) -> Result<CalendarYear> {
        let path = format!("/3.0/accounting/calendar_years/{calendar_year_id}");
        self.bexio
            .json(Method::GET, &path, &[], Payload::None)
            .await
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CalendarYear {
    /// The id of the calendar year
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// Start date of the calendar year
    #[serde(default, deserialize_with = "lenient::text")]
    pub start: Option<String>,
    /// End date of the calendar year
    #[serde(default, deserialize_with = "lenient::text")]
    pub end: Option<String>,
    /// Determines if the calendar year is vat subjected or not
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub is_vat_subject: Option<bool>,
    /// Determines if the calendar year has annual reporting enabled.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub is_annual_reporting: Option<bool>,
    /// Creation date of the calendar year
    #[serde(default, deserialize_with = "lenient::text")]
    pub created_at: Option<String>,
    /// Last time when calendar year was updated
    #[serde(default, deserialize_with = "lenient::text")]
    pub updated_at: Option<String>,
    /// `vat_accounting_method`.
    ///
    /// One of: `effective`, `net_tax`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub vat_accounting_method: Option<String>,
    /// `vat_accounting_type`.
    ///
    /// One of: `agreed`, `collected`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub vat_accounting_type: Option<String>,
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

/// What to send.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct CalendarYearInput {
    /// The year for which we want to create an entry. It is possible to create years 10 years ahead and higher than 2016 year. If it is a future year, we generate all in between with the settings the user has chosen.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub year: Option<String>,
    /// Determines if the calendar year is vat subjected or not.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_vat_subject: Option<bool>,
    /// Determines if the calendar year has annual reporting enabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_annual_reporting: Option<bool>,
    /// Vat accounting method.
    ///
    /// One of: `effective`, `net_tax`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vat_accounting_method: Option<String>,
    /// Vat accounting type.
    ///
    /// One of: `agreed`, `collected`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vat_accounting_type: Option<String>,
    /// Determine default tax ID for income. References a tax object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_tax_income_id: Option<i64>,
    /// Determine default tax ID for expense. Tax ID is not required if the client has the plan bexio mini. In this case, the year is created with the tax ID from the previous year. References a tax object.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_tax_expense_id: Option<i64>,
}
