//! Document templates.
//!
//! Written by `tools/generate.py` from bexio's API description. Don't edit it by hand.

#![allow(clippy::too_many_arguments, unused_imports)]

use crate::client::{Payload, json_payload, segment};
use crate::{Bexio, Result, lenient};
use laravel::http::Method;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The operations on document templates. Get it with [`Bexio::document_templates`].
#[derive(Debug, Clone)]
pub struct DocumentTemplates {
    pub(crate) bexio: Bexio,
}

impl DocumentTemplates {
    /// List document templates
    ///
    /// This action fetches a list of document templates
    ///
    /// `GET /3.0/document_templates`
    pub async fn list(&self) -> Result<Vec<DocumentTemplate>> {
        let path = "/3.0/document_templates".to_owned();
        self.bexio
            .json(Method::GET, &path, &[], Payload::None)
            .await
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct DocumentTemplate {
    /// Document template identifier also known as slug.
    #[serde(default, deserialize_with = "lenient::text")]
    pub template_slug: Option<String>,
    /// Document template name.
    #[serde(default, deserialize_with = "lenient::text")]
    pub name: Option<String>,
    /// Indicator whether template is the default for a given type of document.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub is_default: Option<bool>,
    /// Documents for which the template is the default.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub default_for_document_types: Option<Vec<String>>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}
