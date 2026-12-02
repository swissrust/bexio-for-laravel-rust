//! Salutations.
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

/// The operations on salutations. Get it with [`Bexio::salutations`].
#[derive(Debug, Clone)]
pub struct Salutations {
    pub(crate) bexio: Bexio,
}

impl Salutations {
    /// Fetch a list of salutations
    ///
    /// This action fetches a list of all salutations
    ///
    /// `GET /2.0/salutation`
    ///
    /// Scopes: `general`.
    pub async fn list(&self, params: &ListParams) -> Result<Vec<Salutation>> {
        let path = "/2.0/salutation".to_owned();
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Every result of [`Salutations::list`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn list_all(&self, params: &ListParams) -> Result<Vec<Salutation>> {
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

    /// Create salutation
    ///
    /// This action creates a new salutation
    ///
    /// `POST /2.0/salutation`
    ///
    /// Scopes: `general`.
    pub async fn create(&self, body: &SalutationInput) -> Result<Salutation> {
        let path = "/2.0/salutation".to_owned();
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Search salutations
    ///
    /// Search salutations via query. Please refer to the Search section for detailed instructions. The following search fields are supported: * 'name'
    ///
    /// `POST /2.0/salutation/search`
    ///
    /// Scopes: `general`.
    pub async fn search(&self, search: &Search, params: &ListParams) -> Result<Vec<Salutation>> {
        let path = "/2.0/salutation/search".to_owned();
        self.bexio
            .json(
                Method::POST,
                &path,
                &params.to_query(),
                json_payload(search)?,
            )
            .await
    }

    /// Every result of [`Salutations::search`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn search_all(
        &self,
        search: &Search,
        params: &ListParams,
    ) -> Result<Vec<Salutation>> {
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

    /// Fetch a salutation
    ///
    /// This action fetches a single salutation
    ///
    /// `GET /2.0/salutation/{salutation_id}`
    ///
    /// Scopes: `general`.
    pub async fn show(&self, salutation_id: i64) -> Result<Salutation> {
        let path = format!("/2.0/salutation/{salutation_id}");
        self.bexio
            .json(Method::GET, &path, &[], Payload::None)
            .await
    }

    /// Edit a salutation
    ///
    /// This action edits a single salutation
    ///
    /// `POST /2.0/salutation/{salutation_id}`
    ///
    /// Scopes: `general`.
    pub async fn edit(&self, salutation_id: i64, body: &SalutationInput) -> Result<Salutation> {
        let path = format!("/2.0/salutation/{salutation_id}");
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Delete a salutation
    ///
    /// This action permanently deletes a salutation. It cannot be undone.
    ///
    /// `DELETE /2.0/salutation/{salutation_id}`
    ///
    /// Scopes: `general`.
    pub async fn delete(&self, salutation_id: i64) -> Result<Success> {
        let path = format!("/2.0/salutation/{salutation_id}");
        self.bexio
            .json(Method::DELETE, &path, &[], Payload::None)
            .await
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Salutation {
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
pub struct SalutationInput {
    /// `name`.
    pub name: String,
}

impl SalutationInput {
    /// With what bexio requires. Set the rest on the fields.
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }
}
