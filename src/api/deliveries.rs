//! Deliveries.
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

/// The operations on deliveries. Get it with [`Bexio::deliveries`].
#[derive(Debug, Clone)]
pub struct Deliveries {
    pub(crate) bexio: Bexio,
}

impl Deliveries {
    /// Fetch a list of deliveries
    ///
    /// This action fetches a list of all deliveries
    ///
    /// `GET /2.0/kb_delivery`
    ///
    /// Scopes: `kb_delivery_show`.
    pub async fn list(&self, params: &ListParams) -> Result<Vec<Delivery>> {
        let path = "/2.0/kb_delivery".to_owned();
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Every result of [`Deliveries::list`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn list_all(&self, params: &ListParams) -> Result<Vec<Delivery>> {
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

    /// Fetch a delivery
    ///
    /// This action fetches a single delivery
    ///
    /// `GET /2.0/kb_delivery/{delivery_id}`
    ///
    /// Scopes: `kb_delivery_show`.
    pub async fn show(&self, delivery_id: i64) -> Result<Delivery> {
        let path = format!("/2.0/kb_delivery/{delivery_id}");
        self.bexio
            .json(Method::GET, &path, &[], Payload::None)
            .await
    }

    /// Issue a delivery
    ///
    /// This action issues a delivery. The delivery must be in the draft status.
    ///
    /// `POST /2.0/kb_delivery/{delivery_id}/issue`
    ///
    /// Scopes: `kb_delivery_edit`.
    pub async fn issue(&self, delivery_id: i64) -> Result<Success> {
        let path = format!("/2.0/kb_delivery/{delivery_id}/issue");
        self.bexio
            .json(Method::POST, &path, &[], Payload::None)
            .await
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct DeliveryTaxsItem {
    /// `percentage`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub percentage: Option<String>,
    /// `value`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub value: Option<String>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Delivery {
    /// `id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// `document_nr`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub document_nr: Option<String>,
    /// `title`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub title: Option<String>,
    /// References a contact object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub contact_id: Option<i64>,
    /// References a contact object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub contact_sub_id: Option<i64>,
    /// References a user object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub user_id: Option<i64>,
    /// `logopaper_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub logopaper_id: Option<i64>,
    /// References a language object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub language_id: Option<i64>,
    /// References a bank account object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub bank_account_id: Option<i64>,
    /// References a currency object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub currency_id: Option<i64>,
    /// `header`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub header: Option<String>,
    /// `footer`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub footer: Option<String>,
    /// `total_gross`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub total_gross: Option<String>,
    /// `total_net`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub total_net: Option<String>,
    /// `total_taxes`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub total_taxes: Option<String>,
    /// `total`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub total: Option<String>,
    /// `total_rounding_difference`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub total_rounding_difference: Option<f64>,
    /// | value | description | |-----|------| | 0 | including taxes | | 1 | excluding taxes | | 2 | exempt from taxes |
    ///
    /// One of: `0`, `1`, `2`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub mwst_type: Option<i64>,
    /// This value affects the total if the field 'mwst_type' has been set to 0. 'false' = Taxes are included in the total 'true' = Taxes will be added to the total
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub mwst_is_net: Option<bool>,
    /// `is_valid_from`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub is_valid_from: Option<String>,
    /// `contact_address`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub contact_address: Option<String>,
    /// `delivery_address_type`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub delivery_address_type: Option<i64>,
    /// `delivery_address`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub delivery_address: Option<String>,
    /// | value | description | |-----|------| | 10 | Draft | | 18 | Done | | 20 | Canceled |
    ///
    /// One of: `10`, `18`, `20`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub kb_item_status_id: Option<i64>,
    /// This field can only be read and edited by the api. It can be used to save references to other systems.
    #[serde(default, deserialize_with = "lenient::text")]
    pub api_reference: Option<String>,
    /// `viewed_by_client_at`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub viewed_by_client_at: Option<String>,
    /// `updated_at`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub updated_at: Option<String>,
    /// `taxs`.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub taxs: Option<Vec<DeliveryTaxsItem>>,
    /// Please note that you can combine multiple positions. This means that an array containing 'KbPositionCustom' and 'KbPositionArticle' positions is valid. **Recommendation**: use a maximum of 150 positions when creating sales documents. Other positions can be added using the item creation endpoint.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub positions: Option<Vec<Value>>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What to ask for. Everything is optional: `Default::default()` asks for bexio's defaults.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ListParams {
    /// Defines the order of the results. Multiple sort parameters can be combined by using a comma separator. '_asc' and '_desc' can be appended to any parameter to either sort ascending (default) or descending.
    ///
    /// One of: `id`, `total`, `total_net`, `total_gross`, `updated_at`.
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
