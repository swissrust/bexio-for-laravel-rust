//! Units.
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

/// The operations on units. Get it with [`Bexio::units`].
#[derive(Debug, Clone)]
pub struct Units {
    pub(crate) bexio: Bexio,
}

impl Units {
    /// Fetch a list of units
    ///
    /// This action fetches a list of all units
    ///
    /// `GET /2.0/unit`
    ///
    /// Scopes: `general`.
    pub async fn list(&self, params: &ListParams) -> Result<Vec<Unit>> {
        let path = "/2.0/unit".to_owned();
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Every result of [`Units::list`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn list_all(&self, params: &ListParams) -> Result<Vec<Unit>> {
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

    /// Create unit
    ///
    /// This action creates a new unit
    ///
    /// `POST /2.0/unit`
    ///
    /// Scopes: `general`.
    pub async fn create(&self, body: &UnitInput) -> Result<Unit> {
        let path = "/2.0/unit".to_owned();
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Search units
    ///
    /// Search units via query. Please refer to the Search section for detailed instructions. The following search fields are supported: * 'name'
    ///
    /// `POST /2.0/unit/search`
    ///
    /// Scopes: `general`.
    pub async fn search(&self, search: &Search, params: &ListParams) -> Result<Vec<Unit>> {
        let path = "/2.0/unit/search".to_owned();
        self.bexio
            .json(
                Method::POST,
                &path,
                &params.to_query(),
                json_payload(search)?,
            )
            .await
    }

    /// Every result of [`Units::search`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn search_all(&self, search: &Search, params: &ListParams) -> Result<Vec<Unit>> {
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

    /// Fetch a unit
    ///
    /// This action fetches a single unit
    ///
    /// `GET /2.0/unit/{unit_id}`
    ///
    /// Scopes: `general`.
    pub async fn show(&self, unit_id: i64) -> Result<Unit> {
        let path = format!("/2.0/unit/{unit_id}");
        self.bexio
            .json(Method::GET, &path, &[], Payload::None)
            .await
    }

    /// Edit a unit
    ///
    /// This action edits a single unit
    ///
    /// `POST /2.0/unit/{unit_id}`
    ///
    /// Scopes: `general`.
    pub async fn edit(&self, unit_id: i64, body: &UnitInput) -> Result<Unit> {
        let path = format!("/2.0/unit/{unit_id}");
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Delete a unit
    ///
    /// This action permanently deletes a unit. It cannot be undone.
    ///
    /// `DELETE /2.0/unit/{unit_id}`
    ///
    /// Scopes: `general`.
    pub async fn delete(&self, unit_id: i64) -> Result<Success> {
        let path = format!("/2.0/unit/{unit_id}");
        self.bexio
            .json(Method::DELETE, &path, &[], Payload::None)
            .await
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Unit {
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
pub struct UnitInput {
    /// `name`.
    pub name: String,
}

impl UnitInput {
    /// With what bexio requires. Set the rest on the fields.
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }
}
