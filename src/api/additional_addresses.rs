//! Additional Addresses.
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

/// The operations on additional addresses. Get it with [`Bexio::additional_addresses`].
#[derive(Debug, Clone)]
pub struct AdditionalAddresses {
    pub(crate) bexio: Bexio,
}

impl AdditionalAddresses {
    /// Fetch a list of additional addresses
    ///
    /// This action fetches a list of all additional addresses for a given contact
    ///
    /// `GET /2.0/contact/{contact_id}/additional_address`
    ///
    /// Scopes: `contact_show`.
    pub async fn list(
        &self,
        contact_id: i64,
        params: &ListParams,
    ) -> Result<Vec<AdditionalAddress>> {
        let path = format!("/2.0/contact/{contact_id}/additional_address");
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Every result of [`AdditionalAddresses::list`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn list_all(
        &self,
        contact_id: i64,
        params: &ListParams,
    ) -> Result<Vec<AdditionalAddress>> {
        let mut params = params.clone();
        let mut all = Vec::new();

        loop {
            params.limit = Some(PAGE);
            params.offset = Some(all.len() as i64);
            let page = self.list(contact_id, &params).await?;
            let last = (page.len() as i64) < PAGE;
            all.extend(page);

            if last {
                return Ok(all);
            }
        }
    }

    /// Create additional address
    ///
    /// This action creates a new additional address
    ///
    /// `POST /2.0/contact/{contact_id}/additional_address`
    ///
    /// Scopes: `contact_edit`.
    pub async fn create(
        &self,
        contact_id: i64,
        body: &AdditionalAddressInput,
    ) -> Result<AdditionalAddress> {
        let path = format!("/2.0/contact/{contact_id}/additional_address");
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Search additional addresses
    ///
    /// Search additional addresses via query. Please refer to the Search section for detailed instructions. The following search fields are supported: * 'name' * 'address' * 'postcode' * 'city' * 'country_id' * 'subject' * 'email'
    ///
    /// `POST /2.0/contact/{contact_id}/additional_address/search`
    ///
    /// Scopes: `contact_show`.
    pub async fn search(
        &self,
        contact_id: i64,
        search: &Search,
        params: &ListParams,
    ) -> Result<Vec<AdditionalAddress>> {
        let path = format!("/2.0/contact/{contact_id}/additional_address/search");
        self.bexio
            .json(
                Method::POST,
                &path,
                &params.to_query(),
                json_payload(search)?,
            )
            .await
    }

    /// Every result of [`AdditionalAddresses::search`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn search_all(
        &self,
        contact_id: i64,
        search: &Search,
        params: &ListParams,
    ) -> Result<Vec<AdditionalAddress>> {
        let mut params = params.clone();
        let mut all = Vec::new();

        loop {
            params.limit = Some(PAGE);
            params.offset = Some(all.len() as i64);
            let page = self.search(contact_id, search, &params).await?;
            let last = (page.len() as i64) < PAGE;
            all.extend(page);

            if last {
                return Ok(all);
            }
        }
    }

    /// Fetch an additional address
    ///
    /// This action fetches an additional address for a given contact
    ///
    /// `GET /2.0/contact/{contact_id}/additional_address/{additional_address_id}`
    ///
    /// Scopes: `contact_show`.
    pub async fn show(
        &self,
        contact_id: i64,
        additional_address_id: i64,
    ) -> Result<AdditionalAddress> {
        let path = format!("/2.0/contact/{contact_id}/additional_address/{additional_address_id}");
        self.bexio
            .json(Method::GET, &path, &[], Payload::None)
            .await
    }

    /// Edit an additional address
    ///
    /// This action edits an additional address
    ///
    /// `POST /2.0/contact/{contact_id}/additional_address/{additional_address_id}`
    ///
    /// Scopes: `contact_edit`.
    pub async fn edit(
        &self,
        contact_id: i64,
        additional_address_id: i64,
        body: &AdditionalAddressInput,
    ) -> Result<AdditionalAddress> {
        let path = format!("/2.0/contact/{contact_id}/additional_address/{additional_address_id}");
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Delete an additional address
    ///
    /// This action permanently deletes an additional address. It cannot be undone.
    ///
    /// `DELETE /2.0/contact/{contact_id}/additional_address/{additional_address_id}`
    ///
    /// Scopes: `contact_edit`.
    pub async fn delete(&self, contact_id: i64, additional_address_id: i64) -> Result<Success> {
        let path = format!("/2.0/contact/{contact_id}/additional_address/{additional_address_id}");
        self.bexio
            .json(Method::DELETE, &path, &[], Payload::None)
            .await
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AdditionalAddress {
    /// `id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// `name`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub name: Option<String>,
    /// `name_addition`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub name_addition: Option<String>,
    /// `address`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub address: Option<String>,
    /// `street_name`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub street_name: Option<String>,
    /// `house_number`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub house_number: Option<String>,
    /// `address_addition`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub address_addition: Option<String>,
    /// `postcode`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub postcode: Option<String>,
    /// `city`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub city: Option<String>,
    /// References a country object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub country_id: Option<i64>,
    /// `subject`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub subject: Option<String>,
    /// `description`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub description: Option<String>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What to ask for. Everything is optional: `Default::default()` asks for bexio's defaults.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ListParams {
    /// Defines the order of the results. Multiple sort parameters can be combined by using a comma separator. '_asc' and '_desc' can be appended to any parameter to either sort ascending (default) or descending.
    ///
    /// One of: `id`, `name`, `postcode`, `country_id`.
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
pub struct AdditionalAddressInput {
    /// `name`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// `name_addition`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_addition: Option<String>,
    /// Is required if 'house_number' or 'address_addition' are not **NULL**
    #[serde(skip_serializing_if = "Option::is_none")]
    pub street_name: Option<String>,
    /// Requires 'street_name' if the value is not **NULL**
    #[serde(skip_serializing_if = "Option::is_none")]
    pub house_number: Option<String>,
    /// Requires 'street_name' if the value is not **NULL**
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address_addition: Option<String>,
    /// `postcode`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub postcode: Option<String>,
    /// `city`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    /// References a country object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_id: Option<i64>,
    /// `subject`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// `description`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}
