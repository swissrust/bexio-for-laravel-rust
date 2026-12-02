//! Accounts.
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

/// The operations on accounts. Get it with [`Bexio::accounts`].
#[derive(Debug, Clone)]
pub struct Accounts {
    pub(crate) bexio: Bexio,
}

impl Accounts {
    /// Fetch a list of accounts
    ///
    /// This action fetches a list of all accounts
    ///
    /// `GET /2.0/accounts`
    pub async fn list(&self, params: &ListParams) -> Result<Vec<Account>> {
        let path = "/2.0/accounts".to_owned();
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Every result of [`Accounts::list`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn list_all(&self, params: &ListParams) -> Result<Vec<Account>> {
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

    /// Search Accounts
    ///
    /// Search accounts via query. Please refer to the Search section for detailed instructions. The following search fields are supported: * 'account_no' * 'fibu_account_group_id' * 'name' * 'account_type'
    ///
    /// `POST /2.0/accounts/search`
    pub async fn search(&self, search: &Search, params: &ListParams) -> Result<Vec<Account>> {
        let path = "/2.0/accounts/search".to_owned();
        self.bexio
            .json(
                Method::POST,
                &path,
                &params.to_query(),
                json_payload(search)?,
            )
            .await
    }

    /// Every result of [`Accounts::search`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn search_all(&self, search: &Search, params: &ListParams) -> Result<Vec<Account>> {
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
pub struct Account {
    /// The id of the account
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// The uuid of the account
    #[serde(default, deserialize_with = "lenient::text")]
    pub uuid: Option<String>,
    /// The id of the associated account
    #[serde(default, deserialize_with = "lenient::text")]
    pub account_no: Option<String>,
    /// The name of the account (as shown in the balance sheet or in the P/L statement)
    #[serde(default, deserialize_with = "lenient::text")]
    pub name: Option<String>,
    /// | value | description | |-----|------| | 1 | earnings | | 2 | expenditures | | 3 | active accounts | | 4 | passive accounts | | 5 | complete accounts (Abschluss) |
    ///
    /// One of: `1`, `2`, `3`, `4`, `5`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub account_type: Option<i64>,
    /// References a tax object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub tax_id: Option<i64>,
    /// The id of the associated account group. References an account group object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub fibu_account_group_id: Option<i64>,
    /// Whether the account is active. If the account is inactive, it can not be used for new bookings.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub is_active: Option<bool>,
    /// Determines if the account is locked. Locked accounts can not be edited or deleted.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub is_locked: Option<bool>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}
