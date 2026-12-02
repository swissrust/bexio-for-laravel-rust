//! Contact Relations.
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

/// The operations on contact relations. Get it with [`Bexio::contact_relations`].
#[derive(Debug, Clone)]
pub struct ContactRelations {
    pub(crate) bexio: Bexio,
}

impl ContactRelations {
    /// Fetch a list of contact relations
    ///
    /// This action fetches a list of all contact relations
    ///
    /// `GET /2.0/contact_relation`
    ///
    /// Scopes: `contact_show`.
    pub async fn list(&self, params: &ListParams) -> Result<Vec<ContactRelation>> {
        let path = "/2.0/contact_relation".to_owned();
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Every result of [`ContactRelations::list`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn list_all(&self, params: &ListParams) -> Result<Vec<ContactRelation>> {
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

    /// Create contact relation
    ///
    /// This action creates a new contact relation
    ///
    /// `POST /2.0/contact_relation`
    ///
    /// Scopes: `contact_edit`.
    pub async fn create(&self, body: &ContactRelationInput) -> Result<ContactRelation> {
        let path = "/2.0/contact_relation".to_owned();
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Search contact relations
    ///
    /// Search contact relations via query. Please refer to the Search section for detailed instructions. The following search fields are supported: * 'contact_id' * 'contact_sub_id' * 'updated_at'
    ///
    /// `POST /2.0/contact_relation/search`
    ///
    /// Scopes: `contact_show`.
    pub async fn search(
        &self,
        search: &Search,
        params: &ListParams,
    ) -> Result<Vec<ContactRelation>> {
        let path = "/2.0/contact_relation/search".to_owned();
        self.bexio
            .json(
                Method::POST,
                &path,
                &params.to_query(),
                json_payload(search)?,
            )
            .await
    }

    /// Every result of [`ContactRelations::search`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn search_all(
        &self,
        search: &Search,
        params: &ListParams,
    ) -> Result<Vec<ContactRelation>> {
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

    /// Fetch a contact relation
    ///
    /// This action fetches a single contact relation
    ///
    /// `GET /2.0/contact_relation/{contact_relation_id}`
    ///
    /// Scopes: `contact_show`.
    pub async fn show(&self, contact_relation_id: i64) -> Result<ContactRelation> {
        let path = format!("/2.0/contact_relation/{contact_relation_id}");
        self.bexio
            .json(Method::GET, &path, &[], Payload::None)
            .await
    }

    /// Edit a contact relation
    ///
    /// This action edits a single contact relation
    ///
    /// `POST /2.0/contact_relation/{contact_relation_id}`
    ///
    /// Scopes: `contact_edit`.
    pub async fn edit(
        &self,
        contact_relation_id: i64,
        body: &ContactRelationInput,
    ) -> Result<ContactRelation> {
        let path = format!("/2.0/contact_relation/{contact_relation_id}");
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Delete a contact relation
    ///
    /// This action permanently deletes a contact relation. It cannot be undone.
    ///
    /// `DELETE /2.0/contact_relation/{contact_relation_id}`
    ///
    /// Scopes: `contact_edit`.
    pub async fn delete(&self, contact_relation_id: i64) -> Result<Success> {
        let path = format!("/2.0/contact_relation/{contact_relation_id}");
        self.bexio
            .json(Method::DELETE, &path, &[], Payload::None)
            .await
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContactRelation {
    /// `id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// References a contact object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub contact_id: Option<i64>,
    /// References a contact object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub contact_sub_id: Option<i64>,
    /// `description`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub description: Option<String>,
    /// `updated_at`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub updated_at: Option<String>,
    /// If set to null, the number will be assigned automatically. Must be a number, can also be used as integer
    #[serde(default, deserialize_with = "lenient::text")]
    pub nr: Option<String>,
    /// Please use the value '1' for companies or '2' for persons
    #[serde(default, deserialize_with = "lenient::integer")]
    pub contact_type_id: Option<i64>,
    /// This field is used as the company name if the field 'contact_type_id' is set to '1'. Otherwise, the field is used as the last name of the person
    #[serde(default, deserialize_with = "lenient::text")]
    pub name_1: Option<String>,
    /// This field is used as the company addition if the field 'contact_type_id' is set to '1'. Otherwise, the field is used as the first name of the person
    #[serde(default, deserialize_with = "lenient::text")]
    pub name_2: Option<String>,
    /// References a salutation object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub salutation_id: Option<i64>,
    /// `salutation_form`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub salutation_form: Option<i64>,
    /// References a title object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub title_id: Option<i64>,
    /// `birthday`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub birthday: Option<String>,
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
    /// `mail`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub mail: Option<String>,
    /// `mail_second`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub mail_second: Option<String>,
    /// `phone_fixed`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub phone_fixed: Option<String>,
    /// `phone_fixed_second`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub phone_fixed_second: Option<String>,
    /// `phone_mobile`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub phone_mobile: Option<String>,
    /// `fax`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub fax: Option<String>,
    /// `url`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub url: Option<String>,
    /// `skype_name`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub skype_name: Option<String>,
    /// `remarks`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub remarks: Option<String>,
    /// References a language object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub language_id: Option<i64>,
    /// `is_lead`.
    ///
    /// Deprecated by bexio.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub is_lead: Option<bool>,
    /// References one ore multiple contact group objects
    #[serde(default, deserialize_with = "lenient::text")]
    pub contact_group_ids: Option<String>,
    /// References one ore multiple contact sector objects
    #[serde(default, deserialize_with = "lenient::text")]
    pub contact_branch_ids: Option<String>,
    /// References a user object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub user_id: Option<i64>,
    /// `owner_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub owner_id: Option<i64>,
    /// base64-encoded image content
    #[serde(default, deserialize_with = "lenient::text")]
    pub profile_image: Option<String>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What to ask for. Everything is optional: `Default::default()` asks for bexio's defaults.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ListParams {
    /// Defines the order of the results. Multiple sort parameters can be combined by using a comma separator. '_asc' and '_desc' can be appended to any parameter to either sort ascending (default) or descending.
    ///
    /// One of: `id`, `contact_id`, `contact_sub_id`, `updated_at`.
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
pub struct ContactRelationInput {
    /// References a contact object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_id: Option<i64>,
    /// References a contact object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_sub_id: Option<i64>,
    /// `description`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}
