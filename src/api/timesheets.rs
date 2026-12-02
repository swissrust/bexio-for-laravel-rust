//! Timesheets.
//!
//! Written by `tools/generate.py` from bexio's API description. Don't edit it by hand.

#![allow(clippy::too_many_arguments, unused_imports)]

use crate::client::{Payload, json_payload, segment};
use crate::{Bexio, Result, Search, Success, lenient};
use laravel::http::Method;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// How many results the methods that fetch everything ask for at a time.
const PAGE: i64 = 500;

/// The operations on timesheets. Get it with [`Bexio::timesheets`].
#[derive(Debug, Clone)]
pub struct Timesheets {
    pub(crate) bexio: Bexio,
}

impl Timesheets {
    /// Fetch a list of timesheets
    ///
    /// This action fetches a list of all timesheets
    ///
    /// `GET /2.0/timesheet`
    ///
    /// Scopes: `monitoring_show`.
    pub async fn list(&self, params: &ListParams) -> Result<Vec<Timesheet>> {
        let path = "/2.0/timesheet".to_owned();
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Every result of [`Timesheets::list`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn list_all(&self, params: &ListParams) -> Result<Vec<Timesheet>> {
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

    /// Create timesheet
    ///
    /// This action creates a new timesheet
    ///
    /// `POST /2.0/timesheet`
    ///
    /// Scopes: `monitoring_edit`.
    pub async fn create(&self, body: &TimesheetInput) -> Result<Timesheet> {
        let path = "/2.0/timesheet".to_owned();
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Search timesheets
    ///
    /// Search timesheets via query. Please refer to the Search section for detailed instructions. The following search fields are supported: * 'id' * 'client_service_id' * 'contact_id' * 'user_id' * 'pr_project_id' * 'status_id'
    ///
    /// `POST /2.0/timesheet/search`
    ///
    /// Scopes: `monitoring_show`.
    pub async fn search(&self, search: &Search, params: &ListParams) -> Result<Vec<Timesheet>> {
        let path = "/2.0/timesheet/search".to_owned();
        self.bexio
            .json(
                Method::POST,
                &path,
                &params.to_query(),
                json_payload(search)?,
            )
            .await
    }

    /// Every result of [`Timesheets::search`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn search_all(&self, search: &Search, params: &ListParams) -> Result<Vec<Timesheet>> {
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

    /// Fetch a timesheet
    ///
    /// This action fetches a single timesheet
    ///
    /// `GET /2.0/timesheet/{timesheet_id}`
    ///
    /// Scopes: `monitoring_show`.
    pub async fn show(&self, timesheet_id: i64) -> Result<Timesheet> {
        let path = format!("/2.0/timesheet/{timesheet_id}");
        self.bexio
            .json(Method::GET, &path, &[], Payload::None)
            .await
    }

    /// Edit a timesheet
    ///
    /// This action edits a single timesheet
    ///
    /// `POST /2.0/timesheet/{timesheet_id}`
    ///
    /// Scopes: `monitoring_edit`.
    pub async fn edit(&self, timesheet_id: i64, body: &TimesheetInput) -> Result<Timesheet> {
        let path = format!("/2.0/timesheet/{timesheet_id}");
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Delete a timesheet
    ///
    /// This action permanently deletes a timesheet. It cannot be undone.
    ///
    /// `DELETE /2.0/timesheet/{timesheet_id}`
    ///
    /// Scopes: `monitoring_edit`.
    pub async fn delete(&self, timesheet_id: i64) -> Result<Success> {
        let path = format!("/2.0/timesheet/{timesheet_id}");
        self.bexio
            .json(Method::DELETE, &path, &[], Payload::None)
            .await
    }

    /// Timesheet status
    ///
    /// This action fetches a list of all timesheet Status
    ///
    /// `GET /2.0/timesheet_status`
    ///
    /// Scopes: `general`.
    pub async fn list_status(&self, params: &ListParams) -> Result<Vec<Status>> {
        let path = "/2.0/timesheet_status".to_owned();
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Every result of [`Timesheets::list_status`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn list_status_all(&self, params: &ListParams) -> Result<Vec<Status>> {
        let mut params = params.clone();
        let mut all = Vec::new();

        loop {
            params.limit = Some(PAGE);
            params.offset = Some(all.len() as i64);
            let page = self.list_status(&params).await?;
            let last = (page.len() as i64) < PAGE;
            all.extend(page);

            if last {
                return Ok(all);
            }
        }
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Timesheet {
    /// `id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// References a user object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub user_id: Option<i64>,
    /// References a timesheet status object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub status_id: Option<i64>,
    /// References a business activity object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub client_service_id: Option<i64>,
    /// `text`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub text: Option<String>,
    /// `allowable_bill`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub allowable_bill: Option<bool>,
    /// `charge`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub charge: Option<String>,
    /// References a contact object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub contact_id: Option<i64>,
    /// References a contact object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub sub_contact_id: Option<i64>,
    /// References a project object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub pr_project_id: Option<i64>,
    /// `pr_package_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub pr_package_id: Option<i64>,
    /// `pr_milestone_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub pr_milestone_id: Option<i64>,
    /// `travel_time`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub travel_time: Option<String>,
    /// `travel_charge`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub travel_charge: Option<String>,
    /// `travel_distance`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub travel_distance: Option<i64>,
    /// `estimated_time`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub estimated_time: Option<String>,
    /// `date`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub date: Option<String>,
    /// `duration`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub duration: Option<String>,
    /// `running`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub running: Option<bool>,
    /// Three different formats can be used to submit the tracked time. Either type 'range', 'duration' or 'stopwatch'.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub tracking: Option<Value>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What to ask for. Everything is optional: `Default::default()` asks for bexio's defaults.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ListParams {
    /// Defines the order of the results. Multiple sort parameters can be combined by using a comma separator. '_asc' and '_desc' can be appended to any parameter to either sort ascending (default) or descending.
    ///
    /// One of: `id`, `date`.
    pub order_by: Option<String>,
    /// Limit the number of results (max is 2000)
    pub limit: Option<i64>,
    /// Skip over a number of elements by specifying an offset value for the query
    pub offset: Option<i64>,
}

impl ListParams {
    fn to_query(&self) -> Vec<(String, String)> {
        let mut query = Vec::new();
        if let Some(value) = &self.order_by {
            query.push(("order_by".to_owned(), value.to_string()));
        }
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
pub struct TimesheetInput {
    /// References a user object
    pub user_id: i64,
    /// References a timesheet status object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status_id: Option<i64>,
    /// References a business activity object
    pub client_service_id: i64,
    /// `text`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// `allowable_bill`.
    pub allowable_bill: bool,
    /// `charge`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub charge: Option<String>,
    /// References a contact object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_id: Option<i64>,
    /// References a contact object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sub_contact_id: Option<i64>,
    /// References a project object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pr_project_id: Option<i64>,
    /// `pr_package_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pr_package_id: Option<i64>,
    /// `pr_milestone_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pr_milestone_id: Option<i64>,
    /// `estimated_time`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub estimated_time: Option<String>,
    /// Two different formats can be used to submit the tracked time. Either type 'range' or type 'duration'.
    pub tracking: Value,
}

impl TimesheetInput {
    /// With what bexio requires. Set the rest on the fields.
    pub fn new(
        user_id: i64,
        client_service_id: i64,
        allowable_bill: bool,
        tracking: Value,
    ) -> Self {
        Self {
            user_id,
            client_service_id,
            allowable_bill,
            tracking,
            ..Self::default()
        }
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Status {
    /// `id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// `name`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub name: Option<String>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}
