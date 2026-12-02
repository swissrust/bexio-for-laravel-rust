//! Expenses.
//!
//! Written by `tools/generate.py` from bexio's API description. Don't edit it by hand.

#![allow(clippy::too_many_arguments, unused_imports)]

use crate::client::{Payload, json_payload, segment};
use crate::{Bexio, Result, lenient};
use laravel::http::Method;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The operations on expenses. Get it with [`Bexio::expenses`].
#[derive(Debug, Clone)]
pub struct Expenses {
    pub(crate) bexio: Bexio,
}

impl Expenses {
    /// Get Expenses
    ///
    /// Endpoint for retrieving Expenses
    ///
    /// `GET /4.0/expenses`
    ///
    /// Scopes: `contact_show`, `openid`.
    pub async fn list(&self, params: &ListParams) -> Result<ExpenseList> {
        let path = "/4.0/expenses".to_owned();
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Create new Expense
    ///
    /// Endpoint for creating Expense
    ///
    /// `POST /4.0/expenses`
    ///
    /// Scopes: `contact_show`, `openid`.
    pub async fn create(&self, body: &ExpenseInput) -> Result<Expense> {
        let path = "/4.0/expenses".to_owned();
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Get Expense
    ///
    /// Endpoint for retrieving Expense by id
    ///
    /// `GET /4.0/expenses/{id}`
    ///
    /// Scopes: `contact_show`, `openid`.
    pub async fn show(&self, id: &str) -> Result<Expense> {
        let path = format!("/4.0/expenses/{id}", id = segment(id));
        self.bexio
            .json(Method::GET, &path, &[], Payload::None)
            .await
    }

    /// Update Expense
    ///
    /// Endpoint for updating Expense
    ///
    /// `PUT /4.0/expenses/{id}`
    ///
    /// Scopes: `contact_show`, `openid`.
    pub async fn update(&self, id: &str, body: &ExpenseUpdate) -> Result<Expense> {
        let path = format!("/4.0/expenses/{id}", id = segment(id));
        self.bexio
            .json(Method::PUT, &path, &[], json_payload(body)?)
            .await
    }

    /// Delete Expense
    ///
    /// Endpoint for deleting Expense by id. Expense cannot be removed when it is DONE.
    ///
    /// `DELETE /4.0/expenses/{id}`
    ///
    /// Scopes: `contact_show`, `openid`.
    pub async fn delete(&self, id: &str) -> Result<()> {
        let path = format!("/4.0/expenses/{id}", id = segment(id));
        self.bexio
            .json::<serde_json::Value>(Method::DELETE, &path, &[], Payload::None)
            .await?;
        Ok(())
    }

    /// Update Expense status
    ///
    /// # Changing status from DRAFT to DONE When changing status to DONE there are specific validations triggered: 1. 'bank_account_id' is required. 2. 'base_currency_amount' is required when 'curency_code' does not equal 'base_currency_code' and must be greater than 0. 3. 'booking_account_id' is required. And this Booking Account: * Cannot be a system asset account (account type ID 3, is_locked true) * Cannot be a system liability account (account type ID 4, is_locked true) * Cannot be a system complete account (account type ID 5, is_locked true) 4. 'document_no' cannot be blank and must be unique a
    ///
    /// `PUT /4.0/expenses/{id}/bookings/{status}`
    ///
    /// Scopes: `contact_show`, `openid`.
    pub async fn update_booking_status(&self, id: &str, status: &str) -> Result<BookingStatus> {
        let path = format!(
            "/4.0/expenses/{id}/bookings/{status}",
            id = segment(id),
            status = segment(status)
        );
        self.bexio
            .json(Method::PUT, &path, &[], Payload::None)
            .await
    }

    /// Execute Expense action
    ///
    /// Endpoint for executing actions for Expense
    ///
    /// `POST /4.0/expenses/{id}/actions`
    ///
    /// Scopes: `contact_show`, `openid`.
    pub async fn run_action(&self, id: &str, body: &RunActionBody) -> Result<RunActionAnswer> {
        let path = format!("/4.0/expenses/{id}/actions", id = segment(id));
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Validate whether document number is available or not
    ///
    /// Endpoint for retrieving validation for document number
    ///
    /// `GET /4.0/expenses/documentnumbers`
    ///
    /// Scopes: `contact_show`, `openid`.
    pub async fn validate_document_number(
        &self,
        params: &ValidateDocumentNumberParams,
    ) -> Result<ValidateDocumentNumberAnswer> {
        let path = "/4.0/expenses/documentnumbers".to_owned();
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }
}

/// Address
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ExpenseAddress {
    /// `title`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub title: Option<String>,
    /// `salutation`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub salutation: Option<String>,
    /// `firstname_suffix`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub firstname_suffix: Option<String>,
    /// `lastname_company`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub lastname_company: Option<String>,
    /// `address_line`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub address_line: Option<String>,
    /// `postcode`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub postcode: Option<String>,
    /// `city`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub city: Option<String>,
    /// `country_code`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub country_code: Option<String>,
    /// `main_contact_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub main_contact_id: Option<i64>,
    /// `contact_address_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub contact_address_id: Option<i64>,
    /// `type`.
    ///
    /// One of: `PRIVATE`, `COMPANY`.
    #[serde(rename = "type", default, deserialize_with = "lenient::text")]
    pub type_: Option<String>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Expense {
    /// `id`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub id: Option<String>,
    /// `document_no`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub document_no: Option<String>,
    /// `title`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub title: Option<String>,
    /// `status`.
    ///
    /// One of: `DRAFT`, `DONE`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub status: Option<String>,
    /// `firstname_suffix`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub firstname_suffix: Option<String>,
    /// `lastname_company`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub lastname_company: Option<String>,
    /// `created_at`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub created_at: Option<String>,
    /// `supplier_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub supplier_id: Option<i64>,
    /// `paid_on`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub paid_on: Option<String>,
    /// `bank_account_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub bank_account_id: Option<i64>,
    /// `booking_account_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub booking_account_id: Option<i64>,
    /// `currency_code`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub currency_code: Option<String>,
    /// `base_currency_code`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub base_currency_code: Option<String>,
    /// `exchange_rate`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub exchange_rate: Option<f64>,
    /// `amount`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub amount: Option<f64>,
    /// `tax_man`.
    ///
    /// Deprecated by bexio.
    #[serde(default, deserialize_with = "lenient::number")]
    pub tax_man: Option<f64>,
    /// Calculated based on 'amount' and 'tax_id'.
    #[serde(default, deserialize_with = "lenient::number")]
    pub tax_calc: Option<f64>,
    /// `tax_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub tax_id: Option<i64>,
    /// `base_currency_amount`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub base_currency_amount: Option<f64>,
    /// When Expense is RECONCILED then this stores reconciled transaction's id.
    #[serde(default, deserialize_with = "lenient::text")]
    pub transaction_id: Option<String>,
    /// Id of an Invoice to which this Expense was linked to.
    #[serde(default, deserialize_with = "lenient::text")]
    pub invoice_id: Option<String>,
    /// Id of a Project to which this Expense was linked to.
    #[serde(default, deserialize_with = "lenient::text")]
    pub project_id: Option<String>,
    /// Address
    #[serde(default, deserialize_with = "lenient::nested")]
    pub address: Option<ExpenseAddress>,
    /// `attachment_ids`.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub attachment_ids: Option<Vec<String>>,
    /// Joined 'firstname_suffix' and 'lastname_company' based on supplier (contact) type (COMPANY or PRIVATE).
    #[serde(default, deserialize_with = "lenient::text")]
    pub vendor: Option<String>,
    /// Net value of the Expense. Calculated based on 'amount' and 'tax_id'.
    #[serde(default, deserialize_with = "lenient::number")]
    pub net: Option<f64>,
    /// Gross value of the Expense. Calculated based on 'amount' and 'tax_id'.
    #[serde(default, deserialize_with = "lenient::number")]
    pub gross: Option<f64>,
    /// `chargeable_contact_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub chargeable_contact_id: Option<i64>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What to ask for. Everything is optional: `Default::default()` asks for bexio's defaults.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ListParams {
    /// results per page
    pub limit: Option<i64>,
    /// current page
    pub page: Option<i64>,
    /// sorting order
    pub order: Option<String>,
    /// field to sort by
    pub sort: Option<String>,
    /// filter for Expense 'vendor', text containing in fields lastname_company and firstname_suffix
    pub vendor: Option<String>,
    /// filter for Expense 'gross', the lowest accepted value
    pub gross_min: Option<f64>,
    /// filter for Expense 'gross', the greatest accepted value
    pub gross_max: Option<f64>,
    /// filter for Expense 'net', the lowest accepted value
    pub net_min: Option<f64>,
    /// filter for Expense 'net', the greatest accepted value
    pub net_max: Option<f64>,
    /// filter for Expense 'paid_on', the earliest accepted date
    pub paid_on_start: Option<String>,
    /// filter for Expense 'paid_on', the latest accepted date
    pub paid_on_end: Option<String>,
    /// filter for Expense 'created_at', the earliest accepted date
    pub created_at_start: Option<String>,
    /// filter for Expense 'created_at', the latest accepted date
    pub created_at_end: Option<String>,
    /// filter for Expense 'title', text containing in field
    pub title: Option<String>,
    /// filter for Expense 'currency_code', text containing in field
    pub currency_code: Option<String>,
    /// filter for Expense 'document_no', text containing in field
    pub document_no: Option<String>,
    /// filter for Expense 'supplier_id'
    pub supplier_id: Option<i64>,
    /// filter for Expense 'project_id'
    pub project_id: Option<String>,
}

impl ListParams {
    fn to_query(&self) -> Vec<(String, String)> {
        let mut query = Vec::new();
        if let Some(value) = &self.limit {
            query.push(("limit".to_owned(), value.to_string()));
        }
        if let Some(value) = &self.page {
            query.push(("page".to_owned(), value.to_string()));
        }
        if let Some(value) = &self.order {
            query.push(("order".to_owned(), value.to_string()));
        }
        if let Some(value) = &self.sort {
            query.push(("sort".to_owned(), value.to_string()));
        }
        if let Some(value) = &self.vendor {
            query.push(("vendor".to_owned(), value.to_string()));
        }
        if let Some(value) = &self.gross_min {
            query.push(("gross_min".to_owned(), value.to_string()));
        }
        if let Some(value) = &self.gross_max {
            query.push(("gross_max".to_owned(), value.to_string()));
        }
        if let Some(value) = &self.net_min {
            query.push(("net_min".to_owned(), value.to_string()));
        }
        if let Some(value) = &self.net_max {
            query.push(("net_max".to_owned(), value.to_string()));
        }
        if let Some(value) = &self.paid_on_start {
            query.push(("paid_on_start".to_owned(), value.to_string()));
        }
        if let Some(value) = &self.paid_on_end {
            query.push(("paid_on_end".to_owned(), value.to_string()));
        }
        if let Some(value) = &self.created_at_start {
            query.push(("created_at_start".to_owned(), value.to_string()));
        }
        if let Some(value) = &self.created_at_end {
            query.push(("created_at_end".to_owned(), value.to_string()));
        }
        if let Some(value) = &self.title {
            query.push(("title".to_owned(), value.to_string()));
        }
        if let Some(value) = &self.currency_code {
            query.push(("currency_code".to_owned(), value.to_string()));
        }
        if let Some(value) = &self.document_no {
            query.push(("document_no".to_owned(), value.to_string()));
        }
        if let Some(value) = &self.supplier_id {
            query.push(("supplier_id".to_owned(), value.to_string()));
        }
        if let Some(value) = &self.project_id {
            query.push(("project_id".to_owned(), value.to_string()));
        }
        query
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ExpenseListItem {
    /// `id`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub id: Option<String>,
    /// `document_no`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub document_no: Option<String>,
    /// `title`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub title: Option<String>,
    /// `status`.
    ///
    /// One of: `DRAFT`, `DONE`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub status: Option<String>,
    /// `firstname_suffix`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub firstname_suffix: Option<String>,
    /// `lastname_company`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub lastname_company: Option<String>,
    /// Joined 'firstname_suffix' and 'lastname_company' based on supplier (contact) type (COMPANY or PRIVATE).
    #[serde(default, deserialize_with = "lenient::text")]
    pub vendor: Option<String>,
    /// `created_at`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub created_at: Option<String>,
    /// `paid_on`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub paid_on: Option<String>,
    /// `booking_account_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub booking_account_id: Option<i64>,
    /// `currency_code`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub currency_code: Option<String>,
    /// Net value of the Expense. Calculated based on 'amount' and 'tax_id'.
    #[serde(default, deserialize_with = "lenient::number")]
    pub net: Option<f64>,
    /// Gross value of the Expense. Calculated based on 'amount' and 'tax_id'.
    #[serde(default, deserialize_with = "lenient::number")]
    pub gross: Option<f64>,
    /// `project_id`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub project_id: Option<String>,
    /// `chargeable_contact_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub chargeable_contact_id: Option<i64>,
    /// When Expense is RECONCILED then this stores reconciled transaction's id.
    #[serde(default, deserialize_with = "lenient::text")]
    pub transaction_id: Option<String>,
    /// Id of an Invoice to which this Expense was linked to.
    #[serde(default, deserialize_with = "lenient::text")]
    pub invoice_id: Option<String>,
    /// `attachment_ids`.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub attachment_ids: Option<Vec<String>>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ExpenseListPaging {
    /// `page`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub page: Option<i64>,
    /// `page_size`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub page_size: Option<i64>,
    /// `page_count`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub page_count: Option<i64>,
    /// `item_count`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub item_count: Option<i64>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ExpenseList {
    /// `data`.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub data: Option<Vec<Expense>>,
    /// `paging`.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub paging: Option<ExpenseListPaging>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// Address
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct ExpenseInputAddress {
    /// `title`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// `salutation`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub salutation: Option<String>,
    /// `firstname_suffix`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub firstname_suffix: Option<String>,
    /// `lastname_company`.
    pub lastname_company: String,
    /// `address_line`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address_line: Option<String>,
    /// `postcode`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub postcode: Option<String>,
    /// `city`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    /// `country_code`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    /// `main_contact_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub main_contact_id: Option<i64>,
    /// `contact_address_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_address_id: Option<i64>,
    /// `type`.
    ///
    /// One of: `PRIVATE`, `COMPANY`.
    #[serde(rename = "type")]
    pub type_: String,
}

impl ExpenseInputAddress {
    /// With what bexio requires. Set the rest on the fields.
    pub fn new(lastname_company: impl Into<String>, type_: impl Into<String>) -> Self {
        Self {
            lastname_company: lastname_company.into(),
            type_: type_.into(),
            ..Self::default()
        }
    }
}

/// What to send.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct ExpenseInput {
    /// `paid_on`.
    pub paid_on: String,
    /// `currency_code`.
    pub currency_code: String,
    /// `supplier_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supplier_id: Option<i64>,
    /// `title`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// `bank_account_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bank_account_id: Option<i64>,
    /// `booking_account_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub booking_account_id: Option<i64>,
    /// Maximum of 17 digits and maximum of 2 decimal digits.
    pub amount: f64,
    /// `tax_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_id: Option<i64>,
    /// Required when 'currency_code' is different from 'base_currency_code' (taken from settings). Maximum of 5 digits and maximum of 10 decimal digits.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exchange_rate: Option<f64>,
    /// Required when 'currency_code' is different from 'base_currency_code' (taken from settings). Maximum of 17 digits and maximum of 2 decimal digits.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_currency_amount: Option<f64>,
    /// List of file ids that should be attached to this Expense. Cannot have duplicates.
    pub attachment_ids: Vec<String>,
    /// Address
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<ExpenseInputAddress>,
}

impl ExpenseInput {
    /// With what bexio requires. Set the rest on the fields.
    pub fn new(
        paid_on: impl Into<String>,
        currency_code: impl Into<String>,
        amount: f64,
        attachment_ids: Vec<String>,
    ) -> Self {
        Self {
            paid_on: paid_on.into(),
            currency_code: currency_code.into(),
            amount,
            attachment_ids,
            ..Self::default()
        }
    }
}

/// When updating Expense in status DONE, only 'attachment_ids' will be updated (as API is still evolving).
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct ExpenseUpdate {
    /// `paid_on`.
    pub paid_on: String,
    /// `currency_code`.
    pub currency_code: String,
    /// Required when 'currency_code' is different from 'base_currency_code' (taken from settings). Maximum of 5 digits and maximum of 10 decimal digits.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exchange_rate: Option<f64>,
    /// `supplier_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supplier_id: Option<i64>,
    /// `document_no`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document_no: Option<String>,
    /// `title`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// `bank_account_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bank_account_id: Option<i64>,
    /// `booking_account_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub booking_account_id: Option<i64>,
    /// Maximum of 17 digits and maximum of 2 decimal digits.
    pub amount: f64,
    /// `tax_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_id: Option<i64>,
    /// Maximum of 17 digits and maximum of 2 decimal digits.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_currency_amount: Option<f64>,
    /// List of file ids that should be attached to this Expense. Cannot have duplicates.
    pub attachment_ids: Vec<String>,
    /// Address
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<ExpenseInputAddress>,
}

impl ExpenseUpdate {
    /// With what bexio requires. Set the rest on the fields.
    pub fn new(
        paid_on: impl Into<String>,
        currency_code: impl Into<String>,
        amount: f64,
        attachment_ids: Vec<String>,
    ) -> Self {
        Self {
            paid_on: paid_on.into(),
            currency_code: currency_code.into(),
            amount,
            attachment_ids,
            ..Self::default()
        }
    }
}

/// Address
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BookingStatusAddress {
    /// `title`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub title: Option<String>,
    /// `salutation`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub salutation: Option<String>,
    /// `firstname_suffix`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub firstname_suffix: Option<String>,
    /// `lastname_company`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub lastname_company: Option<String>,
    /// `address_line`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub address_line: Option<String>,
    /// `postcode`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub postcode: Option<String>,
    /// `city`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub city: Option<String>,
    /// `country_code`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub country_code: Option<String>,
    /// `main_contact_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub main_contact_id: Option<i64>,
    /// `contact_address_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub contact_address_id: Option<i64>,
    /// `type`.
    ///
    /// One of: `PRIVATE`, `COMPANY`.
    #[serde(rename = "type", default, deserialize_with = "lenient::text")]
    pub type_: Option<String>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BookingStatus {
    /// `id`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub id: Option<String>,
    /// `document_no`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub document_no: Option<String>,
    /// `title`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub title: Option<String>,
    /// `status`.
    ///
    /// One of: `DRAFT`, `DONE`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub status: Option<String>,
    /// `firstname_suffix`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub firstname_suffix: Option<String>,
    /// `lastname_company`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub lastname_company: Option<String>,
    /// `created_at`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub created_at: Option<String>,
    /// `supplier_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub supplier_id: Option<i64>,
    /// `paid_on`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub paid_on: Option<String>,
    /// `bank_account_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub bank_account_id: Option<i64>,
    /// `booking_account_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub booking_account_id: Option<i64>,
    /// `currency_code`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub currency_code: Option<String>,
    /// `base_currency_code`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub base_currency_code: Option<String>,
    /// `exchange_rate`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub exchange_rate: Option<f64>,
    /// `amount`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub amount: Option<f64>,
    /// `tax_man`.
    ///
    /// Deprecated by bexio.
    #[serde(default, deserialize_with = "lenient::number")]
    pub tax_man: Option<f64>,
    /// Calculated based on 'amount' and 'tax_id'.
    #[serde(default, deserialize_with = "lenient::number")]
    pub tax_calc: Option<f64>,
    /// `tax_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub tax_id: Option<i64>,
    /// `base_currency_amount`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub base_currency_amount: Option<f64>,
    /// When Expense is RECONCILED then this stores reconciled transaction's id.
    #[serde(default, deserialize_with = "lenient::text")]
    pub transaction_id: Option<String>,
    /// Id of an Invoice to which this Expense was linked to.
    #[serde(default, deserialize_with = "lenient::text")]
    pub invoice_id: Option<String>,
    /// Id of a Project to which this Expense was linked to.
    #[serde(default, deserialize_with = "lenient::text")]
    pub project_id: Option<String>,
    /// Address
    #[serde(default, deserialize_with = "lenient::nested")]
    pub address: Option<BookingStatusAddress>,
    /// `attachment_ids`.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub attachment_ids: Option<Vec<String>>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What to send.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct RunActionBody {
    /// `action`.
    ///
    /// One of: `DUPLICATE`.
    pub action: String,
}

impl RunActionBody {
    /// With what bexio requires. Set the rest on the fields.
    pub fn new(action: impl Into<String>) -> Self {
        Self {
            action: action.into(),
        }
    }
}

/// Address
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RunActionAnswerAddress {
    /// `title`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub title: Option<String>,
    /// `salutation`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub salutation: Option<String>,
    /// `firstname_suffix`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub firstname_suffix: Option<String>,
    /// `lastname_company`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub lastname_company: Option<String>,
    /// `address_line`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub address_line: Option<String>,
    /// `postcode`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub postcode: Option<String>,
    /// `city`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub city: Option<String>,
    /// `country_code`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub country_code: Option<String>,
    /// `main_contact_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub main_contact_id: Option<i64>,
    /// `contact_address_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub contact_address_id: Option<i64>,
    /// `type`.
    ///
    /// One of: `PRIVATE`, `COMPANY`.
    #[serde(rename = "type", default, deserialize_with = "lenient::text")]
    pub type_: Option<String>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RunActionAnswer {
    /// `id`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub id: Option<String>,
    /// `document_no`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub document_no: Option<String>,
    /// `title`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub title: Option<String>,
    /// `status`.
    ///
    /// One of: `DRAFT`, `DONE`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub status: Option<String>,
    /// `firstname_suffix`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub firstname_suffix: Option<String>,
    /// `lastname_company`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub lastname_company: Option<String>,
    /// `created_at`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub created_at: Option<String>,
    /// `supplier_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub supplier_id: Option<i64>,
    /// `paid_on`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub paid_on: Option<String>,
    /// `bank_account_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub bank_account_id: Option<i64>,
    /// `booking_account_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub booking_account_id: Option<i64>,
    /// `currency_code`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub currency_code: Option<String>,
    /// `base_currency_code`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub base_currency_code: Option<String>,
    /// `exchange_rate`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub exchange_rate: Option<f64>,
    /// `amount`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub amount: Option<f64>,
    /// `tax_man`.
    ///
    /// Deprecated by bexio.
    #[serde(default, deserialize_with = "lenient::number")]
    pub tax_man: Option<f64>,
    /// Calculated based on 'amount' and 'tax_id'.
    #[serde(default, deserialize_with = "lenient::number")]
    pub tax_calc: Option<f64>,
    /// `tax_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub tax_id: Option<i64>,
    /// `base_currency_amount`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub base_currency_amount: Option<f64>,
    /// When Expense is RECONCILED then this stores reconciled transaction's id.
    #[serde(default, deserialize_with = "lenient::text")]
    pub transaction_id: Option<String>,
    /// Id of an Invoice to which this Expense was linked to.
    #[serde(default, deserialize_with = "lenient::text")]
    pub invoice_id: Option<String>,
    /// Id of a Project to which this Expense was linked to.
    #[serde(default, deserialize_with = "lenient::text")]
    pub project_id: Option<String>,
    /// Address
    #[serde(default, deserialize_with = "lenient::nested")]
    pub address: Option<RunActionAnswerAddress>,
    /// `attachment_ids`.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub attachment_ids: Option<Vec<String>>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What to ask for. Everything is optional: `Default::default()` asks for bexio's defaults.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ValidateDocumentNumberParams {
    /// document number to validate
    pub document_no: Option<String>,
}

impl ValidateDocumentNumberParams {
    fn to_query(&self) -> Vec<(String, String)> {
        let mut query = Vec::new();
        if let Some(value) = &self.document_no {
            query.push(("document_no".to_owned(), value.to_string()));
        }
        query
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ValidateDocumentNumberAnswer {
    /// Indicates wheter document number is unique among Expenses in status DONE.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub valid: Option<bool>,
    /// Unique Expense document number available to use. When valid is 'true' then this value is null.
    #[serde(default, deserialize_with = "lenient::text")]
    pub next_available_no: Option<String>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}
