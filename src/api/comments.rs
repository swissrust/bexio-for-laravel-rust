//! Comments.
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

/// The operations on comments. Get it with [`Bexio::comments`].
#[derive(Debug, Clone)]
pub struct Comments {
    pub(crate) bexio: Bexio,
}

impl Comments {
    /// Fetch a list of comments
    ///
    /// This action fetches a list of all comments for a document. If you have an invoice with ID 4 you should replace the path parameter 'kb_document_type' with kb_invoice and replace the path parameter 'document_id' with '4'.
    ///
    /// `GET /2.0/{kb_document_type}/{document_id}/comment`
    ///
    /// Scopes: `kb_invoice_show`, `kb_offer_show`, `kb_order_show`.
    pub async fn list(
        &self,
        kb_document_type: &str,
        document_id: i64,
        params: &ListParams,
    ) -> Result<Vec<Comment>> {
        let path = format!(
            "/2.0/{kb_document_type}/{document_id}/comment",
            kb_document_type = segment(kb_document_type)
        );
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Every result of [`Comments::list`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn list_all(
        &self,
        kb_document_type: &str,
        document_id: i64,
        params: &ListParams,
    ) -> Result<Vec<Comment>> {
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

    /// Create a comment
    ///
    /// This action creates a new comment for a document If you have an invoice with ID 4 you should replace the path parameter 'kb_document_type' with kb_invoice and replace the path parameter 'document_id' with '4'.
    ///
    /// `POST /2.0/{kb_document_type}/{document_id}/comment`
    ///
    /// Scopes: `kb_invoice_edit`, `kb_offer_edit`, `kb_order_edit`.
    pub async fn create(
        &self,
        kb_document_type: &str,
        document_id: i64,
        body: &CommentInput,
    ) -> Result<Comment> {
        let path = format!(
            "/2.0/{kb_document_type}/{document_id}/comment",
            kb_document_type = segment(kb_document_type)
        );
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Fetch a comment
    ///
    /// This action fetches a single comment for a document. If you have an invoice with ID 4 you should replace the path parameter 'kb_document_type' with kb_invoice and replace the path parameter 'document_id' with '4'.
    ///
    /// `GET /2.0/{kb_document_type}/{document_id}/comment/{comment_id}`
    ///
    /// Scopes: `kb_invoice_show`, `kb_offer_show`, `kb_order_show`.
    pub async fn show(
        &self,
        kb_document_type: &str,
        document_id: i64,
        comment_id: i64,
    ) -> Result<Comment> {
        let path = format!(
            "/2.0/{kb_document_type}/{document_id}/comment/{comment_id}",
            kb_document_type = segment(kb_document_type)
        );
        self.bexio
            .json(Method::GET, &path, &[], Payload::None)
            .await
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Comment {
    /// `id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// `text`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub text: Option<String>,
    /// References a user object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub user_id: Option<i64>,
    /// `user_email`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub user_email: Option<String>,
    /// `user_name`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub user_name: Option<String>,
    /// `date`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub date: Option<String>,
    /// `is_public`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub is_public: Option<bool>,
    /// base64 encoded image file content
    #[serde(default, deserialize_with = "lenient::text")]
    pub image: Option<String>,
    /// `image_path`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub image_path: Option<String>,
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
pub struct CommentInput {
    /// `text`.
    pub text: String,
    /// References a user object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<i64>,
    /// `user_email`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_email: Option<String>,
    /// `user_name`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_name: Option<String>,
    /// `is_public`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_public: Option<bool>,
}

impl CommentInput {
    /// With what bexio requires. Set the rest on the fields.
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            ..Self::default()
        }
    }
}
