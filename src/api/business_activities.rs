//! Business Activities.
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

/// The operations on business activities. Get it with [`Bexio::business_activities`].
#[derive(Debug, Clone)]
pub struct BusinessActivities {
    pub(crate) bexio: Bexio,
}

impl BusinessActivities {
    /// Fetch a list of business activities
    ///
    /// This action fetches a list of all business activities
    ///
    /// `GET /2.0/client_service`
    ///
    /// Scopes: `general`.
    pub async fn list(&self, params: &ListParams) -> Result<Vec<BusinessActivity>> {
        let path = "/2.0/client_service".to_owned();
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Every result of [`BusinessActivities::list`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn list_all(&self, params: &ListParams) -> Result<Vec<BusinessActivity>> {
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

    /// Create business activity
    ///
    /// This action creates a new business activity
    ///
    /// `POST /2.0/client_service`
    ///
    /// Scopes: `general`.
    pub async fn create(&self, body: &BusinessActivityInput) -> Result<BusinessActivity> {
        let path = "/2.0/client_service".to_owned();
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Search business activities
    ///
    /// Search business activities via query. Please refer to the Search section for detailed instructions. The following search fields are supported: * 'name'
    ///
    /// `POST /2.0/client_service/search`
    ///
    /// Scopes: `general`.
    pub async fn search(
        &self,
        search: &Search,
        params: &ListParams,
    ) -> Result<Vec<BusinessActivity>> {
        let path = "/2.0/client_service/search".to_owned();
        self.bexio
            .json(
                Method::POST,
                &path,
                &params.to_query(),
                json_payload(search)?,
            )
            .await
    }

    /// Every result of [`BusinessActivities::search`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn search_all(
        &self,
        search: &Search,
        params: &ListParams,
    ) -> Result<Vec<BusinessActivity>> {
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
}

/// What to ask for. Everything is optional: `Default::default()` asks for bexio's defaults.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ListParams {
    /// Defines the order of the results. Multiple sort parameters can be combined by using a comma separator. '_asc' and '_desc' can be appended to any parameter to either sort ascending (default) or descending.
    ///
    /// One of: `id`, `name`.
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

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BusinessActivity {
    /// `id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// `name`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub name: Option<String>,
    /// `default_is_billable`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub default_is_billable: Option<bool>,
    /// `default_price_per_hour`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub default_price_per_hour: Option<f64>,
    /// References an account object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub account_id: Option<i64>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What to send.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct BusinessActivityInput {
    /// `name`.
    pub name: String,
    /// `default_is_billable`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_is_billable: Option<bool>,
    /// `default_price_per_hour`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_price_per_hour: Option<f64>,
    /// References an account object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<i64>,
}

impl BusinessActivityInput {
    /// With what bexio requires. Set the rest on the fields.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            ..Self::default()
        }
    }
}
