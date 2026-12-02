//! Tasks.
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

/// The operations on tasks. Get it with [`Bexio::tasks`].
#[derive(Debug, Clone)]
pub struct Tasks {
    pub(crate) bexio: Bexio,
}

impl Tasks {
    /// Fetch a list of tasks
    ///
    /// This action fetches a list of all tasks
    ///
    /// `GET /2.0/task`
    ///
    /// Scopes: `task_show`.
    pub async fn list(&self, params: &ListParams) -> Result<Vec<Task>> {
        let path = "/2.0/task".to_owned();
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Every result of [`Tasks::list`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn list_all(&self, params: &ListParams) -> Result<Vec<Task>> {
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

    /// Create task
    ///
    /// This action creates a new task
    ///
    /// `POST /2.0/task`
    ///
    /// Scopes: `task_edit`.
    pub async fn create(&self, body: &TaskInput) -> Result<Task> {
        let path = "/2.0/task".to_owned();
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Search tasks
    ///
    /// Search tasks via query. Please refer to the Search section for detailed instructions. The following search fields are supported: * 'subject' * 'updated_at' * 'user_id' * 'contact_id' * 'todo_status_id' * 'module_id' * 'entry_id'
    ///
    /// `POST /2.0/task/search`
    ///
    /// Scopes: `task_show`.
    pub async fn search(&self, search: &Search, params: &ListParams) -> Result<Vec<Task>> {
        let path = "/2.0/task/search".to_owned();
        self.bexio
            .json(
                Method::POST,
                &path,
                &params.to_query(),
                json_payload(search)?,
            )
            .await
    }

    /// Every result of [`Tasks::search`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn search_all(&self, search: &Search, params: &ListParams) -> Result<Vec<Task>> {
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

    /// Fetch a task
    ///
    /// This action fetches a single task
    ///
    /// `GET /2.0/task/{task_id}`
    ///
    /// Scopes: `task_show`.
    pub async fn show(&self, task_id: i64) -> Result<Task> {
        let path = format!("/2.0/task/{task_id}");
        self.bexio
            .json(Method::GET, &path, &[], Payload::None)
            .await
    }

    /// Edit a task
    ///
    /// This action edits a single task
    ///
    /// `POST /2.0/task/{task_id}`
    ///
    /// Scopes: `task_show`.
    pub async fn edit(&self, task_id: i64, body: &TaskInput) -> Result<Task> {
        let path = format!("/2.0/task/{task_id}");
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Delete a task
    ///
    /// This action permanently deletes a task. It cannot be undone.
    ///
    /// `DELETE /2.0/task/{task_id}`
    ///
    /// Scopes: `task_edit`.
    pub async fn delete(&self, task_id: i64) -> Result<Success> {
        let path = format!("/2.0/task/{task_id}");
        self.bexio
            .json(Method::DELETE, &path, &[], Payload::None)
            .await
    }

    /// Task priorities
    ///
    /// This action fetches a list of all task priorities
    ///
    /// `GET /2.0/todo_priority`
    ///
    /// Scopes: `task_show`.
    pub async fn list_priorities(&self, params: &ListParams) -> Result<Vec<Priority>> {
        let path = "/2.0/todo_priority".to_owned();
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Every result of [`Tasks::list_priorities`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn list_priorities_all(&self, params: &ListParams) -> Result<Vec<Priority>> {
        let mut params = params.clone();
        let mut all = Vec::new();

        loop {
            params.limit = Some(PAGE);
            params.offset = Some(all.len() as i64);
            let page = self.list_priorities(&params).await?;
            let last = (page.len() as i64) < PAGE;
            all.extend(page);

            if last {
                return Ok(all);
            }
        }
    }

    /// Task status
    ///
    /// This action fetches a list of all task status
    ///
    /// `GET /2.0/todo_status`
    ///
    /// Scopes: `task_show`.
    pub async fn list_status(&self, params: &ListParams) -> Result<Vec<Status>> {
        let path = "/2.0/todo_status".to_owned();
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Every result of [`Tasks::list_status`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn list_status_all(&self, params: &ListParams) -> Result<Vec<Status>> {
        let mut params = params.clone();
        let mut all = Vec::new();

        loop {
            params.limit = Some(PAGE);
            params.offset = Some(all.len() as i64);
            let page = self.list_status(&params).await?;
            let last = (page.len() as i64) < PAGE;
            all.extend(page);

            if last {
                return Ok(all);
            }
        }
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Task {
    /// `id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// References a user object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub user_id: Option<i64>,
    /// `finish_date`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub finish_date: Option<String>,
    /// `subject`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub subject: Option<String>,
    /// `place`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub place: Option<i64>,
    /// `info`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub info: Option<String>,
    /// References a contact object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub contact_id: Option<i64>,
    /// References a contact object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub sub_contact_id: Option<i64>,
    /// References a project object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub project_id: Option<i64>,
    /// `entry_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub entry_id: Option<i64>,
    /// `module_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub module_id: Option<i64>,
    /// `todo_status_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub todo_status_id: Option<i64>,
    /// `todo_priority_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub todo_priority_id: Option<i64>,
    /// `has_reminder`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub has_reminder: Option<bool>,
    /// Is required if 'have_remember' is set to true.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub remember_type_id: Option<i64>,
    /// Is required if 'have_remember' is set to true.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub remember_time_id: Option<i64>,
    /// `communication_kind_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub communication_kind_id: Option<i64>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What to ask for. Everything is optional: `Default::default()` asks for bexio's defaults.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ListParams {
    /// Defines the order of the results. Multiple sort parameters can be combined by using a comma separator. '_asc' and '_desc' can be appended to any parameter to either sort ascending (default) or descending.
    ///
    /// One of: `id`, `finish_date`.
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
pub struct TaskInput {
    /// References a user object
    pub user_id: i64,
    /// `finish_date`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub finish_date: Option<String>,
    /// `subject`.
    pub subject: String,
    /// `info`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub info: Option<String>,
    /// References a contact object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_id: Option<i64>,
    /// References a contact object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sub_contact_id: Option<i64>,
    /// References a project object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pr_project_id: Option<i64>,
    /// `entry_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entry_id: Option<i64>,
    /// `module_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub module_id: Option<i64>,
    /// `todo_status_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub todo_status_id: Option<i64>,
    /// `todo_priority_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub todo_priority_id: Option<i64>,
    /// `have_remember`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub have_remember: Option<bool>,
    /// Is required if 'have_remember' is set to true.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remember_type_id: Option<i64>,
    /// Is required if 'have_remember' is set to true.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remember_time_id: Option<i64>,
    /// `communication_kind_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub communication_kind_id: Option<i64>,
}

impl TaskInput {
    /// With what bexio requires. Set the rest on the fields.
    pub fn new(user_id: i64, subject: impl Into<String>) -> Self {
        Self {
            user_id,
            subject: subject.into(),
            ..Self::default()
        }
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Priority {
    /// `id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// `name`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub name: Option<String>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Status {
    /// `id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// `name`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub name: Option<String>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}
