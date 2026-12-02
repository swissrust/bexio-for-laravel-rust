//! Reports.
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

/// The operations on reports. Get it with [`Bexio::reports`].
#[derive(Debug, Clone)]
pub struct Reports {
    pub(crate) bexio: Bexio,
}

impl Reports {
    /// Journal
    ///
    /// This action fetches a list of all accounting journal bookings
    ///
    /// `GET /3.0/accounting/journal`
    ///
    /// Scopes: `accounting`.
    pub async fn list_journal_entries(
        &self,
        params: &ListJournalEntriesParams,
    ) -> Result<Vec<JournalEntry>> {
        let path = "/3.0/accounting/journal".to_owned();
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Every result of [`Reports::list_journal_entries`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn list_journal_entries_all(
        &self,
        params: &ListJournalEntriesParams,
    ) -> Result<Vec<JournalEntry>> {
        let mut params = params.clone();
        let mut all = Vec::new();

        loop {
            params.limit = Some(PAGE);
            params.offset = Some(all.len() as i64);
            let page = self.list_journal_entries(&params).await?;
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
pub struct ListJournalEntriesParams {
    /// Can be used to filter for entries after this date
    pub from: Option<String>,
    /// Can be used to filter for entries until this date
    pub to: Option<String>,
    /// Can be used to filter for entries with account with uuid
    pub account_uuid: Option<String>,
    /// Limit the number of results (max is 2000)
    pub limit: Option<i64>,
    /// Skip over a number of elements by specifying an offset value for the query
    pub offset: Option<i64>,
}

impl ListJournalEntriesParams {
    fn to_query(&self) -> Vec<(String, String)> {
        let mut query = Vec::new();
        if let Some(value) = &self.from {
            query.push(("from".to_owned(), value.to_string()));
        }
        if let Some(value) = &self.to {
            query.push(("to".to_owned(), value.to_string()));
        }
        if let Some(value) = &self.account_uuid {
            query.push(("account_uuid".to_owned(), value.to_string()));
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
pub struct JournalEntry {
    /// The id of the journal entry
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// referenced id of the entry
    #[serde(default, deserialize_with = "lenient::integer")]
    pub ref_id: Option<i64>,
    /// referenced uuid of the entry
    #[serde(default, deserialize_with = "lenient::text")]
    pub ref_uuid: Option<String>,
    /// referenced class of the entry
    #[serde(default, deserialize_with = "lenient::text")]
    pub ref_class: Option<String>,
    /// entry date for the entry
    #[serde(default, deserialize_with = "lenient::text")]
    pub date: Option<String>,
    /// The id of the debit account, references an account object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub debit_account_id: Option<i64>,
    /// The id of the credit account, references an account object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub credit_account_id: Option<i64>,
    /// A description for the entry
    #[serde(default, deserialize_with = "lenient::text")]
    pub description: Option<String>,
    /// The total amount of the entry
    #[serde(default, deserialize_with = "lenient::number")]
    pub amount: Option<f64>,
    /// The id of the referenced currency, references a currency object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub currency_id: Option<i64>,
    /// The exchange factor of the currency_id and base_currency_id. Will always be set to 1 if the currency_id is identical to the base_currency_id
    #[serde(default, deserialize_with = "lenient::number")]
    pub currency_factor: Option<f64>,
    /// The id of the currency used in the general ledger, references a currency object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub base_currency_id: Option<i64>,
    /// The total amount of the entry in the currency of the general ledger
    #[serde(default, deserialize_with = "lenient::number")]
    pub base_currency_amount: Option<f64>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}
