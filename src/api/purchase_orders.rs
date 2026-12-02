//! Purchase Orders.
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

/// The operations on purchase orders. Get it with [`Bexio::purchase_orders`].
#[derive(Debug, Clone)]
pub struct PurchaseOrders {
    pub(crate) bexio: Bexio,
}

impl PurchaseOrders {
    /// Fetch a list of purchase orders
    ///
    /// This action fetches a list of article orders
    ///
    /// `GET /3.0/purchase_orders`
    ///
    /// Scopes: `kb_article_order_show`.
    pub async fn list(&self, params: &ListParams) -> Result<Vec<PurchaseOrder>> {
        let path = "/3.0/purchase_orders".to_owned();
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Every result of [`PurchaseOrders::list`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn list_all(&self, params: &ListParams) -> Result<Vec<PurchaseOrder>> {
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

    /// Create a purchase order
    ///
    /// This action creates a new purchase order
    ///
    /// `POST /3.0/purchase_orders`
    ///
    /// Scopes: `kb_article_order_edit`.
    pub async fn create(&self, body: &PurchaseOrderInput) -> Result<PurchaseOrder> {
        let path = "/3.0/purchase_orders".to_owned();
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Fetch a single purchase order
    ///
    /// This action fetches a single purchase order
    ///
    /// `GET /3.0/purchase_orders/{purchase_order_id}`
    ///
    /// Scopes: `kb_article_order_show`.
    pub async fn show(&self, purchase_order_id: i64) -> Result<PurchaseOrder> {
        let path = format!("/3.0/purchase_orders/{purchase_order_id}");
        self.bexio
            .json(Method::GET, &path, &[], Payload::None)
            .await
    }

    /// Update a single purchase order
    ///
    /// This action updates a purchase order.
    ///
    /// `PUT /3.0/purchase_orders/{purchase_order_id}`
    ///
    /// Scopes: `kb_article_order_edit`.
    pub async fn update(
        &self,
        purchase_order_id: i64,
        body: &PurchaseOrderUpdate,
    ) -> Result<PurchaseOrder> {
        let path = format!("/3.0/purchase_orders/{purchase_order_id}");
        self.bexio
            .json(Method::PUT, &path, &[], json_payload(body)?)
            .await
    }

    /// Delete a purchase order
    ///
    /// This action permanently deletes a purchase order. It cannot be undone.
    ///
    /// `DELETE /3.0/purchase_orders/{purchase_order_id}`
    ///
    /// Scopes: `kb_article_order_edit`.
    pub async fn delete(&self, purchase_order_id: i64) -> Result<Success> {
        let path = format!("/3.0/purchase_orders/{purchase_order_id}");
        self.bexio
            .json(Method::DELETE, &path, &[], Payload::None)
            .await
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PurchaseOrderLanguage {
    /// `id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// `name`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub name: Option<String>,
    /// `decimalpoint`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub decimalpoint: Option<String>,
    /// `thousandsseparator`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub thousandsseparator: Option<String>,
    /// `iso_639_1`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub iso_639_1: Option<String>,
    /// `date_format`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub date_format: Option<String>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PurchaseOrderCurrency {
    /// `id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// `name`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub name: Option<String>,
    /// The round factor of the currency. E.g.: In order to round CHF to 5 Rp. the round_factor must be set to 0.05
    #[serde(default, deserialize_with = "lenient::number")]
    pub round_factor: Option<f64>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PurchaseOrder {
    /// The id of the purchase order
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// `document_nr`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub document_nr: Option<String>,
    /// `kb_payment_template_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub kb_payment_template_id: Option<i64>,
    /// References a payment type object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub payment_type_id: Option<i64>,
    /// `title`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub title: Option<String>,
    /// References a contact object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub contact_id: Option<i64>,
    /// References a contact object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub contact_sub_id: Option<i64>,
    /// `template_slug`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub template_slug: Option<String>,
    /// References a user object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub user_id: Option<i64>,
    /// References a project object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub project_id: Option<i64>,
    /// `logopaper_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub logopaper_id: Option<i64>,
    /// `language`.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub language: Option<PurchaseOrderLanguage>,
    /// References a language object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub language_id: Option<i64>,
    /// References a bank account object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub bank_account_id: Option<i64>,
    /// `currency`.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub currency: Option<PurchaseOrderCurrency>,
    /// References a currency object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub currency_id: Option<i64>,
    /// `header`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub header: Option<String>,
    /// `footer`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub footer: Option<String>,
    /// `total_rounding_difference`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub total_rounding_difference: Option<f64>,
    /// Possible values are * 'included' - included means that the tax is included in the total price * 'excluded' - excluded means that the tax is excluded from the total price * 'exempt' - exempt means that no tax is charged
    ///
    /// One of: `included`, `excluded`, `exempt`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub mwst_type: Option<String>,
    /// This value affects the total if the field 'mwst_type' has been set to 0. 'false' = Taxes are included in the total 'true' = Taxes will be added to the total
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub mwst_is_net: Option<bool>,
    /// `is_compact_view`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub is_compact_view: Option<bool>,
    /// `show_position_taxes`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub show_position_taxes: Option<bool>,
    /// References a user object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub salesman_user_id: Option<i64>,
    /// `is_valid_from`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub is_valid_from: Option<String>,
    /// `is_valid_to`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub is_valid_to: Option<String>,
    /// `delivery_address_type`.
    ///
    /// One of: `contact_address`, `manual`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub delivery_address_type: Option<String>,
    /// The contact address for the document. Newlines are in the format '\n'
    #[serde(default, deserialize_with = "lenient::text")]
    pub contact_address_manual: Option<String>,
    /// The delivery address for order. Newlines are in the format '\n'
    #[serde(default, deserialize_with = "lenient::text")]
    pub delivery_address_manual: Option<String>,
    /// The maximum number of decimal digits to display for amounts (number of items).
    #[serde(default, deserialize_with = "lenient::integer")]
    pub nb_decimals_amount: Option<i64>,
    /// The maximum number of decimal digits to display for prices (line item prices, totals, etc.).
    #[serde(default, deserialize_with = "lenient::integer")]
    pub nb_decimals_price: Option<i64>,
    /// | value | description | |-----|------| | 22 | Draft | | 23 | Open | | 24 | Partly | | 25 | Done | | 26 | Canceled |
    ///
    /// One of: `22`, `23`, `24`, `25`, `26`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub kb_item_status_id: Option<i64>,
    /// Additional text which is displayed below the terms of payment
    #[serde(default, deserialize_with = "lenient::text")]
    pub terms_of_payment_text: Option<String>,
    /// A reference which can be added to the document by the client.
    #[serde(default, deserialize_with = "lenient::text")]
    pub reference: Option<String>,
    /// This field can only be read and edited by the api. It can be used to save references to other systems.
    #[serde(default, deserialize_with = "lenient::text")]
    pub api_reference: Option<String>,
    /// The mail address of the company
    #[serde(default, deserialize_with = "lenient::text")]
    pub mail: Option<String>,
    /// `viewed_by_client_at`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub viewed_by_client_at: Option<String>,
    /// `is_valid_until`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub is_valid_until: Option<String>,
    /// Creation date of the purchase order
    #[serde(default, deserialize_with = "lenient::text")]
    pub created_at: Option<String>,
    /// Last time when purchase order was updated
    #[serde(default, deserialize_with = "lenient::text")]
    pub updated_at: Option<String>,
    /// `custom_translations`.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub custom_translations: Option<Value>,
    /// `date_format`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub date_format: Option<String>,
    /// A purchase order can have multiple line items (positions). Please note that the line items must be grouped by required, optional and discount positions.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub positions: Option<PurchaseOrderPositions>,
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

/// What to send.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct PurchaseOrderInputLanguage {
    /// `id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i64>,
    /// `name`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// `decimalpoint`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decimalpoint: Option<String>,
    /// `thousandsseparator`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thousandsseparator: Option<String>,
    /// `iso_639_1`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub iso_639_1: Option<String>,
    /// `date_format`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_format: Option<String>,
}

/// What to send.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct PurchaseOrderInputCurrency {
    /// `id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i64>,
    /// `name`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The round factor of the currency. E.g.: In order to round CHF to 5 Rp. the round_factor must be set to 0.05
    #[serde(skip_serializing_if = "Option::is_none")]
    pub round_factor: Option<f64>,
}

/// What to send.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct PurchaseOrderInputPositionsDiscountItem {
    /// `type`.
    ///
    /// One of: `discount`.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<String>,
    /// `pos`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pos: Option<String>,
    /// `is_optional`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_optional: Option<bool>,
    /// `id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i64>,
    /// `text`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// `is_percentual`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_percentual: Option<bool>,
    /// `value`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<f64>,
    /// `discount_total`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_total: Option<f64>,
}

/// A purchase order can have multiple line items (positions). Please note that the line items must be grouped by required, optional and discount positions.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct PurchaseOrderInputPositions {
    /// Can contain multiple required positions
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required: Option<Vec<Value>>,
    /// Can contain multiple optional positions
    #[serde(skip_serializing_if = "Option::is_none")]
    pub optional: Option<Vec<Value>>,
    /// Can contain multiple discount positions
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount: Option<Vec<PurchaseOrderInputPositionsDiscountItem>>,
}

/// What to send.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct PurchaseOrderInput {
    /// The id of the purchase order
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i64>,
    /// `document_nr`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document_nr: Option<String>,
    /// `kb_payment_template_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kb_payment_template_id: Option<i64>,
    /// References a payment type object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_type_id: Option<i64>,
    /// `title`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// References a contact object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_id: Option<i64>,
    /// References a contact object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_sub_id: Option<i64>,
    /// `template_slug`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_slug: Option<String>,
    /// References a user object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<i64>,
    /// References a project object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_id: Option<i64>,
    /// `logopaper_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logopaper_id: Option<i64>,
    /// `language`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<PurchaseOrderInputLanguage>,
    /// References a language object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language_id: Option<i64>,
    /// References a bank account object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bank_account_id: Option<i64>,
    /// `currency`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<PurchaseOrderInputCurrency>,
    /// References a currency object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency_id: Option<i64>,
    /// `header`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub header: Option<String>,
    /// `footer`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub footer: Option<String>,
    /// Possible values are * 'included' - included means that the tax is included in the total price * 'excluded' - excluded means that the tax is excluded from the total price * 'exempt' - exempt means that no tax is charged
    ///
    /// One of: `included`, `excluded`, `exempt`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mwst_type: Option<String>,
    /// This value affects the total if the field 'mwst_type' has been set to 0. 'false' = Taxes are included in the total 'true' = Taxes will be added to the total
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mwst_is_net: Option<bool>,
    /// `is_compact_view`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_compact_view: Option<bool>,
    /// `show_position_taxes`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show_position_taxes: Option<bool>,
    /// References a user object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub salesman_user_id: Option<i64>,
    /// `is_valid_from`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_valid_from: Option<String>,
    /// `is_valid_to`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_valid_to: Option<String>,
    /// `delivery_address_type`.
    ///
    /// One of: `contact_address`, `manual`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivery_address_type: Option<String>,
    /// The contact address for the document. Newlines are in the format '\n'
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_address_manual: Option<String>,
    /// The delivery address for order. Newlines are in the format '\n'
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivery_address_manual: Option<String>,
    /// The maximum number of decimal digits to display for amounts (number of items).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nb_decimals_amount: Option<i64>,
    /// The maximum number of decimal digits to display for prices (line item prices, totals, etc.).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nb_decimals_price: Option<i64>,
    /// Additional text which is displayed below the terms of payment
    #[serde(skip_serializing_if = "Option::is_none")]
    pub terms_of_payment_text: Option<String>,
    /// A reference which can be added to the document by the client.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
    /// This field can only be read and edited by the api. It can be used to save references to other systems.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_reference: Option<String>,
    /// The mail address of the company
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mail: Option<String>,
    /// `is_valid_until`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_valid_until: Option<String>,
    /// Creation date of the purchase order
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Last time when purchase order was updated
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    /// `custom_translations`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_translations: Option<Value>,
    /// `date_format`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_format: Option<String>,
    /// A purchase order can have multiple line items (positions). Please note that the line items must be grouped by required, optional and discount positions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub positions: Option<PurchaseOrderInputPositions>,
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PurchaseOrderPositionsDiscountItem {
    /// `type`.
    ///
    /// One of: `discount`.
    #[serde(rename = "type", default, deserialize_with = "lenient::text")]
    pub type_: Option<String>,
    /// `pos`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub pos: Option<String>,
    /// `is_optional`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub is_optional: Option<bool>,
    /// `id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// `text`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub text: Option<String>,
    /// `is_percentual`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub is_percentual: Option<bool>,
    /// `value`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub value: Option<f64>,
    /// `discount_total`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub discount_total: Option<f64>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// A purchase order can have multiple line items (positions). Please note that the line items must be grouped by required, optional and discount positions.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PurchaseOrderPositions {
    /// Can contain multiple required positions
    #[serde(default, deserialize_with = "lenient::nested")]
    pub required: Option<Vec<Value>>,
    /// Can contain multiple optional positions
    #[serde(default, deserialize_with = "lenient::nested")]
    pub optional: Option<Vec<Value>>,
    /// Can contain multiple discount positions
    #[serde(default, deserialize_with = "lenient::nested")]
    pub discount: Option<Vec<PurchaseOrderPositionsDiscountItem>>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What to send.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct PurchaseOrderUpdate {
    /// The id of the purchase order
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i64>,
    /// `document_nr`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document_nr: Option<String>,
    /// `kb_payment_template_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kb_payment_template_id: Option<i64>,
    /// References a payment type object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_type_id: Option<i64>,
    /// `title`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// References a contact object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_id: Option<i64>,
    /// References a contact object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_sub_id: Option<i64>,
    /// `template_slug`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_slug: Option<String>,
    /// References a user object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<i64>,
    /// References a project object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_id: Option<i64>,
    /// `logopaper_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logopaper_id: Option<i64>,
    /// `language`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<PurchaseOrderInputLanguage>,
    /// References a language object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language_id: Option<i64>,
    /// References a bank account object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bank_account_id: Option<i64>,
    /// `currency`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<PurchaseOrderInputCurrency>,
    /// References a currency object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency_id: Option<i64>,
    /// `header`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub header: Option<String>,
    /// `footer`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub footer: Option<String>,
    /// Possible values are * 'included' - included means that the tax is included in the total price * 'excluded' - excluded means that the tax is excluded from the total price * 'exempt' - exempt means that no tax is charged
    ///
    /// One of: `included`, `excluded`, `exempt`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mwst_type: Option<String>,
    /// This value affects the total if the field 'mwst_type' has been set to 0. 'false' = Taxes are included in the total 'true' = Taxes will be added to the total
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mwst_is_net: Option<bool>,
    /// `is_compact_view`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_compact_view: Option<bool>,
    /// `show_position_taxes`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show_position_taxes: Option<bool>,
    /// References a user object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub salesman_user_id: Option<i64>,
    /// `is_valid_from`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_valid_from: Option<String>,
    /// `is_valid_to`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_valid_to: Option<String>,
    /// `delivery_address_type`.
    ///
    /// One of: `contact_address`, `manual`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivery_address_type: Option<String>,
    /// The contact address for the document. Newlines are in the format '\n'
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_address_manual: Option<String>,
    /// The delivery address for order. Newlines are in the format '\n'
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivery_address_manual: Option<String>,
    /// The maximum number of decimal digits to display for amounts (number of items).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nb_decimals_amount: Option<i64>,
    /// The maximum number of decimal digits to display for prices (line item prices, totals, etc.).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nb_decimals_price: Option<i64>,
    /// Additional text which is displayed below the terms of payment
    #[serde(skip_serializing_if = "Option::is_none")]
    pub terms_of_payment_text: Option<String>,
    /// A reference which can be added to the document by the client.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
    /// This field can only be read and edited by the api. It can be used to save references to other systems.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_reference: Option<String>,
    /// The mail address of the company
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mail: Option<String>,
    /// `is_valid_until`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_valid_until: Option<String>,
    /// Creation date of the purchase order
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Last time when purchase order was updated
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    /// `custom_translations`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_translations: Option<Value>,
    /// `date_format`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_format: Option<String>,
}
