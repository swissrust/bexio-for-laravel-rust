//! Notes.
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

/// The operations on notes. Get it with [`Bexio::notes`].
#[derive(Debug, Clone)]
pub struct Notes {
    pub(crate) bexio: Bexio,
}

impl Notes {
    /// Fetch a list of notes
    ///
    /// This action fetches a list of all notes
    ///
    /// `GET /2.0/note`
    ///
    /// Scopes: `note_show`.
    pub async fn list(&self, params: &ListParams) -> Result<Vec<Note>> {
        let path = "/2.0/note".to_owned();
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Every result of [`Notes::list`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn list_all(&self, params: &ListParams) -> Result<Vec<Note>> {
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

    /// Create note
    ///
    /// This action creates a new note
    ///
    /// `POST /2.0/note`
    ///
    /// Scopes: `note_edit`.
    pub async fn create(&self, body: &NoteInput) -> Result<Note> {
        let path = "/2.0/note".to_owned();
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Search notes
    ///
    /// Search notes via query. Please refer to the Search section for detailed instructions. The following search fields are supported: * 'event_start' * 'contact_id' * 'user_id' * 'subject' * 'module_id' * 'entry_id'
    ///
    /// `POST /2.0/note/search`
    ///
    /// Scopes: `note_show`.
    pub async fn search(&self, search: &Search, params: &ListParams) -> Result<Vec<Note>> {
        let path = "/2.0/note/search".to_owned();
        self.bexio
            .json(
                Method::POST,
                &path,
                &params.to_query(),
                json_payload(search)?,
            )
            .await
    }

    /// Every result of [`Notes::search`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn search_all(&self, search: &Search, params: &ListParams) -> Result<Vec<Note>> {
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

    /// Fetch a note
    ///
    /// This action fetches a single note
    ///
    /// `GET /2.0/note/{note_id}`
    ///
    /// Scopes: `note_show`.
    pub async fn show(&self, note_id: i64) -> Result<Note> {
        let path = format!("/2.0/note/{note_id}");
        self.bexio
            .json(Method::GET, &path, &[], Payload::None)
            .await
    }

    /// Edit a note
    ///
    /// This action edits a single note
    ///
    /// `POST /2.0/note/{note_id}`
    ///
    /// Scopes: `note_edit`.
    pub async fn edit(&self, note_id: i64, body: &NoteInput) -> Result<Note> {
        let path = format!("/2.0/note/{note_id}");
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Delete a note
    ///
    /// This action permanently deletes a note. It cannot be undone.
    ///
    /// `DELETE /2.0/note/{note_id}`
    ///
    /// Scopes: `note_edit`.
    pub async fn delete(&self, note_id: i64) -> Result<Success> {
        let path = format!("/2.0/note/{note_id}");
        self.bexio
            .json(Method::DELETE, &path, &[], Payload::None)
            .await
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Note {
    /// `id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// References a user object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub user_id: Option<i64>,
    /// `event_start`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub event_start: Option<String>,
    /// `subject`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub subject: Option<String>,
    /// `info`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub info: Option<String>,
    /// References a contact object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub contact_id: Option<i64>,
    /// References a project object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub project_id: Option<i64>,
    /// `entry_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub entry_id: Option<i64>,
    /// `module_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub module_id: Option<i64>,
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
pub struct NoteInput {
    /// References a user object
    pub user_id: i64,
    /// `event_start`.
    pub event_start: String,
    /// `subject`.
    pub subject: String,
    /// `info`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub info: Option<String>,
    /// References a contact object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_id: Option<i64>,
    /// References a project object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pr_project_id: Option<i64>,
    /// `entry_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entry_id: Option<i64>,
    /// `module_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub module_id: Option<i64>,
}

impl NoteInput {
    /// With what bexio requires. Set the rest on the fields.
    pub fn new(user_id: i64, event_start: impl Into<String>, subject: impl Into<String>) -> Self {
        Self {
            user_id,
            event_start: event_start.into(),
            subject: subject.into(),
            ..Self::default()
        }
    }
}
