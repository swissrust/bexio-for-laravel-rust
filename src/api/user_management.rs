//! User Management.
//!
//! Written by `tools/generate.py` from bexio's API description. Don't edit it by hand.

#![allow(clippy::too_many_arguments, unused_imports)]

use crate::client::{Payload, json_payload, segment};
use crate::{Bexio, Result, Success, lenient};
use laravel::http::Method;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// How many results the methods that fetch everything ask for at a time.
const PAGE: i64 = 500;

/// The operations on user management. Get it with [`Bexio::user_management`].
#[derive(Debug, Clone)]
pub struct UserManagement {
    pub(crate) bexio: Bexio,
}

impl UserManagement {
    /// Fetch a list of users
    ///
    /// This action fetches a list of all users
    ///
    /// `GET /3.0/users`
    ///
    /// Scopes: `general`.
    pub async fn list(&self, params: &ListParams) -> Result<Vec<User>> {
        let path = "/3.0/users".to_owned();
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Every result of [`UserManagement::list`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn list_all(&self, params: &ListParams) -> Result<Vec<User>> {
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

    /// Fetch a user
    ///
    /// This action fetches a single user
    ///
    /// `GET /3.0/users/{user_id}`
    ///
    /// Scopes: `general`.
    pub async fn show(&self, user_id: i64) -> Result<User> {
        let path = format!("/3.0/users/{user_id}");
        self.bexio
            .json(Method::GET, &path, &[], Payload::None)
            .await
    }

    /// Fetch the authenticated user
    ///
    /// This action fetches the user authenticated by the bearer token.
    ///
    /// `GET /3.0/users/me`
    ///
    /// Scopes: `general`.
    pub async fn show_me(&self) -> Result<Me> {
        let path = "/3.0/users/me".to_owned();
        self.bexio
            .json(Method::GET, &path, &[], Payload::None)
            .await
    }

    /// Fetch a list of fictional users
    ///
    /// This action fetches a list of all fictional users. These fictional users can be used in dropdowns but can not log in to the application
    ///
    /// `GET /3.0/fictional_users`
    ///
    /// Scopes: `general`.
    pub async fn list_fictional(&self, params: &ListParams) -> Result<Vec<Fictional>> {
        let path = "/3.0/fictional_users".to_owned();
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Every result of [`UserManagement::list_fictional`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn list_fictional_all(&self, params: &ListParams) -> Result<Vec<Fictional>> {
        let mut params = params.clone();
        let mut all = Vec::new();

        loop {
            params.limit = Some(PAGE);
            params.offset = Some(all.len() as i64);
            let page = self.list_fictional(&params).await?;
            let last = (page.len() as i64) < PAGE;
            all.extend(page);

            if last {
                return Ok(all);
            }
        }
    }

    /// Create a fictional user
    ///
    /// This action creates a new fictional user
    ///
    /// `POST /3.0/fictional_users`
    ///
    /// Scopes: `general`.
    pub async fn create_fictional(&self, body: &FictionalInput) -> Result<Fictional> {
        let path = "/3.0/fictional_users".to_owned();
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Fetch a fictional User
    ///
    /// This action fetches a single fictional user
    ///
    /// `GET /3.0/fictional_users/{fictional_user_id}`
    ///
    /// Scopes: `general`.
    pub async fn show_fictional(&self, fictional_user_id: i64) -> Result<Fictional> {
        let path = format!("/3.0/fictional_users/{fictional_user_id}");
        self.bexio
            .json(Method::GET, &path, &[], Payload::None)
            .await
    }

    /// Update a fictional User
    ///
    /// This action updates an existing fictional user
    ///
    /// `PATCH /3.0/fictional_users/{fictional_user_id}`
    ///
    /// Scopes: `general`.
    pub async fn update_fictional(
        &self,
        fictional_user_id: i64,
        body: &FictionalInput,
    ) -> Result<Fictional> {
        let path = format!("/3.0/fictional_users/{fictional_user_id}");
        self.bexio
            .json(Method::PATCH, &path, &[], json_payload(body)?)
            .await
    }

    /// Delete a fictional user
    ///
    /// This action permanently deletes a fictional user. It cannot be undone.
    ///
    /// `DELETE /3.0/fictional_users/{fictional_user_id}`
    ///
    /// Scopes: `general`.
    pub async fn delete_fictional(&self, fictional_user_id: i64) -> Result<Success> {
        let path = format!("/3.0/fictional_users/{fictional_user_id}");
        self.bexio
            .json(Method::DELETE, &path, &[], Payload::None)
            .await
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct User {
    /// The id of the main resource
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// `salutation_type`.
    ///
    /// One of: `male`, `female`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub salutation_type: Option<String>,
    /// The first name of the user
    #[serde(default, deserialize_with = "lenient::text")]
    pub firstname: Option<String>,
    /// The last name of the user
    #[serde(default, deserialize_with = "lenient::text")]
    pub lastname: Option<String>,
    /// The email address of the user. Please note that an email address can only be used once for users.
    #[serde(default, deserialize_with = "lenient::text")]
    pub email: Option<String>,
    /// Whether the user is a superadmin or not. Please note this field is only included if the user has the necessary admin rights.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub is_superadmin: Option<bool>,
    /// Whether the user is an accountant or not. Please note this field is only included if the user has the necessary admin rights.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub is_accountant: Option<bool>,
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

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Me {
    /// The id of the main resource
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// `salutation_type`.
    ///
    /// One of: `male`, `female`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub salutation_type: Option<String>,
    /// The first name of the user
    #[serde(default, deserialize_with = "lenient::text")]
    pub firstname: Option<String>,
    /// The last name of the user
    #[serde(default, deserialize_with = "lenient::text")]
    pub lastname: Option<String>,
    /// The email address of the user. Please note that an email address can only be used once for users.
    #[serde(default, deserialize_with = "lenient::text")]
    pub email: Option<String>,
    /// Whether the user is a superadmin or not. Please note this field is only included if the user has the necessary admin rights.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub is_superadmin: Option<bool>,
    /// Whether the user is an accountant or not. Please note this field is only included if the user has the necessary admin rights.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub is_accountant: Option<bool>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Fictional {
    /// The id of the main resource
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// `salutation_type`.
    ///
    /// One of: `male`, `female`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub salutation_type: Option<String>,
    /// The first name of the fictional user
    #[serde(default, deserialize_with = "lenient::text")]
    pub firstname: Option<String>,
    /// The last name of the fictional user
    #[serde(default, deserialize_with = "lenient::text")]
    pub lastname: Option<String>,
    /// The email address of the fictional user. Please note that an email address can only be used once for both regular and fictional users.
    #[serde(default, deserialize_with = "lenient::text")]
    pub email: Option<String>,
    /// A reference to a title
    #[serde(default, deserialize_with = "lenient::integer")]
    pub title_id: Option<i64>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What to send.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct FictionalInput {
    /// `salutation_type`.
    ///
    /// One of: `male`, `female`.
    pub salutation_type: String,
    /// The first name of the fictional user
    pub firstname: String,
    /// The last name of the fictional user
    pub lastname: String,
    /// The email address of the fictional user. Please note that an email address can only be used once for both regular and fictional users.
    pub email: String,
    /// A reference to a title
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title_id: Option<i64>,
}

impl FictionalInput {
    /// With what bexio requires. Set the rest on the fields.
    pub fn new(
        salutation_type: impl Into<String>,
        firstname: impl Into<String>,
        lastname: impl Into<String>,
        email: impl Into<String>,
    ) -> Self {
        Self {
            salutation_type: salutation_type.into(),
            firstname: firstname.into(),
            lastname: lastname.into(),
            email: email.into(),
            ..Self::default()
        }
    }
}
