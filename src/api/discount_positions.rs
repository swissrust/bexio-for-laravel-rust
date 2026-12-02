//! Discount positions.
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

/// The operations on discount positions. Get it with [`Bexio::discount_positions`].
#[derive(Debug, Clone)]
pub struct DiscountPositions {
    pub(crate) bexio: Bexio,
}

impl DiscountPositions {
    /// Fetch a list of discount positions
    ///
    /// This action fetches a list of all discount positions for a document. If you have an invoice with ID 4 you should replace the path parameter 'kb_document_type' with kb_invoice and replace the path parameter 'document_id' with '4'.
    ///
    /// `GET /2.0/{kb_document_type}/{document_id}/kb_position_discount`
    ///
    /// Scopes: `kb_invoice_show`, `kb_offer_show`, `kb_order_show`.
    pub async fn list(
        &self,
        kb_document_type: &str,
        document_id: i64,
        params: &ListParams,
    ) -> Result<Vec<DiscountPosition>> {
        let path = format!(
            "/2.0/{kb_document_type}/{document_id}/kb_position_discount",
            kb_document_type = segment(kb_document_type)
        );
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Every result of [`DiscountPositions::list`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn list_all(
        &self,
        kb_document_type: &str,
        document_id: i64,
        params: &ListParams,
    ) -> Result<Vec<DiscountPosition>> {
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

    /// Create a discount position
    ///
    /// This action creates a new discount position for a document If you have an invoice with ID 4 you should replace the path parameter 'kb_document_type' with kb_invoice and replace the path parameter 'document_id' with '4'.
    ///
    /// `POST /2.0/{kb_document_type}/{document_id}/kb_position_discount`
    ///
    /// Scopes: `kb_invoice_edit`, `kb_offer_edit`, `kb_order_edit`.
    pub async fn create(
        &self,
        kb_document_type: &str,
        document_id: i64,
        body: &DiscountPositionInput,
    ) -> Result<DiscountPosition> {
        let path = format!(
            "/2.0/{kb_document_type}/{document_id}/kb_position_discount",
            kb_document_type = segment(kb_document_type)
        );
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Fetch a discount position
    ///
    /// This action fetches a single discount position for a document. If you have an invoice with ID 4 you should replace the path parameter 'kb_document_type' with kb_invoice and replace the path parameter 'document_id' with '4'.
    ///
    /// `GET /2.0/{kb_document_type}/{document_id}/kb_position_discount/{position_id}`
    ///
    /// Scopes: `kb_invoice_show`, `kb_offer_show`, `kb_order_show`.
    pub async fn show(
        &self,
        kb_document_type: &str,
        document_id: i64,
        position_id: i64,
    ) -> Result<DiscountPosition> {
        let path = format!(
            "/2.0/{kb_document_type}/{document_id}/kb_position_discount/{position_id}",
            kb_document_type = segment(kb_document_type)
        );
        self.bexio
            .json(Method::GET, &path, &[], Payload::None)
            .await
    }

    /// Edit a discount position
    ///
    /// This action edits a single discount position for a document If you have an invoice with ID 4 you should replace the path parameter 'kb_document_type' with kb_invoice and replace the path parameter 'document_id' with '4'.
    ///
    /// `POST /2.0/{kb_document_type}/{document_id}/kb_position_discount/{position_id}`
    ///
    /// Scopes: `kb_invoice_show`, `kb_offer_show`, `kb_order_show`.
    pub async fn edit(
        &self,
        kb_document_type: &str,
        document_id: i64,
        position_id: i64,
        body: &DiscountPositionInput,
    ) -> Result<DiscountPosition> {
        let path = format!(
            "/2.0/{kb_document_type}/{document_id}/kb_position_discount/{position_id}",
            kb_document_type = segment(kb_document_type)
        );
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Delete a discount position
    ///
    /// This action permanently deletes a discount position for a document. It cannot be undone. If you have an invoice with ID 4 you should replace the path parameter 'kb_document_type' with kb_invoice and replace the path parameter 'document_id' with '4'.
    ///
    /// `DELETE /2.0/{kb_document_type}/{document_id}/kb_position_discount/{position_id}`
    ///
    /// Scopes: `kb_invoice_show`, `kb_offer_show`, `kb_order_show`.
    pub async fn delete(
        &self,
        kb_document_type: &str,
        document_id: i64,
        position_id: i64,
    ) -> Result<Success> {
        let path = format!(
            "/2.0/{kb_document_type}/{document_id}/kb_position_discount/{position_id}",
            kb_document_type = segment(kb_document_type)
        );
        self.bexio
            .json(Method::DELETE, &path, &[], Payload::None)
            .await
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct DiscountPosition {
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
    #[serde(default, deserialize_with = "lenient::text")]
    pub value: Option<String>,
    /// `discount_total`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub discount_total: Option<String>,
    /// Must always be KbPositionDiscount
    ///
    /// One of: `KbPositionDiscount`.
    #[serde(rename = "type", default, deserialize_with = "lenient::text")]
    pub type_: Option<String>,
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
pub struct DiscountPositionInput {
    /// `text`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// `is_percentual`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_percentual: Option<bool>,
    /// `value`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}
