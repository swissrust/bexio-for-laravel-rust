//! Document Settings.
//!
//! Written by `tools/generate.py` from bexio's API description. Don't edit it by hand.

#![allow(clippy::too_many_arguments, unused_imports)]

use crate::client::{Payload, json_payload, segment};
use crate::{Bexio, Result, lenient};
use laravel::http::Method;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The operations on document settings. Get it with [`Bexio::document_settings`].
#[derive(Debug, Clone)]
pub struct DocumentSettings {
    pub(crate) bexio: Bexio,
}

impl DocumentSettings {
    /// Fetch a list of document settings
    ///
    /// This action fetches a list of all document settings
    ///
    /// `GET /2.0/kb_item_setting`
    ///
    /// Scopes: `general`.
    pub async fn list(&self, params: &ListParams) -> Result<Vec<DocumentSetting>> {
        let path = "/2.0/kb_item_setting".to_owned();
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }
}

/// What to ask for. Everything is optional: `Default::default()` asks for bexio's defaults.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ListParams {
    /// Defines the order of the results. Multiple sort parameters can be combined by using a comma separator. '_asc' and '_desc' can be appended to any parameter to either sort ascending (default) or descending.
    ///
    /// One of: `id`, `text`.
    pub order_by: Option<String>,
}

impl ListParams {
    fn to_query(&self) -> Vec<(String, String)> {
        let mut query = Vec::new();
        if let Some(value) = &self.order_by {
            query.push(("order_by".to_owned(), value.to_string()));
        }
        query
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct DocumentSetting {
    /// `id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// `text`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub text: Option<String>,
    /// `kb_item_class`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub kb_item_class: Option<String>,
    /// `enumeration_format`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub enumeration_format: Option<String>,
    /// `use_automatic_enumeration`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub use_automatic_enumeration: Option<bool>,
    /// `use_yearly_enumeration`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub use_yearly_enumeration: Option<bool>,
    /// `next_nr`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub next_nr: Option<i64>,
    /// `nr_min_length`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub nr_min_length: Option<i64>,
    /// `default_time_period_in_days`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub default_time_period_in_days: Option<i64>,
    /// `default_logopaper_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub default_logopaper_id: Option<i64>,
    /// References a language object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub default_language_id: Option<i64>,
    /// References a bank account object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub default_client_bank_account_new_id: Option<i64>,
    /// References a currency object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub default_currency_id: Option<i64>,
    /// `default_mwst_type`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub default_mwst_type: Option<i64>,
    /// `default_mwst_is_net`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub default_mwst_is_net: Option<bool>,
    /// `default_nb_decimals_amount`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub default_nb_decimals_amount: Option<i64>,
    /// `default_nb_decimals_price`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub default_nb_decimals_price: Option<i64>,
    /// `default_show_position_taxes`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub default_show_position_taxes: Option<bool>,
    /// `default_title`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub default_title: Option<String>,
    /// `default_show_esr_on_same_page`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub default_show_esr_on_same_page: Option<bool>,
    /// References a payment type object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub default_payment_type_id: Option<i64>,
    /// `kb_terms_of_payment_template_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub kb_terms_of_payment_template_id: Option<i64>,
    /// `default_show_total`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub default_show_total: Option<bool>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}
