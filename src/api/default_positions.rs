//! Default positions.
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

/// The operations on default positions. Get it with [`Bexio::default_positions`].
#[derive(Debug, Clone)]
pub struct DefaultPositions {
    pub(crate) bexio: Bexio,
}

impl DefaultPositions {
    /// Fetch a list of default positions
    ///
    /// This action fetches a list of all default positions for a document. If you have an invoice with ID 4 you should replace the path parameter 'kb_document_type' with kb_invoice and replace the path parameter 'document_id' with '4'.
    ///
    /// `GET /2.0/{kb_document_type}/{document_id}/kb_position_custom`
    ///
    /// Scopes: `kb_invoice_show`, `kb_offer_show`, `kb_order_show`.
    pub async fn list(
        &self,
        kb_document_type: &str,
        document_id: i64,
        params: &ListParams,
    ) -> Result<Vec<DefaultPosition>> {
        let path = format!(
            "/2.0/{kb_document_type}/{document_id}/kb_position_custom",
            kb_document_type = segment(kb_document_type)
        );
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Every result of [`DefaultPositions::list`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn list_all(
        &self,
        kb_document_type: &str,
        document_id: i64,
        params: &ListParams,
    ) -> Result<Vec<DefaultPosition>> {
        let mut params = params.clone();
        let mut all = Vec::new();

        loop {
            params.limit = Some(PAGE);
            params.offset = Some(all.len() as i64);
            let page = self.list(kb_document_type, document_id, &params).await?;
            let last = (page.len() as i64) < PAGE;
            all.extend(page);

            if last {
                return Ok(all);
            }
        }
    }

    /// Create a default position
    ///
    /// This action creates a new default position for a document If you have an invoice with ID 4 you should replace the path parameter 'kb_document_type' with kb_invoice and replace the path parameter 'document_id' with '4'.
    ///
    /// `POST /2.0/{kb_document_type}/{document_id}/kb_position_custom`
    ///
    /// Scopes: `kb_invoice_edit`, `kb_offer_edit`, `kb_order_edit`.
    pub async fn create(
        &self,
        kb_document_type: &str,
        document_id: i64,
        body: &DefaultPositionInput,
    ) -> Result<DefaultPosition> {
        let path = format!(
            "/2.0/{kb_document_type}/{document_id}/kb_position_custom",
            kb_document_type = segment(kb_document_type)
        );
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Fetch a default position
    ///
    /// This action fetches a single default position for a document. If you have an invoice with ID 4 you should replace the path parameter 'kb_document_type' with kb_invoice and replace the path parameter 'document_id' with '4'.
    ///
    /// `GET /2.0/{kb_document_type}/{document_id}/kb_position_custom/{position_id}`
    ///
    /// Scopes: `kb_invoice_show`, `kb_offer_show`, `kb_order_show`.
    pub async fn show(
        &self,
        kb_document_type: &str,
        document_id: i64,
        position_id: i64,
    ) -> Result<DefaultPosition> {
        let path = format!(
            "/2.0/{kb_document_type}/{document_id}/kb_position_custom/{position_id}",
            kb_document_type = segment(kb_document_type)
        );
        self.bexio
            .json(Method::GET, &path, &[], Payload::None)
            .await
    }

    /// Edit a default position
    ///
    /// This action edits a single default position for a document If you have an invoice with ID 4 you should replace the path parameter 'kb_document_type' with kb_invoice and replace the path parameter 'document_id' with '4'.
    ///
    /// `POST /2.0/{kb_document_type}/{document_id}/kb_position_custom/{position_id}`
    ///
    /// Scopes: `kb_invoice_show`, `kb_offer_show`, `kb_order_show`.
    pub async fn edit(
        &self,
        kb_document_type: &str,
        document_id: i64,
        position_id: i64,
        body: &DefaultPositionInput,
    ) -> Result<DefaultPosition> {
        let path = format!(
            "/2.0/{kb_document_type}/{document_id}/kb_position_custom/{position_id}",
            kb_document_type = segment(kb_document_type)
        );
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Delete a default position
    ///
    /// This action permanently deletes a default position for a document. It cannot be undone. If you have an invoice with ID 4 you should replace the path parameter 'kb_document_type' with kb_invoice and replace the path parameter 'document_id' with '4'.
    ///
    /// `DELETE /2.0/{kb_document_type}/{document_id}/kb_position_custom/{position_id}`
    ///
    /// Scopes: `kb_invoice_show`, `kb_offer_show`, `kb_order_show`.
    pub async fn delete(
        &self,
        kb_document_type: &str,
        document_id: i64,
        position_id: i64,
    ) -> Result<Success> {
        let path = format!(
            "/2.0/{kb_document_type}/{document_id}/kb_position_custom/{position_id}",
            kb_document_type = segment(kb_document_type)
        );
        self.bexio
            .json(Method::DELETE, &path, &[], Payload::None)
            .await
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct DefaultPosition {
    /// `id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// `amount`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub amount: Option<String>,
    /// `amount_reserved`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub amount_reserved: Option<String>,
    /// `amount_open`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub amount_open: Option<String>,
    /// `amount_completed`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub amount_completed: Option<String>,
    /// References a unit object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub unit_id: Option<i64>,
    /// References an account object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub account_id: Option<i64>,
    /// `unit_name`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub unit_name: Option<String>,
    /// References a tax object Please note that only active sales taxes can be used as references on the document types 'quote', 'order' and 'invoice'. An easy way to retrieve all valid taxes is by calling the taxes endpoint with the query parameters 'types=sales_tax&scope=active' (this would result in the path '/3.0/taxes?types=sales_tax&scope=active').
    #[serde(default, deserialize_with = "lenient::integer")]
    pub tax_id: Option<i64>,
    /// `tax_value`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub tax_value: Option<String>,
    /// `text`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub text: Option<String>,
    /// The price of one unit (max. 6 decimals)
    #[serde(default, deserialize_with = "lenient::text")]
    pub unit_price: Option<String>,
    /// The discount (max. 6 decimals)
    #[serde(default, deserialize_with = "lenient::text")]
    pub discount_in_percent: Option<String>,
    /// `position_total`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub position_total: Option<String>,
    /// `pos`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub pos: Option<String>,
    /// `internal_pos`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub internal_pos: Option<i64>,
    /// Only in the case of quotes or Orders
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub is_optional: Option<bool>,
    /// Must always be KbPositionCustom
    ///
    /// One of: `KbPositionCustom`.
    #[serde(rename = "type", default, deserialize_with = "lenient::text")]
    pub type_: Option<String>,
    /// `parent_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub parent_id: Option<i64>,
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

/// What to send.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct DefaultPositionInput {
    /// `amount`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<String>,
    /// `amount_reserved`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount_reserved: Option<String>,
    /// `amount_open`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount_open: Option<String>,
    /// `amount_completed`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount_completed: Option<String>,
    /// References a unit object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_id: Option<i64>,
    /// References an account object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<i64>,
    /// References a tax object Please note that only active sales taxes can be used as references on the document types 'quote', 'order' and 'invoice'. An easy way to retrieve all valid taxes is by calling the taxes endpoint with the query parameters 'types=sales_tax&scope=active' (this would result in the path '/3.0/taxes?types=sales_tax&scope=active').
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_id: Option<i64>,
    /// `text`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// The price of one unit (max. 6 decimals)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_price: Option<String>,
    /// The discount (max. 6 decimals)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_in_percent: Option<String>,
    /// Only in the case of quotes or Orders
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_optional: Option<bool>,
}
