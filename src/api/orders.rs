//! Orders.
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

/// The operations on orders. Get it with [`Bexio::orders`].
#[derive(Debug, Clone)]
pub struct Orders {
    pub(crate) bexio: Bexio,
}

impl Orders {
    /// Fetch a list of orders
    ///
    /// This action fetches a list of all orders
    ///
    /// `GET /2.0/kb_order`
    ///
    /// Scopes: `kb_order_show`.
    pub async fn list(&self, params: &ListParams) -> Result<Vec<Order>> {
        let path = "/2.0/kb_order".to_owned();
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Every result of [`Orders::list`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn list_all(&self, params: &ListParams) -> Result<Vec<Order>> {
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

    /// Create order
    ///
    /// This action creates a new order
    ///
    /// `POST /2.0/kb_order`
    ///
    /// Scopes: `kb_order_edit`.
    pub async fn create(&self, body: &OrderInput) -> Result<Order> {
        let path = "/2.0/kb_order".to_owned();
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Search orders
    ///
    /// Search orders via query. Please refer to the Search section for detailed instructions. The following search fields are supported: * 'id' * 'kb_item_status_id' * 'document_nr' * 'title' * 'contact_id' * 'contact_sub_id' * 'user_id' * 'currency_id' * 'total_gross' * 'total_net' * 'total' * 'is_valid_from' * 'is_valid_to' * 'updated_at'
    ///
    /// `POST /2.0/kb_order/search`
    ///
    /// Scopes: `kb_order_show`.
    pub async fn search(&self, search: &Search, params: &ListParams) -> Result<Vec<Order>> {
        let path = "/2.0/kb_order/search".to_owned();
        self.bexio
            .json(
                Method::POST,
                &path,
                &params.to_query(),
                json_payload(search)?,
            )
            .await
    }

    /// Every result of [`Orders::search`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn search_all(&self, search: &Search, params: &ListParams) -> Result<Vec<Order>> {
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

    /// Fetch an order
    ///
    /// This action fetches a single order
    ///
    /// `GET /2.0/kb_order/{order_id}`
    ///
    /// Scopes: `kb_order_show`.
    pub async fn show(&self, order_id: i64) -> Result<Order> {
        let path = format!("/2.0/kb_order/{order_id}");
        self.bexio
            .json(Method::GET, &path, &[], Payload::None)
            .await
    }

    /// Edit an order
    ///
    /// This action edits a single order
    ///
    /// `POST /2.0/kb_order/{order_id}`
    ///
    /// Scopes: `kb_order_edit`.
    pub async fn edit(&self, order_id: i64, body: &OrderUpdate) -> Result<Order> {
        let path = format!("/2.0/kb_order/{order_id}");
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Delete an order
    ///
    /// This action permanently deletes an order. It cannot be undone.
    ///
    /// `DELETE /2.0/kb_order/{order_id}`
    ///
    /// Scopes: `kb_order_edit`.
    pub async fn delete(&self, order_id: i64) -> Result<Success> {
        let path = format!("/2.0/kb_order/{order_id}");
        self.bexio
            .json(Method::DELETE, &path, &[], Payload::None)
            .await
    }

    /// Create delivery from order
    ///
    /// This action creates a delivery from an order.
    ///
    /// `POST /2.0/kb_order/{order_id}/delivery`
    ///
    /// Scopes: `kb_delivery_edit`, `kb_order_edit`.
    pub async fn create_delivery(&self, order_id: i64, body: &DeliveryInput) -> Result<Delivery> {
        let path = format!("/2.0/kb_order/{order_id}/delivery");
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Create invoice from order
    ///
    /// This action creates an invoice from an order.
    ///
    /// `POST /2.0/kb_order/{order_id}/invoice`
    ///
    /// Scopes: `kb_invoice_edit`, `kb_order_edit`.
    pub async fn create_invoice(&self, order_id: i64, body: &DeliveryInput) -> Result<Invoice> {
        let path = format!("/2.0/kb_order/{order_id}/invoice");
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Show PDF
    ///
    /// This action returns a pdf document of the order.
    ///
    /// `GET /2.0/kb_order/{order_id}/pdf`
    ///
    /// Scopes: `kb_order_show`.
    pub async fn show_pdf(&self, order_id: i64, params: &ShowPdfParams) -> Result<Pdf> {
        let path = format!("/2.0/kb_order/{order_id}/pdf");
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Show repetition
    ///
    /// This action fetches an order repetition
    ///
    /// `GET /2.0/kb_order/{order_id}/repetition`
    ///
    /// Scopes: `kb_order_show`.
    pub async fn show_repetition(&self, order_id: i64) -> Result<Repetition> {
        let path = format!("/2.0/kb_order/{order_id}/repetition");
        self.bexio
            .json(Method::GET, &path, &[], Payload::None)
            .await
    }

    /// Edit a repetition
    ///
    /// This action edits an order repetition
    ///
    /// `POST /2.0/kb_order/{order_id}/repetition`
    ///
    /// Scopes: `kb_order_edit`.
    pub async fn edit_repetition(
        &self,
        order_id: i64,
        body: &RepetitionUpdate,
    ) -> Result<Repetition> {
        let path = format!("/2.0/kb_order/{order_id}/repetition");
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Delete a repetition
    ///
    /// This action permanently deletes an order repetition. It cannot be undone.
    ///
    /// `DELETE /2.0/kb_order/{order_id}/repetition`
    ///
    /// Scopes: `kb_order_edit`.
    pub async fn delete_repetition(&self, order_id: i64) -> Result<Success> {
        let path = format!("/2.0/kb_order/{order_id}/repetition");
        self.bexio
            .json(Method::DELETE, &path, &[], Payload::None)
            .await
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct OrderTaxsItem {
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
pub struct Order {
    /// `id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// Can not be used if “automatic numbering” is activated in frontend-settings. Required if “automatic numbering” deactivated. <https://help.bexio.com/s/article/000001784>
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
    /// References a project object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub project_id: Option<i64>,
    /// `logopaper_id`.
    ///
    /// Deprecated by bexio.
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
    /// References a payment type object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub payment_type_id: Option<i64>,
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
    /// `show_position_taxes`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub show_position_taxes: Option<bool>,
    /// `is_valid_from`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub is_valid_from: Option<String>,
    /// `contact_address`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub contact_address: Option<String>,
    /// | value | description | |-------|-------------| | 0 | use invoice address | | 1 | use custom address |
    ///
    /// One of: `0`, `1`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub delivery_address_type: Option<i64>,
    /// `delivery_address`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub delivery_address: Option<String>,
    /// | value | description | |-----|------| | 5 | Pending | | 6 | Done | | 15 | Partial | | 21 | Canceled |
    ///
    /// One of: `5`, `6`, `15`, `21`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub kb_item_status_id: Option<i64>,
    /// `is_recurring`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub is_recurring: Option<bool>,
    /// This field can only be read and edited by the api. It can be used to save references to other systems.
    #[serde(default, deserialize_with = "lenient::text")]
    pub api_reference: Option<String>,
    /// `viewed_by_client_at`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub viewed_by_client_at: Option<String>,
    /// `updated_at`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub updated_at: Option<String>,
    /// References a document template slug
    #[serde(default, deserialize_with = "lenient::text")]
    pub template_slug: Option<String>,
    /// `taxs`.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub taxs: Option<Vec<OrderTaxsItem>>,
    /// `network_link`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub network_link: Option<String>,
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

/// What to send.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct OrderInput {
    /// Can not be used if “automatic numbering” is activated in frontend-settings. Required if “automatic numbering” deactivated. <https://help.bexio.com/s/article/000001784>
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document_nr: Option<String>,
    /// `title`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// References a contact object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_id: Option<i64>,
    /// References a contact object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_sub_id: Option<i64>,
    /// References a user object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<i64>,
    /// References a project object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pr_project_id: Option<i64>,
    /// `logopaper_id`.
    ///
    /// Deprecated by bexio.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logopaper_id: Option<i64>,
    /// References a language object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language_id: Option<i64>,
    /// References a bank account object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bank_account_id: Option<i64>,
    /// References a currency object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency_id: Option<i64>,
    /// References a payment type object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_type_id: Option<i64>,
    /// `header`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub header: Option<String>,
    /// `footer`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub footer: Option<String>,
    /// | value | description | |-----|------| | 0 | including taxes | | 1 | excluding taxes | | 2 | exempt from taxes |
    ///
    /// One of: `0`, `1`, `2`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mwst_type: Option<i64>,
    /// This value affects the total if the field 'mwst_type' has been set to 0. 'false' = Taxes are included in the total 'true' = Taxes will be added to the total
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mwst_is_net: Option<bool>,
    /// `show_position_taxes`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show_position_taxes: Option<bool>,
    /// `is_valid_from`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_valid_from: Option<String>,
    /// This field can be used to set a contact address manually. If not in use or 'null' the invoice address of the contact will be taken.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_address_manual: Option<String>,
    /// | value | description | |-------|-------------| | 0 | use invoice address | | 1 | use custom address |
    ///
    /// One of: `0`, `1`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivery_address_type: Option<i64>,
    /// This field can be used to set a delivery address manually if 'delivery_address_type' is set to '1'. If not in use or 'null' the invoice address will be taken.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivery_address_manual: Option<String>,
    /// This field can only be read and edited by the api. It can be used to save references to other systems.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_reference: Option<String>,
    /// References a document template slug
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_slug: Option<String>,
    /// Please note that you can combine multiple positions. This means that an array containing 'KbPositionCustom' and 'KbPositionArticle' positions is valid. **Recommendation**: use a maximum of 150 positions when creating sales documents. Other positions can be added using the item creation endpoint.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub positions: Option<Vec<Value>>,
}

/// What to send.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct OrderUpdate {
    /// Can not be used if “automatic numbering” is activated in frontend-settings. Required if “automatic numbering” deactivated. <https://help.bexio.com/s/article/000001784>
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document_nr: Option<String>,
    /// `title`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// References a contact object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_id: Option<i64>,
    /// References a contact object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_sub_id: Option<i64>,
    /// References a user object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<i64>,
    /// References a project object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pr_project_id: Option<i64>,
    /// `logopaper_id`.
    ///
    /// Deprecated by bexio.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logopaper_id: Option<i64>,
    /// References a language object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language_id: Option<i64>,
    /// References a bank account object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bank_account_id: Option<i64>,
    /// References a currency object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency_id: Option<i64>,
    /// References a payment type object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_type_id: Option<i64>,
    /// `header`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub header: Option<String>,
    /// `footer`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub footer: Option<String>,
    /// | value | description | |-----|------| | 0 | including taxes | | 1 | excluding taxes | | 2 | exempt from taxes |
    ///
    /// One of: `0`, `1`, `2`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mwst_type: Option<i64>,
    /// This value affects the total if the field 'mwst_type' has been set to 0. 'false' = Taxes are included in the total 'true' = Taxes will be added to the total
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mwst_is_net: Option<bool>,
    /// `show_position_taxes`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show_position_taxes: Option<bool>,
    /// `is_valid_from`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_valid_from: Option<String>,
    /// This field can be used to set a contact address manually. If not in use or 'null' the invoice address of the contact will be taken.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_address_manual: Option<String>,
    /// | value | description | |-------|-------------| | 0 | use invoice address | | 1 | use custom address |
    ///
    /// One of: `0`, `1`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivery_address_type: Option<i64>,
    /// This field can be used to set a delivery address manually if 'delivery_address_type' is set to '1'. If not in use or 'null' the invoice address will be taken.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivery_address_manual: Option<String>,
    /// This field can only be read and edited by the api. It can be used to save references to other systems.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_reference: Option<String>,
    /// References a document template slug
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_slug: Option<String>,
}

/// What to send.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct DeliveryInputPositionsItem {
    /// `id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i64>,
    /// `type`.
    ///
    /// One of: `KbPositionArticle`, `KbPositionCustom`, `KbPositionText`, `KbPositionSubposition`, `KbPositionSubtotal`, `KbPositionPagebreak`, `KbPositionDiscount`.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<String>,
    /// The amount can be given in one of the following formats
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<Value>,
}

/// What to send.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct DeliveryInput {
    /// Please note that the positions array can be omitted to create a document with all positions from the source document.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub positions: Option<Vec<DeliveryInputPositionsItem>>,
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

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct InvoiceTaxsItem {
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
pub struct Invoice {
    /// `id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// Can not be used if “automatic numbering” is activated in frontend-settings. Required if “automatic numbering” deactivated. <https://help.bexio.com/s/article/000001784>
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
    /// References a project object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub project_id: Option<i64>,
    /// `logopaper_id`.
    ///
    /// Deprecated by bexio.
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
    /// References a payment type object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub payment_type_id: Option<i64>,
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
    /// `total_received_payments`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub total_received_payments: Option<String>,
    /// `total_credit_vouchers`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub total_credit_vouchers: Option<String>,
    /// `total_remaining_payments`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub total_remaining_payments: Option<String>,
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
    /// `show_position_taxes`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub show_position_taxes: Option<bool>,
    /// `is_valid_from`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub is_valid_from: Option<String>,
    /// `is_valid_to`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub is_valid_to: Option<String>,
    /// `contact_address`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub contact_address: Option<String>,
    /// | value | description | |-----|------| | 7 | Draft | | 8 | Pending | | 9 | Paid | | 16 | Partial | | 19 | Canceled | | 31 | Unpaid |
    ///
    /// One of: `7`, `8`, `9`, `16`, `19`, `31`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub kb_item_status_id: Option<i64>,
    /// `reference`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub reference: Option<String>,
    /// This field can only be read and edited by the api. It can be used to save references to other systems.
    #[serde(default, deserialize_with = "lenient::text")]
    pub api_reference: Option<String>,
    /// `viewed_by_client_at`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub viewed_by_client_at: Option<String>,
    /// `updated_at`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub updated_at: Option<String>,
    /// `esr_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub esr_id: Option<i64>,
    /// `qr_invoice_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub qr_invoice_id: Option<i64>,
    /// References a document template slug
    #[serde(default, deserialize_with = "lenient::text")]
    pub template_slug: Option<String>,
    /// `taxs`.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub taxs: Option<Vec<InvoiceTaxsItem>>,
    /// `network_link`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub network_link: Option<String>,
    /// Please note that you can combine multiple positions. This means that an array containing 'KbPositionCustom' and 'KbPositionArticle' positions is valid. **Recommendation**: use a maximum of 150 positions when creating sales documents. Other positions can be added using the item creation endpoint.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub positions: Option<Vec<Value>>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What to ask for. Everything is optional: `Default::default()` asks for bexio's defaults.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ShowPdfParams {
    /// Whether the PDF should be generated using the letterhead, or not.
    ///
    /// One of: `0`, `1`.
    pub logopaper: Option<i64>,
}

impl ShowPdfParams {
    fn to_query(&self) -> Vec<(String, String)> {
        let mut query = Vec::new();
        if let Some(value) = &self.logopaper {
            query.push(("logopaper".to_owned(), value.to_string()));
        }
        query
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Pdf {
    /// `name`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub name: Option<String>,
    /// `size`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub size: Option<f64>,
    /// `mime`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub mime: Option<String>,
    /// base64 encoded pdf file content
    #[serde(default, deserialize_with = "lenient::text")]
    pub content: Option<String>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Repetition {
    /// `start`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub start: Option<String>,
    /// Date until the repetition is supposed to run. If empty indefinite repetition is assumed.
    #[serde(default, deserialize_with = "lenient::text")]
    pub end: Option<String>,
    /// Four different formats can be used to define the repetition. Either type 'daily', 'weekly', 'monthly' or type 'yearly'.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub repetition: Option<Value>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What to send.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct RepetitionUpdate {
    /// `start`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start: Option<String>,
    /// Date until the repetition is supposed to run. If empty indefinite repetition is assumed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<String>,
    /// Four different formats can be used to define the repetition. Either type 'daily', 'weekly', 'monthly' or type 'yearly'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repetition: Option<Value>,
}
