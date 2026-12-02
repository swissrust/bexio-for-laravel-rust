//! Files.
//!
//! Written by `tools/generate.py` from bexio's API description. Don't edit it by hand.

#![allow(clippy::too_many_arguments, unused_imports)]

use crate::client::{Payload, json_payload, segment};
use crate::{Bexio, Result, Search, Success, Upload, lenient};
use laravel::http::Method;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// How many results the methods that fetch everything ask for at a time.
const PAGE: i64 = 500;

/// The operations on files. Get it with [`Bexio::files`].
#[derive(Debug, Clone)]
pub struct Files {
    pub(crate) bexio: Bexio,
}

impl Files {
    /// Fetch a list of files
    ///
    /// This action provides a list of files which are uploaded to a certain company
    ///
    /// `GET /3.0/files`
    ///
    /// Scopes: `file`.
    pub async fn list(&self, params: &ListParams) -> Result<Vec<File>> {
        let path = "/3.0/files".to_owned();
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Create new file
    ///
    /// Creates a new file from payload
    ///
    /// `POST /3.0/files`
    ///
    /// Scopes: `file`.
    pub async fn create(&self, file: &Upload) -> Result<Vec<File>> {
        let path = "/3.0/files".to_owned();
        self.bexio
            .json(Method::POST, &path, &[], Payload::File("file", file))
            .await
    }

    /// Search files
    ///
    /// Search files via query. Please refer to the Search section for detailed instructions. The following search fields are supported: * 'id' * 'uuid' * 'created_at' * 'name' * 'extension' * 'size_in_bytes' * 'mime_type' * 'user_id' * 'is_archived' * 'source_id'
    ///
    /// `POST /3.0/files/search`
    ///
    /// Scopes: `file`.
    pub async fn search(&self, search: &Search, params: &SearchParams) -> Result<Vec<File>> {
        let path = "/3.0/files/search".to_owned();
        self.bexio
            .json(
                Method::POST,
                &path,
                &params.to_query(),
                json_payload(search)?,
            )
            .await
    }

    /// Every result of [`Files::search`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn search_all(&self, search: &Search, params: &SearchParams) -> Result<Vec<File>> {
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

    /// Get single file
    ///
    /// Tries to query the requested file from the backend
    ///
    /// `GET /3.0/files/{file_id}`
    ///
    /// Scopes: `file`.
    pub async fn show(&self, file_id: i64) -> Result<File> {
        let path = format!("/3.0/files/{file_id}");
        self.bexio
            .json(Method::GET, &path, &[], Payload::None)
            .await
    }

    /// Update existing file
    ///
    /// Updates a existing file with provided properties
    ///
    /// `PATCH /3.0/files/{file_id}`
    ///
    /// Scopes: `file`.
    pub async fn update(&self, file_id: i64, body: &FileUpdate) -> Result<File> {
        let path = format!("/3.0/files/{file_id}");
        self.bexio
            .json(Method::PATCH, &path, &[], json_payload(body)?)
            .await
    }

    /// Delete a existing file
    ///
    /// Sets state of a file to deleted. It cannot be undone.
    ///
    /// `DELETE /3.0/files/{file_id}`
    ///
    /// Scopes: `file`.
    pub async fn delete(&self, file_id: i64) -> Result<Success> {
        let path = format!("/3.0/files/{file_id}");
        self.bexio
            .json(Method::DELETE, &path, &[], Payload::None)
            .await
    }

    /// Download file
    ///
    /// Provides requested file from backend as stream
    ///
    /// `GET /3.0/files/{file_id}/download`
    ///
    /// Scopes: `file`.
    pub async fn download(&self, file_id: i64) -> Result<Vec<u8>> {
        let path = format!("/3.0/files/{file_id}/download");
        self.bexio
            .bytes(Method::GET, &path, &[], Payload::None)
            .await
    }

    /// Get file preview
    ///
    /// Provides requested preview for file from backend as stream
    ///
    /// `GET /3.0/files/{file_id}/preview`
    ///
    /// Scopes: `file`.
    pub async fn preview(&self, file_id: i64) -> Result<Vec<u8>> {
        let path = format!("/3.0/files/{file_id}/preview");
        self.bexio
            .bytes(Method::GET, &path, &[], Payload::None)
            .await
    }

    /// Show file usage
    ///
    /// Tries to query the requested file from the backend
    ///
    /// `GET /3.0/files/{file_id}/usage`
    ///
    /// Scopes: `file`.
    pub async fn show_usage(&self, file_id: i64) -> Result<Usage> {
        let path = format!("/3.0/files/{file_id}/usage");
        self.bexio
            .json(Method::GET, &path, &[], Payload::None)
            .await
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct File {
    /// The id of the file
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// The uuid of the file
    #[serde(default, deserialize_with = "lenient::text")]
    pub uuid: Option<String>,
    /// The name of the file
    #[serde(default, deserialize_with = "lenient::text")]
    pub name: Option<String>,
    /// The size of the file in bytes
    #[serde(default, deserialize_with = "lenient::integer")]
    pub size_in_bytes: Option<i64>,
    /// The extension of the file
    #[serde(default, deserialize_with = "lenient::text")]
    pub extension: Option<String>,
    /// The mime type of the file
    #[serde(default, deserialize_with = "lenient::text")]
    pub mime_type: Option<String>,
    /// Returns the email of the sender if the file was added by email.
    #[serde(default, deserialize_with = "lenient::text")]
    pub uploader_email: Option<String>,
    /// The id of the user which originally uploaded the file, references a user object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub user_id: Option<i64>,
    /// Is file archived?
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub is_archived: Option<bool>,
    /// ID of the source (web, mobile, etc.) this file has been uploaded from
    ///
    /// Deprecated by bexio.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub source_id: Option<i64>,
    /// type of the source (web, mobile, etc.) this file has been uploaded from
    ///
    /// One of: `web`, `email`, `mobile`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub source_type: Option<String>,
    /// Whether the file is referenced to a document or not
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub is_referenced: Option<bool>,
    /// file upload date
    #[serde(default, deserialize_with = "lenient::text")]
    pub created_at: Option<String>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What to ask for. Everything is optional: `Default::default()` asks for bexio's defaults.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ListParams {
    /// Include/Exclude archived files via filter (all, archived, not_archived)
    pub archived_state: Option<String>,
    /// Skip over a number of elements by specifying an offset value for the query
    pub offset: Option<i64>,
    /// Defines the order of the results. Multiple sort parameters can be combined by using a comma separator. '_asc' and '_desc' can be appended to any parameter to either sort ascending (default) or descending.
    ///
    /// One of: `id`, `created_at`, `source_id`, `uuid`, `name`, `size_in_bytes`.
    pub order_by: Option<String>,
}

impl ListParams {
    fn to_query(&self) -> Vec<(String, String)> {
        let mut query = Vec::new();
        if let Some(value) = &self.archived_state {
            query.push(("archived_state".to_owned(), value.to_string()));
        }
        if let Some(value) = &self.offset {
            query.push(("offset".to_owned(), value.to_string()));
        }
        if let Some(value) = &self.order_by {
            query.push(("order_by".to_owned(), value.to_string()));
        }
        query
    }
}

/// What to ask for. Everything is optional: `Default::default()` asks for bexio's defaults.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SearchParams {
    /// Include/Exclude archived files via filter (all, archived, not_archived)
    pub archived_state: Option<String>,
    /// Limit the number of results (max is 2000)
    pub limit: Option<i64>,
    /// Skip over a number of elements by specifying an offset value for the query
    pub offset: Option<i64>,
}

impl SearchParams {
    fn to_query(&self) -> Vec<(String, String)> {
        let mut query = Vec::new();
        if let Some(value) = &self.archived_state {
            query.push(("archived_state".to_owned(), value.to_string()));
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
pub struct FileUpdate {
    /// The name of the file
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Define archived state
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_archived: Option<bool>,
    /// type of the source (web, mobile, etc.) this file has been uploaded from
    ///
    /// One of: `web`, `email`, `mobile`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_type: Option<String>,
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Usage {
    /// The id of the file
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// The reference to the class this file is attached
    #[serde(default, deserialize_with = "lenient::text")]
    pub ref_class: Option<String>,
    /// The titel set on the reference class
    #[serde(default, deserialize_with = "lenient::text")]
    pub title: Option<String>,
    /// The internal document number set on the reference class
    #[serde(default, deserialize_with = "lenient::text")]
    pub document_nr: Option<String>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}
