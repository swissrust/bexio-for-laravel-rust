//! Contacts.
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

/// The operations on contacts. Get it with [`Bexio::contacts`].
#[derive(Debug, Clone)]
pub struct Contacts {
    pub(crate) bexio: Bexio,
}

impl Contacts {
    /// Fetch a list of contacts
    ///
    /// This action fetches a list of all contacts
    ///
    /// `GET /2.0/contact`
    ///
    /// Scopes: `contact_show`.
    pub async fn list(&self, params: &ListParams) -> Result<Vec<Contact>> {
        let path = "/2.0/contact".to_owned();
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Every result of [`Contacts::list`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn list_all(&self, params: &ListParams) -> Result<Vec<Contact>> {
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

    /// Create contact
    ///
    /// This action creates a new contact
    ///
    /// `POST /2.0/contact`
    ///
    /// Scopes: `contact_edit`.
    pub async fn create(&self, body: &ContactInput) -> Result<Contact> {
        let path = "/2.0/contact".to_owned();
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Search contacts
    ///
    /// Search contacts via query. Please refer to the Search section for detailed instructions. The following search fields are supported: * 'id' * 'name_1' * 'name_2' * 'nr' * 'address' * 'mail' * 'mail_second' * 'postcode' * 'city' * 'country_id' * 'contact_group_ids' * 'contact_type_id' * 'updated_at' * 'user_id' * 'phone_fixed' * 'phone_mobile' * 'fax'
    ///
    /// `POST /2.0/contact/search`
    ///
    /// Scopes: `contact_show`.
    pub async fn search(&self, search: &Search, params: &ListParams) -> Result<Vec<Contact>> {
        let path = "/2.0/contact/search".to_owned();
        self.bexio
            .json(
                Method::POST,
                &path,
                &params.to_query(),
                json_payload(search)?,
            )
            .await
    }

    /// Every result of [`Contacts::search`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn search_all(&self, search: &Search, params: &ListParams) -> Result<Vec<Contact>> {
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

    /// Fetch a contact
    ///
    /// This action fetches a single contact
    ///
    /// `GET /2.0/contact/{contact_id}`
    ///
    /// Scopes: `contact_show`.
    pub async fn show(&self, contact_id: i64, params: &ShowParams) -> Result<Contact> {
        let path = format!("/2.0/contact/{contact_id}");
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Edit a contact
    ///
    /// This action edits a single contact
    ///
    /// `POST /2.0/contact/{contact_id}`
    ///
    /// Scopes: `contact_edit`.
    pub async fn edit(&self, contact_id: i64, body: &ContactInput) -> Result<Contact> {
        let path = format!("/2.0/contact/{contact_id}");
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Delete a contact
    ///
    /// This action deletes a contact. Please note that a contact is marked as deleted and can still be accessed by using the "show deleted contacts" filter.
    ///
    /// `DELETE /2.0/contact/{contact_id}`
    ///
    /// Scopes: `contact_edit`.
    pub async fn delete(&self, contact_id: i64) -> Result<Success> {
        let path = format!("/2.0/contact/{contact_id}");
        self.bexio
            .json(Method::DELETE, &path, &[], Payload::None)
            .await
    }

    /// Bulk create contacts
    ///
    /// This action creates multiple contacts in one request
    ///
    /// `POST /2.0/contact/_bulk_create`
    ///
    /// Scopes: `contact_edit`.
    pub async fn bulk_create(&self, body: &[ContactInput]) -> Result<Vec<BulkCreateAnswer>> {
        let path = "/2.0/contact/_bulk_create".to_owned();
        self.bexio
            .json(Method::POST, &path, &[], json_payload(&body)?)
            .await
    }

    /// Restore a contact
    ///
    /// This action restores an archived contact.
    ///
    /// `PATCH /2.0/contact/{contact_id}/restore`
    ///
    /// Scopes: `contact_edit`.
    pub async fn restore(&self, contact_id: i64) -> Result<Success> {
        let path = format!("/2.0/contact/{contact_id}/restore");
        self.bexio
            .json(Method::PATCH, &path, &[], Payload::None)
            .await
    }
}

/// What to ask for. Everything is optional: `Default::default()` asks for bexio's defaults.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ShowParams {
    /// Show archived elements only
    pub show_archived: Option<bool>,
}

impl ShowParams {
    fn to_query(&self) -> Vec<(String, String)> {
        let mut query = Vec::new();
        if let Some(value) = &self.show_archived {
            query.push(("show_archived".to_owned(), value.to_string()));
        }
        query
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Contact {
    /// `id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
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
    /// `updated_at`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub updated_at: Option<String>,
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
    /// One of: `id`, `nr`, `name_1`, `updated_at`.
    pub order_by: Option<String>,
    /// Limit the number of results (max is 2000)
    pub limit: Option<i64>,
    /// Skip over a number of elements by specifying an offset value for the query
    pub offset: Option<i64>,
    /// Show archived elements only
    pub show_archived: Option<bool>,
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
        if let Some(value) = &self.show_archived {
            query.push(("show_archived".to_owned(), value.to_string()));
        }
        query
    }
}

/// What to send.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct ContactInput {
    /// If set to null, the number will be assigned automatically. Must be a number, can also be used as integer
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nr: Option<String>,
    /// Please use the value '1' for companies or '2' for persons
    pub contact_type_id: i64,
    /// This field is used as the company name if the field 'contact_type_id' is set to '1'. Otherwise, the field is used as the last name of the person
    pub name_1: String,
    /// This field is used as the company addition if the field 'contact_type_id' is set to '1'. Otherwise, the field is used as the first name of the person
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_2: Option<String>,
    /// References a salutation object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub salutation_id: Option<i64>,
    /// `salutation_form`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub salutation_form: Option<i64>,
    /// References a title object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title_id: Option<i64>,
    /// `birthday`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub birthday: Option<String>,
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
    /// `mail`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mail: Option<String>,
    /// `mail_second`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mail_second: Option<String>,
    /// `phone_fixed`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_fixed: Option<String>,
    /// `phone_fixed_second`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_fixed_second: Option<String>,
    /// `phone_mobile`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_mobile: Option<String>,
    /// `fax`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fax: Option<String>,
    /// `url`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// `skype_name`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skype_name: Option<String>,
    /// `remarks`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<String>,
    /// References a language object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language_id: Option<i64>,
    /// References one ore multiple contact group objects
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_group_ids: Option<String>,
    /// References one ore multiple contact sector objects
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_branch_ids: Option<String>,
    /// References a user object
    pub user_id: i64,
    /// `owner_id`.
    pub owner_id: i64,
}

impl ContactInput {
    /// With what bexio requires. Set the rest on the fields.
    pub fn new(
        contact_type_id: i64,
        name_1: impl Into<String>,
        user_id: i64,
        owner_id: i64,
    ) -> Self {
        Self {
            contact_type_id,
            name_1: name_1.into(),
            user_id,
            owner_id,
            ..Self::default()
        }
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BulkCreateAnswer {
    /// `id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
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
    /// `updated_at`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub updated_at: Option<String>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}
