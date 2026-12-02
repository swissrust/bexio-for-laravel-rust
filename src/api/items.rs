//! Items.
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

/// The operations on items. Get it with [`Bexio::items`].
#[derive(Debug, Clone)]
pub struct Items {
    pub(crate) bexio: Bexio,
}

impl Items {
    /// Fetch a list of items
    ///
    /// This action fetches a list of all items / products
    ///
    /// `GET /2.0/article`
    ///
    /// Scopes: `article_show`.
    pub async fn list(&self, params: &ListParams) -> Result<Vec<Item>> {
        let path = "/2.0/article".to_owned();
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Every result of [`Items::list`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn list_all(&self, params: &ListParams) -> Result<Vec<Item>> {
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

    /// Create item
    ///
    /// This action creates a new item
    ///
    /// `POST /2.0/article`
    ///
    /// Scopes: `article_edit`.
    pub async fn create(&self, body: &ItemInput) -> Result<Item> {
        let path = "/2.0/article".to_owned();
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Search items
    ///
    /// Search items via query. Please refer to the Search section for detailed instructions. The following search fields are supported: * 'intern_name' * 'intern_code'
    ///
    /// `POST /2.0/article/search`
    ///
    /// Scopes: `article_show`.
    pub async fn search(&self, search: &Search, params: &ListParams) -> Result<Vec<Item>> {
        let path = "/2.0/article/search".to_owned();
        self.bexio
            .json(
                Method::POST,
                &path,
                &params.to_query(),
                json_payload(search)?,
            )
            .await
    }

    /// Every result of [`Items::search`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn search_all(&self, search: &Search, params: &ListParams) -> Result<Vec<Item>> {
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

    /// Fetch an item
    ///
    /// This action fetches a single item
    ///
    /// `GET /2.0/article/{article_id}`
    ///
    /// Scopes: `article_show`.
    pub async fn show(&self, article_id: i64) -> Result<Item> {
        let path = format!("/2.0/article/{article_id}");
        self.bexio
            .json(Method::GET, &path, &[], Payload::None)
            .await
    }

    /// Edit an item
    ///
    /// This action edits a single item
    ///
    /// `POST /2.0/article/{article_id}`
    ///
    /// Scopes: `article_edit`.
    pub async fn edit(&self, article_id: i64, body: &ItemUpdate) -> Result<Item> {
        let path = format!("/2.0/article/{article_id}");
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Delete an item
    ///
    /// This action permanently deletes an item. It cannot be undone.
    ///
    /// `DELETE /2.0/article/{article_id}`
    ///
    /// Scopes: `article_edit`.
    pub async fn delete(&self, article_id: i64) -> Result<Success> {
        let path = format!("/2.0/article/{article_id}");
        self.bexio
            .json(Method::DELETE, &path, &[], Payload::None)
            .await
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Item {
    /// `id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// References a user object (Currently, it has no impact, regardless of which user_id is sent.)
    #[serde(default, deserialize_with = "lenient::integer")]
    pub user_id: Option<i64>,
    /// Please use the value '1' for physical products or '2' for services
    #[serde(default, deserialize_with = "lenient::integer")]
    pub article_type_id: Option<i64>,
    /// References a contact object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub contact_id: Option<i64>,
    /// `deliverer_code`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub deliverer_code: Option<String>,
    /// `deliverer_name`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub deliverer_name: Option<String>,
    /// `deliverer_description`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub deliverer_description: Option<String>,
    /// `intern_code`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub intern_code: Option<String>,
    /// `intern_name`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub intern_name: Option<String>,
    /// `intern_description`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub intern_description: Option<String>,
    /// `purchase_price`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub purchase_price: Option<String>,
    /// `sale_price`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub sale_price: Option<String>,
    /// `purchase_total`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub purchase_total: Option<f64>,
    /// `sale_total`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub sale_total: Option<f64>,
    /// References a currency object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub currency_id: Option<i64>,
    /// References a tax object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub tax_income_id: Option<i64>,
    /// References a tax object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub tax_id: Option<i64>,
    /// References a tax object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub tax_expense_id: Option<i64>,
    /// References a unit object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub unit_id: Option<i64>,
    /// Requires 'stock_edit' scope to work.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub is_stock: Option<bool>,
    /// References a stock location object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub stock_id: Option<i64>,
    /// References a stock area object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub stock_place_id: Option<i64>,
    /// Please note that the stock number can only be set if no bookings for this product have been made.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub stock_nr: Option<i64>,
    /// `stock_min_nr`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub stock_min_nr: Option<i64>,
    /// `stock_reserved_nr`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub stock_reserved_nr: Option<i64>,
    /// `stock_available_nr`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub stock_available_nr: Option<i64>,
    /// `stock_picked_nr`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub stock_picked_nr: Option<i64>,
    /// `stock_disposed_nr`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub stock_disposed_nr: Option<i64>,
    /// `stock_ordered_nr`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub stock_ordered_nr: Option<i64>,
    /// `width`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub width: Option<i64>,
    /// `height`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub height: Option<i64>,
    /// `weight`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub weight: Option<i64>,
    /// `volume`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub volume: Option<i64>,
    /// `html_text`.
    ///
    /// Deprecated by bexio.
    #[serde(default, deserialize_with = "lenient::text")]
    pub html_text: Option<String>,
    /// `remarks`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub remarks: Option<String>,
    /// `delivery_price`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub delivery_price: Option<f64>,
    /// `article_group_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub article_group_id: Option<i64>,
    /// References an account object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub account_id: Option<i64>,
    /// References an account object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub expense_account_id: Option<i64>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What to ask for. Everything is optional: `Default::default()` asks for bexio's defaults.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ListParams {
    /// Defines the order of the results. Multiple sort parameters can be combined by using a comma separator. '_asc' and '_desc' can be appended to any parameter to either sort ascending (default) or descending.
    ///
    /// One of: `id`, `intern_name`.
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
pub struct ItemInput {
    /// References a user object (Currently, it has no impact, regardless of which user_id is sent.)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<i64>,
    /// Please use the value '1' for physical products or '2' for services
    #[serde(skip_serializing_if = "Option::is_none")]
    pub article_type_id: Option<i64>,
    /// References a contact object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_id: Option<i64>,
    /// `deliverer_code`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deliverer_code: Option<String>,
    /// `deliverer_name`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deliverer_name: Option<String>,
    /// `deliverer_description`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deliverer_description: Option<String>,
    /// `intern_code`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub intern_code: Option<String>,
    /// `intern_name`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub intern_name: Option<String>,
    /// `intern_description`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub intern_description: Option<String>,
    /// `purchase_price`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purchase_price: Option<String>,
    /// `sale_price`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sale_price: Option<String>,
    /// `purchase_total`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purchase_total: Option<f64>,
    /// `sale_total`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sale_total: Option<f64>,
    /// References a currency object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency_id: Option<i64>,
    /// References a tax object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_income_id: Option<i64>,
    /// References a tax object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_expense_id: Option<i64>,
    /// References a unit object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_id: Option<i64>,
    /// Requires 'stock_edit' scope to work.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_stock: Option<bool>,
    /// References a stock location object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stock_id: Option<i64>,
    /// References a stock area object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stock_place_id: Option<i64>,
    /// Please note that the stock number can only be set if no bookings for this product have been made.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stock_nr: Option<i64>,
    /// `stock_min_nr`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stock_min_nr: Option<i64>,
    /// `width`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<i64>,
    /// `height`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<i64>,
    /// `weight`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weight: Option<i64>,
    /// `volume`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub volume: Option<i64>,
    /// `html_text`.
    ///
    /// Deprecated by bexio.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub html_text: Option<String>,
    /// `remarks`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<String>,
    /// `delivery_price`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivery_price: Option<f64>,
    /// `article_group_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub article_group_id: Option<i64>,
    /// References an account object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<i64>,
    /// References an account object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expense_account_id: Option<i64>,
}

/// What to send.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct ItemUpdate {
    /// References a user object (Currently, it has no impact, regardless of which user_id is sent.)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<i64>,
    /// References a contact object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_id: Option<i64>,
    /// `deliverer_code`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deliverer_code: Option<String>,
    /// `deliverer_name`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deliverer_name: Option<String>,
    /// `deliverer_description`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deliverer_description: Option<String>,
    /// `intern_code`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub intern_code: Option<String>,
    /// `intern_name`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub intern_name: Option<String>,
    /// `intern_description`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub intern_description: Option<String>,
    /// `purchase_price`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purchase_price: Option<String>,
    /// `sale_price`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sale_price: Option<String>,
    /// `purchase_total`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purchase_total: Option<f64>,
    /// `sale_total`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sale_total: Option<f64>,
    /// References a currency object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency_id: Option<i64>,
    /// References a tax object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_income_id: Option<i64>,
    /// References a tax object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_expense_id: Option<i64>,
    /// References a unit object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_id: Option<i64>,
    /// Requires 'stock_edit' scope to work.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_stock: Option<bool>,
    /// References a stock location object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stock_id: Option<i64>,
    /// References a stock area object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stock_place_id: Option<i64>,
    /// Please note that the stock number can only be set if no bookings for this product have been made.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stock_nr: Option<i64>,
    /// `stock_min_nr`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stock_min_nr: Option<i64>,
    /// `width`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<i64>,
    /// `height`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<i64>,
    /// `weight`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weight: Option<i64>,
    /// `volume`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub volume: Option<i64>,
    /// `html_text`.
    ///
    /// Deprecated by bexio.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub html_text: Option<String>,
    /// `remarks`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<String>,
    /// `delivery_price`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivery_price: Option<f64>,
    /// `article_group_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub article_group_id: Option<i64>,
    /// References an account object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<i64>,
    /// References an account object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expense_account_id: Option<i64>,
}
