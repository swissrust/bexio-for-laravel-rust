//! Projects.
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

/// The operations on projects. Get it with [`Bexio::projects`].
#[derive(Debug, Clone)]
pub struct Projects {
    pub(crate) bexio: Bexio,
}

impl Projects {
    /// Fetch a list of projects
    ///
    /// This action fetches a list of all projects
    ///
    /// `GET /2.0/pr_project`
    ///
    /// Scopes: `project_show`.
    pub async fn list(&self, params: &ListParams) -> Result<Vec<Project>> {
        let path = "/2.0/pr_project".to_owned();
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Every result of [`Projects::list`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn list_all(&self, params: &ListParams) -> Result<Vec<Project>> {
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

    /// Create project
    ///
    /// This action creates a new project
    ///
    /// `POST /2.0/pr_project`
    ///
    /// Scopes: `project_edit`.
    pub async fn create(&self, body: &ProjectInput) -> Result<Project> {
        let path = "/2.0/pr_project".to_owned();
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Search projects
    ///
    /// Search projects via query. Please refer to the Search section for detailed instructions. The following search fields are supported: * 'name' * 'contact_id' * 'pr_state_id'
    ///
    /// `POST /2.0/pr_project/search`
    ///
    /// Scopes: `project_show`.
    pub async fn search(&self, search: &Search, params: &ListParams) -> Result<Vec<Project>> {
        let path = "/2.0/pr_project/search".to_owned();
        self.bexio
            .json(
                Method::POST,
                &path,
                &params.to_query(),
                json_payload(search)?,
            )
            .await
    }

    /// Every result of [`Projects::search`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn search_all(&self, search: &Search, params: &ListParams) -> Result<Vec<Project>> {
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

    /// Fetch a project
    ///
    /// This action fetches a single project
    ///
    /// `GET /2.0/pr_project/{project_id}`
    ///
    /// Scopes: `project_show`.
    pub async fn show(&self, project_id: i64) -> Result<Project> {
        let path = format!("/2.0/pr_project/{project_id}");
        self.bexio
            .json(Method::GET, &path, &[], Payload::None)
            .await
    }

    /// Edit a project
    ///
    /// This action edits a single project
    ///
    /// `POST /2.0/pr_project/{project_id}`
    ///
    /// Scopes: `project_edit`.
    pub async fn edit(&self, project_id: i64, body: &ProjectInput) -> Result<Project> {
        let path = format!("/2.0/pr_project/{project_id}");
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Delete a project
    ///
    /// This action permanently deletes a project. It cannot be undone.
    ///
    /// `DELETE /2.0/pr_project/{project_id}`
    ///
    /// Scopes: `project_edit`.
    pub async fn delete(&self, project_id: i64) -> Result<Success> {
        let path = format!("/2.0/pr_project/{project_id}");
        self.bexio
            .json(Method::DELETE, &path, &[], Payload::None)
            .await
    }

    /// Archive a project
    ///
    /// This action archives a project
    ///
    /// `POST /2.0/pr_project/{project_id}/archive`
    ///
    /// Scopes: `project_edit`.
    pub async fn archive(&self, project_id: i64) -> Result<Success> {
        let path = format!("/2.0/pr_project/{project_id}/archive");
        self.bexio
            .json(Method::POST, &path, &[], Payload::None)
            .await
    }

    /// Unarchive a project
    ///
    /// This action unarchives an archived project
    ///
    /// `POST /2.0/pr_project/{project_id}/reactivate`
    ///
    /// Scopes: `project_edit`.
    pub async fn unarchive(&self, project_id: i64) -> Result<Success> {
        let path = format!("/2.0/pr_project/{project_id}/reactivate");
        self.bexio
            .json(Method::POST, &path, &[], Payload::None)
            .await
    }

    /// Project status
    ///
    /// This action fetches a list of project status
    ///
    /// `GET /2.0/pr_project_state`
    ///
    /// Scopes: `general`.
    pub async fn list_status(&self) -> Result<Vec<Status>> {
        let path = "/2.0/pr_project_state".to_owned();
        self.bexio
            .json(Method::GET, &path, &[], Payload::None)
            .await
    }

    /// Project types
    ///
    /// This action fetches a list of project types
    ///
    /// `GET /2.0/pr_project_type`
    ///
    /// Scopes: `general`.
    pub async fn list_type(&self, params: &ListTypeParams) -> Result<Vec<Type>> {
        let path = "/2.0/pr_project_type".to_owned();
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Fetch a list of milestones
    ///
    /// This action fetches a list of all milestones for a given project
    ///
    /// `GET /3.0/projects/{project_id}/milestones`
    ///
    /// Scopes: `project_show`.
    pub async fn list_milestones(
        &self,
        project_id: i64,
        params: &ListMilestonesParams,
    ) -> Result<Vec<Milestone>> {
        let path = format!("/3.0/projects/{project_id}/milestones");
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Every result of [`Projects::list_milestones`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn list_milestones_all(
        &self,
        project_id: i64,
        params: &ListMilestonesParams,
    ) -> Result<Vec<Milestone>> {
        let mut params = params.clone();
        let mut all = Vec::new();

        loop {
            params.limit = Some(PAGE);
            params.offset = Some(all.len() as i64);
            let page = self.list_milestones(project_id, &params).await?;
            let last = (page.len() as i64) < PAGE;
            all.extend(page);

            if last {
                return Ok(all);
            }
        }
    }

    /// Create milestone
    ///
    /// This action creates a new milestone
    ///
    /// `POST /3.0/projects/{project_id}/milestones`
    ///
    /// Scopes: `project_edit`.
    pub async fn create_milestone(
        &self,
        project_id: i64,
        body: &MilestoneInput,
    ) -> Result<Milestone> {
        let path = format!("/3.0/projects/{project_id}/milestones");
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Fetch a milestone
    ///
    /// This action fetches a single milestone
    ///
    /// `GET /3.0/projects/{project_id}/milestones/{milestone_id}`
    ///
    /// Scopes: `project_show`.
    pub async fn show_milestone(&self, project_id: i64, milestone_id: i64) -> Result<Milestone> {
        let path = format!("/3.0/projects/{project_id}/milestones/{milestone_id}");
        self.bexio
            .json(Method::GET, &path, &[], Payload::None)
            .await
    }

    /// Edit a milestone
    ///
    /// This action edits a single milestone
    ///
    /// `POST /3.0/projects/{project_id}/milestones/{milestone_id}`
    ///
    /// Scopes: `project_edit`.
    pub async fn edit_milestone(
        &self,
        project_id: i64,
        milestone_id: i64,
        body: &MilestoneInput,
    ) -> Result<Milestone> {
        let path = format!("/3.0/projects/{project_id}/milestones/{milestone_id}");
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Delete a milestone
    ///
    /// This action permanently deletes a milestone. It cannot be undone.
    ///
    /// `DELETE /3.0/projects/{project_id}/milestones/{milestone_id}`
    ///
    /// Scopes: `project_edit`.
    pub async fn delete_milestone(&self, project_id: i64, milestone_id: i64) -> Result<Success> {
        let path = format!("/3.0/projects/{project_id}/milestones/{milestone_id}");
        self.bexio
            .json(Method::DELETE, &path, &[], Payload::None)
            .await
    }

    /// Fetch a list of work packages
    ///
    /// This action fetches a list of all work packages for a given project
    ///
    /// `GET /3.0/projects/{project_id}/packages`
    ///
    /// Scopes: `project_show`.
    pub async fn list_work_packages(
        &self,
        project_id: i64,
        params: &ListMilestonesParams,
    ) -> Result<Vec<WorkPackage>> {
        let path = format!("/3.0/projects/{project_id}/packages");
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Every result of [`Projects::list_work_packages`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn list_work_packages_all(
        &self,
        project_id: i64,
        params: &ListMilestonesParams,
    ) -> Result<Vec<WorkPackage>> {
        let mut params = params.clone();
        let mut all = Vec::new();

        loop {
            params.limit = Some(PAGE);
            params.offset = Some(all.len() as i64);
            let page = self.list_work_packages(project_id, &params).await?;
            let last = (page.len() as i64) < PAGE;
            all.extend(page);

            if last {
                return Ok(all);
            }
        }
    }

    /// Create work package
    ///
    /// This action creates a new work package
    ///
    /// `POST /3.0/projects/{project_id}/packages`
    ///
    /// Scopes: `project_edit`.
    pub async fn create_work_package(
        &self,
        project_id: i64,
        body: &WorkPackageInput,
    ) -> Result<WorkPackage> {
        let path = format!("/3.0/projects/{project_id}/packages");
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Fetch a work package
    ///
    /// This action fetches a single work package
    ///
    /// `GET /3.0/projects/{project_id}/packages/{package_id}`
    ///
    /// Scopes: `project_show`.
    pub async fn show_work_package(&self, project_id: i64, package_id: i64) -> Result<WorkPackage> {
        let path = format!("/3.0/projects/{project_id}/packages/{package_id}");
        self.bexio
            .json(Method::GET, &path, &[], Payload::None)
            .await
    }

    /// Edit a work package
    ///
    /// This action edits a single work package
    ///
    /// `PATCH /3.0/projects/{project_id}/packages/{package_id}`
    ///
    /// Scopes: `project_edit`.
    pub async fn edit_work_package(
        &self,
        project_id: i64,
        package_id: i64,
        body: &WorkPackageInput,
    ) -> Result<WorkPackage> {
        let path = format!("/3.0/projects/{project_id}/packages/{package_id}");
        self.bexio
            .json(Method::PATCH, &path, &[], json_payload(body)?)
            .await
    }

    /// Delete a work package
    ///
    /// This action permanently deletes a work package. It cannot be undone.
    ///
    /// `DELETE /3.0/projects/{project_id}/packages/{package_id}`
    ///
    /// Scopes: `project_edit`.
    pub async fn delete_work_package(&self, project_id: i64, package_id: i64) -> Result<Success> {
        let path = format!("/3.0/projects/{project_id}/packages/{package_id}");
        self.bexio
            .json(Method::DELETE, &path, &[], Payload::None)
            .await
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Project {
    /// `id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// The uuid of the project.
    #[serde(default, deserialize_with = "lenient::text")]
    pub uuid: Option<String>,
    /// `nr`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub nr: Option<String>,
    /// `name`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub name: Option<String>,
    /// `start_date`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub start_date: Option<String>,
    /// `end_date`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub end_date: Option<String>,
    /// `comment`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub comment: Option<String>,
    /// References a project status object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub pr_state_id: Option<i64>,
    /// References a project type object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub pr_project_type_id: Option<i64>,
    /// References a contact object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub contact_id: Option<i64>,
    /// References a contact object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub contact_sub_id: Option<i64>,
    /// The following invoice types are available: | Id | Name | Description | | ------ | ------ | ------ | | 1 | type_hourly_rate_service | Hourly rate for client services | | 2 | type_hourly_rate_employee | Hourly rate for employee | | 3 | type_hourly_rate_project | Hourly rate for project | | 4 | type_fix | Fix price for project |
    #[serde(default, deserialize_with = "lenient::integer")]
    pub pr_invoice_type_id: Option<i64>,
    /// This field can only be edited if the 'pr_invoice_type' is set. (Only supported for invoice types: 'type_hourly_rate_project' and 'type_fix')
    #[serde(default, deserialize_with = "lenient::text")]
    pub pr_invoice_type_amount: Option<String>,
    /// The following budget types are available: | Id | Name | Description | | ------ | ------ | ------ | | 1 | type_budgeted_costs | Total budget costs | | 2 | type_budgeted_hours | Total budget hours | | 3 | type_service_budget | Budget for each client services | | 4 | type_service_employees | Budget for each employee |
    #[serde(default, deserialize_with = "lenient::number")]
    pub pr_budget_type_id: Option<f64>,
    /// This field can only be edited if the 'pr_budget_type' is set. (Only supported for budget types: 'type_budgeted_costs' and 'type_budgeted_hours')
    #[serde(default, deserialize_with = "lenient::text")]
    pub pr_budget_type_amount: Option<String>,
    /// References a user object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub user_id: Option<i64>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What to ask for. Everything is optional: `Default::default()` asks for bexio's defaults.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ListParams {
    /// Defines the order of the results. Multiple sort parameters can be combined by using a comma separator. '_asc' and '_desc' can be appended to any parameter to either sort ascending (default) or descending.
    ///
    /// One of: `id`, `name`.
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
pub struct ProjectInput {
    /// Can not be used if “automatic numbering” is activated in frontend-settings. Required if “automatic numbering” deactivated. <https://help.bexio.com/s/article/000001721>
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document_nr: Option<String>,
    /// `name`.
    pub name: String,
    /// `start_date`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,
    /// `end_date`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    /// `comment`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
    /// References a project status object
    pub pr_state_id: i64,
    /// References a project type object
    pub pr_project_type_id: i64,
    /// References a contact object
    pub contact_id: i64,
    /// References a contact object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_sub_id: Option<i64>,
    /// The following invoice types are available: | Id | Name | Description | | ------ | ------ | ------ | | 1 | type_hourly_rate_service | Hourly rate for client services | | 2 | type_hourly_rate_employee | Hourly rate for employee | | 3 | type_hourly_rate_project | Hourly rate for project | | 4 | type_fix | Fix price for project |
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pr_invoice_type_id: Option<i64>,
    /// This field can only be edited if the 'pr_invoice_type' is set. (Only supported for invoice types: 'type_hourly_rate_project' and 'type_fix')
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pr_invoice_type_amount: Option<String>,
    /// The following budget types are available: | Id | Name | Description | | ------ | ------ | ------ | | 1 | type_budgeted_costs | Total budget costs | | 2 | type_budgeted_hours | Total budget hours | | 3 | type_service_budget | Budget for each client services | | 4 | type_service_employees | Budget for each employee |
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pr_budget_type_id: Option<f64>,
    /// This field can only be edited if the 'pr_budget_type' is set. (Only supported for budget types: 'type_budgeted_costs' and 'type_budgeted_hours')
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pr_budget_type_amount: Option<String>,
    /// References a user object
    pub user_id: i64,
}

impl ProjectInput {
    /// With what bexio requires. Set the rest on the fields.
    pub fn new(
        name: impl Into<String>,
        pr_state_id: i64,
        pr_project_type_id: i64,
        contact_id: i64,
        user_id: i64,
    ) -> Self {
        Self {
            name: name.into(),
            pr_state_id,
            pr_project_type_id,
            contact_id,
            user_id,
            ..Self::default()
        }
    }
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

/// What to ask for. Everything is optional: `Default::default()` asks for bexio's defaults.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ListTypeParams {
    /// Defines the order of the results. Multiple sort parameters can be combined by using a comma separator. '_asc' and '_desc' can be appended to any parameter to either sort ascending (default) or descending.
    ///
    /// One of: `id`, `name`.
    pub order_by: Option<String>,
}

impl ListTypeParams {
    fn to_query(&self) -> Vec<(String, String)> {
        let mut query = Vec::new();
        if let Some(value) = &self.order_by {
            query.push(("order_by".to_owned(), value.to_string()));
        }
        query
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Type {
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

/// What to ask for. Everything is optional: `Default::default()` asks for bexio's defaults.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ListMilestonesParams {
    /// Limit the number of results (max is 2000)
    pub limit: Option<i64>,
    /// Skip over a number of elements by specifying an offset value for the query
    pub offset: Option<i64>,
}

impl ListMilestonesParams {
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

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Milestone {
    /// The id of the main resource
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// The name of the milestone
    #[serde(default, deserialize_with = "lenient::text")]
    pub name: Option<String>,
    /// The end date for the milestone
    #[serde(default, deserialize_with = "lenient::text")]
    pub end_date: Option<String>,
    /// Description for milestone
    #[serde(default, deserialize_with = "lenient::text")]
    pub comment: Option<String>,
    /// Higher level milestone
    #[serde(default, deserialize_with = "lenient::integer")]
    pub pr_parent_milestone_id: Option<i64>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What to send.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct MilestoneInput {
    /// The name of the milestone
    pub name: String,
    /// The end date for the milestone
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    /// Description for milestone
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
    /// Higher level milestone
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pr_parent_milestone_id: Option<i64>,
}

impl MilestoneInput {
    /// With what bexio requires. Set the rest on the fields.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            ..Self::default()
        }
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WorkPackage {
    /// The id of the main resource
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// The name of the work package
    #[serde(default, deserialize_with = "lenient::text")]
    pub name: Option<String>,
    /// time spent on work package
    #[serde(default, deserialize_with = "lenient::number")]
    pub spent_time_in_hours: Option<f64>,
    /// estimated time on work package
    #[serde(default, deserialize_with = "lenient::number")]
    pub estimated_time_in_hours: Option<f64>,
    /// Description for work package
    #[serde(default, deserialize_with = "lenient::text")]
    pub comment: Option<String>,
    /// References a milestone object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub pr_milestone_id: Option<i64>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What to send.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct WorkPackageInput {
    /// The name of the work package
    pub name: String,
    /// time spent on work package
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spent_time_in_hours: Option<f64>,
    /// estimated time on work package
    #[serde(skip_serializing_if = "Option::is_none")]
    pub estimated_time_in_hours: Option<f64>,
    /// Description for work package
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
    /// References a milestone object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pr_milestone_id: Option<i64>,
}

impl WorkPackageInput {
    /// With what bexio requires. Set the rest on the fields.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            ..Self::default()
        }
    }
}
