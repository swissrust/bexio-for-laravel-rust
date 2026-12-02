//! Account Groups.
//!
//! Written by `tools/generate.py` from bexio's API description. Don't edit it by hand.

#![allow(clippy::too_many_arguments, unused_imports)]

use crate::client::{Payload, json_payload, segment};
use crate::{Bexio, Result, lenient};
use laravel::http::Method;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// How many results the methods that fetch everything ask for at a time.
const PAGE: i64 = 500;

/// The operations on account groups. Get it with [`Bexio::account_groups`].
#[derive(Debug, Clone)]
pub struct AccountGroups {
    pub(crate) bexio: Bexio,
}

impl AccountGroups {
    /// Fetch a list of account groups
    ///
    /// This action fetches a list of all account groups
    ///
    /// `GET /2.0/account_groups`
    pub async fn list(&self, params: &ListParams) -> Result<Vec<AccountGroup>> {
        let path = "/2.0/account_groups".to_owned();
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Every result of [`AccountGroups::list`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn list_all(&self, params: &ListParams) -> Result<Vec<AccountGroup>> {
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
pub struct AccountGroup {
    /// The id of the account group
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// The uuid of the account group
    #[serde(default, deserialize_with = "lenient::text")]
    pub uuid: Option<String>,
    /// The number of the account group
    #[serde(default, deserialize_with = "lenient::text")]
    pub account_no: Option<String>,
    /// The name of the account group
    #[serde(default, deserialize_with = "lenient::text")]
    pub name: Option<String>,
    /// The id of the parent account group, references an account group
    #[serde(default, deserialize_with = "lenient::integer")]
    pub parent_fibu_account_group_id: Option<i64>,
    /// Whether the account group is active. If the account group is inactive, accounts in this account group can not be used for new bookings.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub is_active: Option<bool>,
    /// Determines if the account is locked. Locked accounts can not be edited or deleted.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub is_locked: Option<bool>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}
