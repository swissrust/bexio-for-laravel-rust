//! Countries.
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

/// The operations on countries. Get it with [`Bexio::countries`].
#[derive(Debug, Clone)]
pub struct Countries {
    pub(crate) bexio: Bexio,
}

impl Countries {
    /// Fetch a list of countries
    ///
    /// This action fetches a list of all countries
    ///
    /// `GET /2.0/country`
    ///
    /// Scopes: `general`.
    pub async fn list(&self, params: &ListParams) -> Result<Vec<Country>> {
        let path = "/2.0/country".to_owned();
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Every result of [`Countries::list`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn list_all(&self, params: &ListParams) -> Result<Vec<Country>> {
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

    /// Create country
    ///
    /// This action creates a new country
    ///
    /// `POST /2.0/country`
    ///
    /// Scopes: `general`.
    pub async fn create(&self, body: &CountryInput) -> Result<Country> {
        let path = "/2.0/country".to_owned();
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Search countries
    ///
    /// Search countries via query. Please refer to the Search section for detailed instructions. The following search fields are supported: * 'name' * 'name_short'
    ///
    /// `POST /2.0/country/search`
    ///
    /// Scopes: `general`.
    pub async fn search(&self, search: &Search, params: &ListParams) -> Result<Vec<Country>> {
        let path = "/2.0/country/search".to_owned();
        self.bexio
            .json(
                Method::POST,
                &path,
                &params.to_query(),
                json_payload(search)?,
            )
            .await
    }

    /// Every result of [`Countries::search`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn search_all(&self, search: &Search, params: &ListParams) -> Result<Vec<Country>> {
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

    /// Fetch a country
    ///
    /// This action fetches a single country
    ///
    /// `GET /2.0/country/{country_id}`
    ///
    /// Scopes: `general`.
    pub async fn show(&self, country_id: i64) -> Result<Country> {
        let path = format!("/2.0/country/{country_id}");
        self.bexio
            .json(Method::GET, &path, &[], Payload::None)
            .await
    }

    /// Edit a country
    ///
    /// This action edits a single country
    ///
    /// `POST /2.0/country/{country_id}`
    ///
    /// Scopes: `general`.
    pub async fn edit(&self, country_id: i64, body: &CountryInput) -> Result<Country> {
        let path = format!("/2.0/country/{country_id}");
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Delete a country
    ///
    /// This action permanently deletes a country. It cannot be undone.
    ///
    /// `DELETE /2.0/country/{country_id}`
    ///
    /// Scopes: `general`.
    pub async fn delete(&self, country_id: i64) -> Result<Success> {
        let path = format!("/2.0/country/{country_id}");
        self.bexio
            .json(Method::DELETE, &path, &[], Payload::None)
            .await
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Country {
    /// `id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// `name`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub name: Option<String>,
    /// `name_short`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub name_short: Option<String>,
    /// `iso3166_alpha2`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub iso3166_alpha2: Option<String>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What to ask for. Everything is optional: `Default::default()` asks for bexio's defaults.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ListParams {
    /// Defines the order of the results. Multiple sort parameters can be combined by using a comma separator. '_asc' and '_desc' can be appended to any parameter to either sort ascending (default) or descending.
    ///
    /// One of: `id`, `name`, `name_short`.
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
pub struct CountryInput {
    /// `name`.
    pub name: String,
    /// `name_short`.
    pub name_short: String,
    /// `iso3166_alpha2`.
    pub iso3166_alpha2: String,
}

impl CountryInput {
    /// With what bexio requires. Set the rest on the fields.
    pub fn new(
        name: impl Into<String>,
        name_short: impl Into<String>,
        iso3166_alpha2: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            name_short: name_short.into(),
            iso3166_alpha2: iso3166_alpha2.into(),
        }
    }
}
