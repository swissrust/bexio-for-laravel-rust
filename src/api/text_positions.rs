//! Text positions.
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

/// The operations on text positions. Get it with [`Bexio::text_positions`].
#[derive(Debug, Clone)]
pub struct TextPositions {
    pub(crate) bexio: Bexio,
}

impl TextPositions {
    /// Fetch a list of text positions
    ///
    /// This action fetches a list of all text positions for a document. If you have an invoice with ID 4 you should replace the path parameter 'kb_document_type' with kb_invoice and replace the path parameter 'document_id' with '4'.
    ///
    /// `GET /2.0/{kb_document_type}/{document_id}/kb_position_text`
    ///
    /// Scopes: `kb_invoice_show`, `kb_offer_show`, `kb_order_show`.
    pub async fn list(
        &self,
        kb_document_type: &str,
        document_id: i64,
        params: &ListParams,
    ) -> Result<Vec<TextPosition>> {
        let path = format!(
            "/2.0/{kb_document_type}/{document_id}/kb_position_text",
            kb_document_type = segment(kb_document_type)
        );
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Every result of [`TextPositions::list`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn list_all(
        &self,
        kb_document_type: &str,
        document_id: i64,
        params: &ListParams,
    ) -> Result<Vec<TextPosition>> {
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

    /// Create a text position
    ///
    /// This action creates a new text position for a document If you have an invoice with ID 4 you should replace the path parameter 'kb_document_type' with kb_invoice and replace the path parameter 'document_id' with '4'.
    ///
    /// `POST /2.0/{kb_document_type}/{document_id}/kb_position_text`
    ///
    /// Scopes: `kb_invoice_edit`, `kb_offer_edit`, `kb_order_edit`.
    pub async fn create(
        &self,
        kb_document_type: &str,
        document_id: i64,
        body: &TextPositionInput,
    ) -> Result<TextPosition> {
        let path = format!(
            "/2.0/{kb_document_type}/{document_id}/kb_position_text",
            kb_document_type = segment(kb_document_type)
        );
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Fetch a text position
    ///
    /// This action fetches a single text position for a document. If you have an invoice with ID 4 you should replace the path parameter 'kb_document_type' with kb_invoice and replace the path parameter 'document_id' with '4'.
    ///
    /// `GET /2.0/{kb_document_type}/{document_id}/kb_position_text/{position_id}`
    ///
    /// Scopes: `kb_invoice_show`, `kb_offer_show`, `kb_order_show`.
    pub async fn show(
        &self,
        kb_document_type: &str,
        document_id: i64,
        position_id: i64,
    ) -> Result<TextPosition> {
        let path = format!(
            "/2.0/{kb_document_type}/{document_id}/kb_position_text/{position_id}",
            kb_document_type = segment(kb_document_type)
        );
        self.bexio
            .json(Method::GET, &path, &[], Payload::None)
            .await
    }

    /// Edit a text position
    ///
    /// This action edits a single text position for a document If you have an invoice with ID 4 you should replace the path parameter 'kb_document_type' with kb_invoice and replace the path parameter 'document_id' with '4'.
    ///
    /// `POST /2.0/{kb_document_type}/{document_id}/kb_position_text/{position_id}`
    ///
    /// Scopes: `kb_invoice_show`, `kb_offer_show`, `kb_order_show`.
    pub async fn edit(
        &self,
        kb_document_type: &str,
        document_id: i64,
        position_id: i64,
        body: &TextPositionInput,
    ) -> Result<TextPosition> {
        let path = format!(
            "/2.0/{kb_document_type}/{document_id}/kb_position_text/{position_id}",
            kb_document_type = segment(kb_document_type)
        );
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Delete a text position
    ///
    /// This action permanently deletes a text position for a document. It cannot be undone. If you have an invoice with ID 4 you should replace the path parameter 'kb_document_type' with kb_invoice and replace the path parameter 'document_id' with '4'.
    ///
    /// `DELETE /2.0/{kb_document_type}/{document_id}/kb_position_text/{position_id}`
    ///
    /// Scopes: `kb_invoice_show`, `kb_offer_show`, `kb_order_show`.
    pub async fn delete(
        &self,
        kb_document_type: &str,
        document_id: i64,
        position_id: i64,
    ) -> Result<Success> {
        let path = format!(
            "/2.0/{kb_document_type}/{document_id}/kb_position_text/{position_id}",
            kb_document_type = segment(kb_document_type)
        );
        self.bexio
            .json(Method::DELETE, &path, &[], Payload::None)
            .await
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TextPosition {
    /// `id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// `text`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub text: Option<String>,
    /// `show_pos_nr`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub show_pos_nr: Option<bool>,
    /// `pos`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub pos: Option<String>,
    /// `internal_pos`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub internal_pos: Option<i64>,
    /// `is_optional`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub is_optional: Option<bool>,
    /// Must always be KbPositionText
    ///
    /// One of: `KbPositionText`.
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
pub struct TextPositionInput {
    /// `text`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// `show_pos_nr`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show_pos_nr: Option<bool>,
}
