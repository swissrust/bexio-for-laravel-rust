//! Bills.
//!
//! Written by `tools/generate.py` from bexio's API description. Don't edit it by hand.

#![allow(clippy::too_many_arguments, unused_imports)]

use crate::client::{Payload, json_payload, segment};
use crate::{Bexio, Result, lenient};
use laravel::http::Method;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The operations on bills. Get it with [`Bexio::bills`].
#[derive(Debug, Clone)]
pub struct Bills {
    pub(crate) bexio: Bexio,
}

impl Bills {
    /// Get Bills
    ///
    /// Endpoint for retrieving Bills
    ///
    /// `GET /4.0/purchase/bills`
    ///
    /// Scopes: `contact_show`, `openid`.
    pub async fn list(&self, params: &ListParams) -> Result<BillList> {
        let path = "/4.0/purchase/bills".to_owned();
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Create new Bill
    ///
    /// Endpoint for creating Bill
    ///
    /// `POST /4.0/purchase/bills`
    ///
    /// Scopes: `contact_show`, `openid`.
    pub async fn create(&self, body: &BillInput) -> Result<Bill> {
        let path = "/4.0/purchase/bills".to_owned();
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Get Bill
    ///
    /// Endpoint for retrieving Bill by id
    ///
    /// `GET /4.0/purchase/bills/{id}`
    ///
    /// Scopes: `contact_show`, `openid`.
    pub async fn show(&self, id: &str) -> Result<Bill> {
        let path = format!("/4.0/purchase/bills/{id}", id = segment(id));
        self.bexio
            .json(Method::GET, &path, &[], Payload::None)
            .await
    }

    /// Update Bill
    ///
    /// Endpoint for updating Bill
    ///
    /// `PUT /4.0/purchase/bills/{id}`
    ///
    /// Scopes: `contact_show`, `openid`.
    pub async fn update(&self, id: &str, body: &BillUpdate) -> Result<Bill> {
        let path = format!("/4.0/purchase/bills/{id}", id = segment(id));
        self.bexio
            .json(Method::PUT, &path, &[], json_payload(body)?)
            .await
    }

    /// Delete Bill
    ///
    /// Endpoint for deleting Bill by id. Bill can be removed when it is in status DRAFT only.
    ///
    /// `DELETE /4.0/purchase/bills/{id}`
    ///
    /// Scopes: `contact_show`, `openid`.
    pub async fn delete(&self, id: &str) -> Result<()> {
        let path = format!("/4.0/purchase/bills/{id}", id = segment(id));
        self.bexio
            .json::<serde_json::Value>(Method::DELETE, &path, &[], Payload::None)
            .await?;
        Ok(())
    }

    /// Update Bill status
    ///
    /// # Changing status to BOOKED When changing status to BOOKED there are specific validations triggered: 1. Bill must be in status DRAFT. 2. 'amount_man' is required and must be greater than 0 when 'manual_amount' is true. 3. 'amount_calc' is required and must be greater than 0 when 'manual_amount' is false. 4. 'exchange_rate' is required and must be greater than 0 when 'currency_code' does not equal 'base_currency_code'. 5. 'base_currency_amount' is required and must be greater than 0 when 'currency_code' does not equal 'base_currency_code'. 6. 'bill_date' must be in existing Business Year that i
    ///
    /// `PUT /4.0/purchase/bills/{id}/bookings/{status}`
    ///
    /// Scopes: `contact_show`, `openid`.
    pub async fn update_booking_status(&self, id: &str, status: &str) -> Result<BookingStatus> {
        let path = format!(
            "/4.0/purchase/bills/{id}/bookings/{status}",
            id = segment(id),
            status = segment(status)
        );
        self.bexio
            .json(Method::PUT, &path, &[], Payload::None)
            .await
    }

    /// Execute Bill action
    ///
    /// Endpoint for executing actions for Bill
    ///
    /// `POST /4.0/purchase/bills/{id}/actions`
    ///
    /// Scopes: `contact_show`, `openid`.
    pub async fn run_action(&self, id: &str, body: &RunActionBody) -> Result<RunActionAnswer> {
        let path = format!("/4.0/purchase/bills/{id}/actions", id = segment(id));
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Validate whether document number is available or not
    ///
    /// Endpoint for retrieving validation for document number
    ///
    /// `GET /4.0/purchase/documentnumbers/bills`
    ///
    /// Scopes: `contact_show`, `openid`.
    pub async fn validate_document_number(
        &self,
        params: &ValidateDocumentNumberParams,
    ) -> Result<ValidateDocumentNumberAnswer> {
        let path = "/4.0/purchase/documentnumbers/bills".to_owned();
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }
}

/// Address
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BillAddress {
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
pub struct BillLineItemsItem {
    /// `id`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub id: Option<String>,
    /// `position`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub position: Option<i64>,
    /// `title`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub title: Option<String>,
    /// `tax_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub tax_id: Option<i64>,
    /// Calculated based on 'amount' and 'tax_id'.
    #[serde(default, deserialize_with = "lenient::number")]
    pub tax_calc: Option<f64>,
    /// `amount`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub amount: Option<f64>,
    /// `booking_account_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub booking_account_id: Option<i64>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BillDiscountsItem {
    /// `id`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub id: Option<String>,
    /// `position`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub position: Option<i64>,
    /// `amount`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub amount: Option<f64>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BillPayment {
    /// QR is allowed only when Bill 'currency_code' is 'CHF' or 'EUR’.
    ///
    /// One of: `IBAN`, `MANUAL`, `QR`.
    #[serde(rename = "type", default, deserialize_with = "lenient::text")]
    pub type_: Option<String>,
    /// `bank_account_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub bank_account_id: Option<i64>,
    /// `fee`.
    ///
    /// One of: `BY_SENDER`, `BY_RECEIVER`, `BREAKDOWN`, `NO_FEE`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub fee: Option<String>,
    /// `execution_date`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub execution_date: Option<String>,
    /// Maximum of 5 digits and maximum of 10 decimal digits.
    #[serde(default, deserialize_with = "lenient::number")]
    pub exchange_rate: Option<f64>,
    /// Maximum of 17 digits and maximum of 2 decimal digits.
    #[serde(default, deserialize_with = "lenient::number")]
    pub amount: Option<f64>,
    /// `account_no`.
    ///
    /// Deprecated by bexio.
    #[serde(default, deserialize_with = "lenient::text")]
    pub account_no: Option<String>,
    /// `iban`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub iban: Option<String>,
    /// `name`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub name: Option<String>,
    /// `address`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub address: Option<String>,
    /// `street`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub street: Option<String>,
    /// `house_no`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub house_no: Option<String>,
    /// `postcode`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub postcode: Option<String>,
    /// `city`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub city: Option<String>,
    /// `country_code`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub country_code: Option<String>,
    /// `message`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub message: Option<String>,
    /// `booking_text`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub booking_text: Option<String>,
    /// `salary_payment`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub salary_payment: Option<bool>,
    /// `reference_no`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub reference_no: Option<String>,
    /// `note`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub note: Option<String>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Bill {
    /// `id`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub id: Option<String>,
    /// Unique Bill document number. Automatically generated after Bill creation. Possible to update.
    #[serde(default, deserialize_with = "lenient::text")]
    pub document_no: Option<String>,
    /// `title`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub title: Option<String>,
    /// `status`.
    ///
    /// One of: `DRAFT`, `BOOKED`, `PARTIALLY_CREATED`, `CREATED`, `PARTIALLY_SENT`, `SENT`, `PARTIALLY_DOWNLOADED`, `DOWNLOADED`, `PARTIALLY_PAID`, `PAID`, `PARTIALLY_FAILED`, `FAILED`.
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
    /// `vendor_ref`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub vendor_ref: Option<String>,
    /// Amount left to be paid. Bill amount subtracted by total amount of all Payments created for that Bill.
    #[serde(default, deserialize_with = "lenient::number")]
    pub pending_amount: Option<f64>,
    /// `amount_man`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub amount_man: Option<f64>,
    /// `amount_calc`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub amount_calc: Option<f64>,
    /// `manual_amount`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub manual_amount: Option<bool>,
    /// `contact_partner_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub contact_partner_id: Option<i64>,
    /// `bill_date`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub bill_date: Option<String>,
    /// `due_date`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub due_date: Option<String>,
    /// `currency_code`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub currency_code: Option<String>,
    /// `exchange_rate`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub exchange_rate: Option<f64>,
    /// Base currency code taken from settings.
    #[serde(default, deserialize_with = "lenient::text")]
    pub base_currency_code: Option<String>,
    /// `item_net`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub item_net: Option<bool>,
    /// `split_into_line_items`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub split_into_line_items: Option<bool>,
    /// `purchase_order_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub purchase_order_id: Option<i64>,
    /// `base_currency_amount`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub base_currency_amount: Option<f64>,
    /// Indicates whether Bill 'due_date' has been passed. Not applicable to Bill in status DRAFT or PAID.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub overdue: Option<bool>,
    /// `qr_bill_information`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub qr_bill_information: Option<String>,
    /// Address
    #[serde(default, deserialize_with = "lenient::nested")]
    pub address: Option<BillAddress>,
    /// `line_items`.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub line_items: Option<Vec<BillLineItemsItem>>,
    /// `discounts`.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub discounts: Option<Vec<BillDiscountsItem>>,
    /// `payment`.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub payment: Option<BillPayment>,
    /// `attachment_ids`.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub attachment_ids: Option<Vec<String>>,
    /// `average_exchange_rate_enabled`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub average_exchange_rate_enabled: Option<bool>,
    /// Joined 'firstname_suffix' and 'lastname_company' based on supplier (contact) type (COMPANY or PRIVATE).
    #[serde(default, deserialize_with = "lenient::text")]
    pub vendor: Option<String>,
    /// Net value of the Bill. Calculated based on 'line_items' and 'discounts'.
    #[serde(default, deserialize_with = "lenient::number")]
    pub net: Option<f64>,
    /// Gross value of the Bill. Calculated based on 'line_items' and 'discounts'.
    #[serde(default, deserialize_with = "lenient::number")]
    pub gross: Option<f64>,
    /// List of all 'booking_account_id' set for 'line_items'.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub booking_account_ids: Option<Vec<i64>>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What to ask for. Everything is optional: `Default::default()` asks for bexio's defaults.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ListParams {
    /// Limit the number of results (max is 500)
    pub limit: Option<i64>,
    /// current page
    pub page: Option<i64>,
    /// sorting order
    pub order: Option<String>,
    /// field to sort by
    pub sort: Option<String>,
    /// term for which application will look for (minimum 3 signs, maximum 255 signs)
    pub search_term: Option<String>,
    /// fields for which search will be run (if no 'fields()' is specified than searching will be done for all allowed fields)
    pub fields: Option<Vec<String>>,
    /// filter for Bill 'status' (DRAFTS: (DRAFT), TODO: (BOOKED, PARTIALLY_CREATED, CREATED, PARTIALLY_SENT, SENT, PARTIALLY_DOWNLOADED, DOWNLOADED, PARTIALLY_PAID, PARTIALLY_FAILED, FAILED), PAID: (PAID), OVERDUE: (BOOKED, PARTIALLY_CREATED, CREATED, PARTIALLY_SENT, SENT, PARTIALLY_DOWNLOADED, DOWNLOADED, PARTIALLY_PAID, PARTIALLY_FAILED, FAILED)) and for 'onlyOverdue' (DRAFTS: (FALSE), TODOS: (FALSE),
    ///
    /// One of: `DRAFTS`, `TODO`, `PAID`, `OVERDUE`.
    pub status: Option<String>,
    /// filter for Bill 'bill_date', the earliest accepted date
    pub bill_date_start: Option<String>,
    /// filter for Bill 'bill_date', the latest accepted date
    pub bill_date_end: Option<String>,
    /// filter for Bill 'due_date', the earliest accepted date
    pub due_date_start: Option<String>,
    /// filter for Bill 'due_date', the latest accepted date
    pub due_date_end: Option<String>,
    /// filter for Bill 'vendor_ref', text containing in field
    pub vendor_ref: Option<String>,
    /// filter for Bill 'title', text containing in field
    pub title: Option<String>,
    /// filter for Bill 'currency_code', text containing in field
    pub currency_code: Option<String>,
    /// filter for Bill 'pending_amount', the lowest accepted value
    pub pending_amount_min: Option<f64>,
    /// filter for Bill 'pending_amount', the greatest accepted value
    pub pending_amount_max: Option<f64>,
    /// filter for Bill 'vendor', text containing in fields lastname_company and firstname_suffix
    pub vendor: Option<String>,
    /// filter for Bill 'gross', the lowest accepted value
    pub gross_min: Option<f64>,
    /// filter for Bill 'gross', the greatest accepted value
    pub gross_max: Option<f64>,
    /// filter for Bill 'net', the lowest accepted value
    pub net_min: Option<f64>,
    /// filter for Bill 'net', the greatest accepted value
    pub net_max: Option<f64>,
    /// filter for Bill 'document_no', text containing in field
    pub document_no: Option<String>,
    /// filter for Bill 'supplier_id'
    pub supplier_id: Option<i64>,
    /// indicates whether 'average_exchange_rate_enabled' is enabled, or not
    pub average_exchange_rate_enabled: Option<bool>,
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
        if let Some(value) = &self.search_term {
            query.push(("search_term".to_owned(), value.to_string()));
        }
        for value in self.fields.iter().flatten() {
            query.push(("fields[]".to_owned(), value.clone()));
        }
        if let Some(value) = &self.status {
            query.push(("status".to_owned(), value.to_string()));
        }
        if let Some(value) = &self.bill_date_start {
            query.push(("bill_date_start".to_owned(), value.to_string()));
        }
        if let Some(value) = &self.bill_date_end {
            query.push(("bill_date_end".to_owned(), value.to_string()));
        }
        if let Some(value) = &self.due_date_start {
            query.push(("due_date_start".to_owned(), value.to_string()));
        }
        if let Some(value) = &self.due_date_end {
            query.push(("due_date_end".to_owned(), value.to_string()));
        }
        if let Some(value) = &self.vendor_ref {
            query.push(("vendor_ref".to_owned(), value.to_string()));
        }
        if let Some(value) = &self.title {
            query.push(("title".to_owned(), value.to_string()));
        }
        if let Some(value) = &self.currency_code {
            query.push(("currency_code".to_owned(), value.to_string()));
        }
        if let Some(value) = &self.pending_amount_min {
            query.push(("pending_amount_min".to_owned(), value.to_string()));
        }
        if let Some(value) = &self.pending_amount_max {
            query.push(("pending_amount_max".to_owned(), value.to_string()));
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
        if let Some(value) = &self.document_no {
            query.push(("document_no".to_owned(), value.to_string()));
        }
        if let Some(value) = &self.supplier_id {
            query.push(("supplier_id".to_owned(), value.to_string()));
        }
        if let Some(value) = &self.average_exchange_rate_enabled {
            query.push((
                "average_exchange_rate_enabled".to_owned(),
                value.to_string(),
            ));
        }
        query
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BillListItem {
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
    /// One of: `DRAFT`, `BOOKED`, `PARTIALLY_CREATED`, `CREATED`, `PARTIALLY_SENT`, `SENT`, `PARTIALLY_DOWNLOADED`, `DOWNLOADED`, `PARTIALLY_PAID`, `PAID`, `PARTIALLY_FAILED`, `FAILED`.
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
    /// `vendor_ref`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub vendor_ref: Option<String>,
    /// `pending_amount`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub pending_amount: Option<f64>,
    /// `currency_code`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub currency_code: Option<String>,
    /// Net value of the Bill. Calculated based on 'line_items' and 'discounts'.
    #[serde(default, deserialize_with = "lenient::number")]
    pub net: Option<f64>,
    /// Gross value of the Bill. Calculated based on 'line_items' and 'discounts'.
    #[serde(default, deserialize_with = "lenient::number")]
    pub gross: Option<f64>,
    /// `bill_date`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub bill_date: Option<String>,
    /// `due_date`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub due_date: Option<String>,
    /// Indicates whether Bill 'due_date' has been passed. For Bill in status DRAFT or PAID this is always false.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub overdue: Option<bool>,
    /// List of all 'booking_account_id' set for 'line_items'.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub booking_account_ids: Option<Vec<i64>>,
    /// `attachment_ids`.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub attachment_ids: Option<Vec<String>>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BillListPaging {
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
pub struct BillList {
    /// `data`.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub data: Option<Vec<Bill>>,
    /// `paging`.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub paging: Option<BillListPaging>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// Address
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct BillInputAddress {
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

impl BillInputAddress {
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
pub struct BillInputLineItemsItem {
    /// `position`.
    pub position: i64,
    /// `title`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// `tax_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_id: Option<i64>,
    /// Maximum of 17 digits and maximum of 2 decimal digits.
    pub amount: f64,
    /// `booking_account_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub booking_account_id: Option<i64>,
}

impl BillInputLineItemsItem {
    /// With what bexio requires. Set the rest on the fields.
    pub fn new(position: i64, amount: f64) -> Self {
        Self {
            position,
            amount,
            ..Self::default()
        }
    }
}

/// What to send.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct BillInputDiscountsItem {
    /// `position`.
    pub position: i64,
    /// Maximum of 17 digits and maximum of 2 decimal digits.
    pub amount: f64,
}

impl BillInputDiscountsItem {
    /// With what bexio requires. Set the rest on the fields.
    pub fn new(position: i64, amount: f64) -> Self {
        Self { position, amount }
    }
}

/// What to send.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct BillInputPayment {
    /// QR is allowed only when Bill 'currency_code' is 'CHF' or 'EUR’.
    ///
    /// One of: `IBAN`, `MANUAL`, `QR`.
    #[serde(rename = "type")]
    pub type_: String,
    /// `bank_account_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bank_account_id: Option<i64>,
    /// `fee`.
    ///
    /// One of: `BY_SENDER`, `BY_RECEIVER`, `BREAKDOWN`, `NO_FEE`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fee: Option<String>,
    /// `execution_date`.
    pub execution_date: String,
    /// Maximum of 5 digits and maximum of 10 decimal digits.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exchange_rate: Option<f64>,
    /// Maximum of 17 digits and maximum of 2 decimal digits.
    pub amount: f64,
    /// `account_no`.
    ///
    /// Deprecated by bexio.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_no: Option<String>,
    /// `iban`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub iban: Option<String>,
    /// `name`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// `address`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    /// `street`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub street: Option<String>,
    /// `house_no`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub house_no: Option<String>,
    /// `postcode`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub postcode: Option<String>,
    /// `city`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    /// `country_code`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    /// `message`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// `booking_text`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub booking_text: Option<String>,
    /// `salary_payment`.
    pub salary_payment: bool,
    /// `reference_no`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference_no: Option<String>,
    /// `note`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

impl BillInputPayment {
    /// With what bexio requires. Set the rest on the fields.
    pub fn new(
        type_: impl Into<String>,
        execution_date: impl Into<String>,
        amount: f64,
        salary_payment: bool,
    ) -> Self {
        Self {
            type_: type_.into(),
            execution_date: execution_date.into(),
            amount,
            salary_payment,
            ..Self::default()
        }
    }
}

/// What to send.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct BillInput {
    /// `supplier_id`.
    pub supplier_id: i64,
    /// `vendor_ref`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vendor_ref: Option<String>,
    /// `title`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// `contact_partner_id`.
    pub contact_partner_id: i64,
    /// `bill_date`.
    pub bill_date: String,
    /// `due_date`.
    pub due_date: String,
    /// Required when 'manual_amount' is true. Maximum of 17 digits and maximum of 2 decimal digits.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount_man: Option<f64>,
    /// Required when 'manual_amount' is false. Maximum of 17 digits and maximum of 2 decimal digits.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount_calc: Option<f64>,
    /// indicates whether 'amount_man' or 'amount_calc' is required and considered as bill amount
    pub manual_amount: bool,
    /// `currency_code`.
    pub currency_code: String,
    /// Required when 'currency_code' is different from 'base_currency_code' (taken from settings). Maximum of 5 digits and maximum of 10 decimal digits.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exchange_rate: Option<f64>,
    /// Required when 'currency_code' is different from 'base_currency_code' (taken from settings). Maximum of 17 digits and maximum of 2 decimal digits.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_currency_amount: Option<f64>,
    /// Indicates whether 'amount' in 'line_items' is net or gross.
    pub item_net: bool,
    /// `purchase_order_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purchase_order_id: Option<i64>,
    /// `qr_bill_information`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub qr_bill_information: Option<String>,
    /// `attachment_ids`.
    pub attachment_ids: Vec<String>,
    /// Address
    pub address: BillInputAddress,
    /// `line_items`.
    pub line_items: Vec<BillInputLineItemsItem>,
    /// `discounts`.
    pub discounts: Vec<BillInputDiscountsItem>,
    /// `payment`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment: Option<BillInputPayment>,
}

/// What to send.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct BillUpdateLineItemsItem {
    /// `id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// `position`.
    pub position: i64,
    /// `title`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// `tax_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_id: Option<i64>,
    /// `amount`.
    pub amount: f64,
    /// `booking_account_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub booking_account_id: Option<i64>,
}

impl BillUpdateLineItemsItem {
    /// With what bexio requires. Set the rest on the fields.
    pub fn new(position: i64, amount: f64) -> Self {
        Self {
            position,
            amount,
            ..Self::default()
        }
    }
}

/// What to send.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct BillUpdateDiscountsItem {
    /// `id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// `position`.
    pub position: i64,
    /// `amount`.
    pub amount: f64,
}

impl BillUpdateDiscountsItem {
    /// With what bexio requires. Set the rest on the fields.
    pub fn new(position: i64, amount: f64) -> Self {
        Self {
            position,
            amount,
            ..Self::default()
        }
    }
}

/// When updating Bill in status other than DRAFT, only 'file_id' and 'payment' will be updated (as API is still evolving).
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct BillUpdate {
    /// `document_no`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document_no: Option<String>,
    /// `title`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// `supplier_id`.
    pub supplier_id: i64,
    /// `vendor_ref`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vendor_ref: Option<String>,
    /// Required when 'manual_amount' is true. Maximum of 17 digits and maximum of 2 decimal digits.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount_man: Option<f64>,
    /// Required when 'manual_amount' is false. Maximum of 17 digits and maximum of 2 decimal digits.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount_calc: Option<f64>,
    /// Indicates whether 'amount_man' or 'amount_calc' is required and considered as bill amount
    pub manual_amount: bool,
    /// `contact_partner_id`.
    pub contact_partner_id: i64,
    /// `bill_date`.
    pub bill_date: String,
    /// `due_date`.
    pub due_date: String,
    /// `currency_code`.
    pub currency_code: String,
    /// Required when 'currency_code' is different from 'base_currency_code' (taken from settings). Maximum of 5 digits and maximum of 10 decimal digits.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exchange_rate: Option<f64>,
    /// `item_net`.
    pub item_net: bool,
    /// Indicates whether Bill has multiple items (true) or single item (false). By items it means 'line_items' and 'discounts'.
    pub split_into_line_items: bool,
    /// Maximum of 17 digits and maximum of 2 decimal digits.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_currency_amount: Option<f64>,
    /// `attachment_ids`.
    pub attachment_ids: Vec<String>,
    /// Address
    pub address: BillInputAddress,
    /// Each of Line Item's 'id' must be unique (no duplicates) and already existing on the Bill or it should be null for creating new Line Item. When 'split_into_line_items' is false then there must be only 1 Line Item.
    pub line_items: Vec<BillUpdateLineItemsItem>,
    /// Each of Discount's 'id' must be unique (no duplicates) and already existing on the Bill or it should be null for creating new Discount. When 'split_into_line_items' is false then there must 0 Discounts.
    pub discounts: Vec<BillUpdateDiscountsItem>,
    /// `payment`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment: Option<BillInputPayment>,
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
pub struct BookingStatusLineItemsItem {
    /// `id`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub id: Option<String>,
    /// `position`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub position: Option<i64>,
    /// `title`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub title: Option<String>,
    /// `tax_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub tax_id: Option<i64>,
    /// Calculated based on 'amount' and 'tax_id'.
    #[serde(default, deserialize_with = "lenient::number")]
    pub tax_calc: Option<f64>,
    /// `amount`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub amount: Option<f64>,
    /// `booking_account_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub booking_account_id: Option<i64>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BookingStatusDiscountsItem {
    /// `id`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub id: Option<String>,
    /// `position`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub position: Option<i64>,
    /// `amount`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub amount: Option<f64>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BookingStatusPayment {
    /// QR is allowed only when Bill 'currency_code' is 'CHF' or 'EUR’.
    ///
    /// One of: `IBAN`, `MANUAL`, `QR`.
    #[serde(rename = "type", default, deserialize_with = "lenient::text")]
    pub type_: Option<String>,
    /// `bank_account_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub bank_account_id: Option<i64>,
    /// `fee`.
    ///
    /// One of: `BY_SENDER`, `BY_RECEIVER`, `BREAKDOWN`, `NO_FEE`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub fee: Option<String>,
    /// `execution_date`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub execution_date: Option<String>,
    /// Maximum of 5 digits and maximum of 10 decimal digits.
    #[serde(default, deserialize_with = "lenient::number")]
    pub exchange_rate: Option<f64>,
    /// Maximum of 17 digits and maximum of 2 decimal digits.
    #[serde(default, deserialize_with = "lenient::number")]
    pub amount: Option<f64>,
    /// `account_no`.
    ///
    /// Deprecated by bexio.
    #[serde(default, deserialize_with = "lenient::text")]
    pub account_no: Option<String>,
    /// `iban`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub iban: Option<String>,
    /// `name`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub name: Option<String>,
    /// `address`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub address: Option<String>,
    /// `street`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub street: Option<String>,
    /// `house_no`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub house_no: Option<String>,
    /// `postcode`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub postcode: Option<String>,
    /// `city`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub city: Option<String>,
    /// `country_code`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub country_code: Option<String>,
    /// `message`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub message: Option<String>,
    /// `booking_text`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub booking_text: Option<String>,
    /// `salary_payment`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub salary_payment: Option<bool>,
    /// `reference_no`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub reference_no: Option<String>,
    /// `note`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub note: Option<String>,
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
    /// Unique Bill document number. Automatically generated after Bill creation. Possible to update.
    #[serde(default, deserialize_with = "lenient::text")]
    pub document_no: Option<String>,
    /// `title`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub title: Option<String>,
    /// `status`.
    ///
    /// One of: `DRAFT`, `BOOKED`, `PARTIALLY_CREATED`, `CREATED`, `PARTIALLY_SENT`, `SENT`, `PARTIALLY_DOWNLOADED`, `DOWNLOADED`, `PARTIALLY_PAID`, `PAID`, `PARTIALLY_FAILED`, `FAILED`.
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
    /// `vendor_ref`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub vendor_ref: Option<String>,
    /// Amount left to be paid. Bill amount subtracted by total amount of all Payments created for that Bill.
    #[serde(default, deserialize_with = "lenient::number")]
    pub pending_amount: Option<f64>,
    /// `amount_man`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub amount_man: Option<f64>,
    /// `amount_calc`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub amount_calc: Option<f64>,
    /// `manual_amount`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub manual_amount: Option<bool>,
    /// `contact_partner_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub contact_partner_id: Option<i64>,
    /// `bill_date`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub bill_date: Option<String>,
    /// `due_date`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub due_date: Option<String>,
    /// `currency_code`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub currency_code: Option<String>,
    /// `exchange_rate`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub exchange_rate: Option<f64>,
    /// Base currency code taken from settings.
    #[serde(default, deserialize_with = "lenient::text")]
    pub base_currency_code: Option<String>,
    /// `item_net`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub item_net: Option<bool>,
    /// `split_into_line_items`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub split_into_line_items: Option<bool>,
    /// `purchase_order_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub purchase_order_id: Option<i64>,
    /// `base_currency_amount`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub base_currency_amount: Option<f64>,
    /// Indicates whether Bill 'due_date' has been passed. Not applicable to Bill in status DRAFT or PAID.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub overdue: Option<bool>,
    /// `qr_bill_information`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub qr_bill_information: Option<String>,
    /// Address
    #[serde(default, deserialize_with = "lenient::nested")]
    pub address: Option<BookingStatusAddress>,
    /// `line_items`.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub line_items: Option<Vec<BookingStatusLineItemsItem>>,
    /// `discounts`.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub discounts: Option<Vec<BookingStatusDiscountsItem>>,
    /// `payment`.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub payment: Option<BookingStatusPayment>,
    /// `attachment_ids`.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub attachment_ids: Option<Vec<String>>,
    /// `average_exchange_rate_enabled`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub average_exchange_rate_enabled: Option<bool>,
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
pub struct RunActionAnswerLineItemsItem {
    /// `id`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub id: Option<String>,
    /// `position`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub position: Option<i64>,
    /// `title`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub title: Option<String>,
    /// `tax_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub tax_id: Option<i64>,
    /// Calculated based on 'amount' and 'tax_id'.
    #[serde(default, deserialize_with = "lenient::number")]
    pub tax_calc: Option<f64>,
    /// `amount`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub amount: Option<f64>,
    /// `booking_account_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub booking_account_id: Option<i64>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RunActionAnswerDiscountsItem {
    /// `id`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub id: Option<String>,
    /// `position`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub position: Option<i64>,
    /// `amount`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub amount: Option<f64>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RunActionAnswerPayment {
    /// QR is allowed only when Bill 'currency_code' is 'CHF' or 'EUR’.
    ///
    /// One of: `IBAN`, `MANUAL`, `QR`.
    #[serde(rename = "type", default, deserialize_with = "lenient::text")]
    pub type_: Option<String>,
    /// `bank_account_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub bank_account_id: Option<i64>,
    /// `fee`.
    ///
    /// One of: `BY_SENDER`, `BY_RECEIVER`, `BREAKDOWN`, `NO_FEE`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub fee: Option<String>,
    /// `execution_date`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub execution_date: Option<String>,
    /// Maximum of 5 digits and maximum of 10 decimal digits.
    #[serde(default, deserialize_with = "lenient::number")]
    pub exchange_rate: Option<f64>,
    /// Maximum of 17 digits and maximum of 2 decimal digits.
    #[serde(default, deserialize_with = "lenient::number")]
    pub amount: Option<f64>,
    /// `account_no`.
    ///
    /// Deprecated by bexio.
    #[serde(default, deserialize_with = "lenient::text")]
    pub account_no: Option<String>,
    /// `iban`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub iban: Option<String>,
    /// `name`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub name: Option<String>,
    /// `address`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub address: Option<String>,
    /// `street`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub street: Option<String>,
    /// `house_no`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub house_no: Option<String>,
    /// `postcode`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub postcode: Option<String>,
    /// `city`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub city: Option<String>,
    /// `country_code`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub country_code: Option<String>,
    /// `message`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub message: Option<String>,
    /// `booking_text`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub booking_text: Option<String>,
    /// `salary_payment`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub salary_payment: Option<bool>,
    /// `reference_no`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub reference_no: Option<String>,
    /// `note`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub note: Option<String>,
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
    /// Unique Bill document number. Automatically generated after Bill creation. Possible to update.
    #[serde(default, deserialize_with = "lenient::text")]
    pub document_no: Option<String>,
    /// `title`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub title: Option<String>,
    /// `status`.
    ///
    /// One of: `DRAFT`, `BOOKED`, `PARTIALLY_CREATED`, `CREATED`, `PARTIALLY_SENT`, `SENT`, `PARTIALLY_DOWNLOADED`, `DOWNLOADED`, `PARTIALLY_PAID`, `PAID`, `PARTIALLY_FAILED`, `FAILED`.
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
    /// `vendor_ref`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub vendor_ref: Option<String>,
    /// Amount left to be paid. Bill amount subtracted by total amount of all Payments created for that Bill.
    #[serde(default, deserialize_with = "lenient::number")]
    pub pending_amount: Option<f64>,
    /// `amount_man`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub amount_man: Option<f64>,
    /// `amount_calc`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub amount_calc: Option<f64>,
    /// `manual_amount`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub manual_amount: Option<bool>,
    /// `contact_partner_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub contact_partner_id: Option<i64>,
    /// `bill_date`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub bill_date: Option<String>,
    /// `due_date`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub due_date: Option<String>,
    /// `currency_code`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub currency_code: Option<String>,
    /// `exchange_rate`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub exchange_rate: Option<f64>,
    /// Base currency code taken from settings.
    #[serde(default, deserialize_with = "lenient::text")]
    pub base_currency_code: Option<String>,
    /// `item_net`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub item_net: Option<bool>,
    /// `split_into_line_items`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub split_into_line_items: Option<bool>,
    /// `purchase_order_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub purchase_order_id: Option<i64>,
    /// `base_currency_amount`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub base_currency_amount: Option<f64>,
    /// Indicates whether Bill 'due_date' has been passed. Not applicable to Bill in status DRAFT or PAID.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub overdue: Option<bool>,
    /// `qr_bill_information`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub qr_bill_information: Option<String>,
    /// Address
    #[serde(default, deserialize_with = "lenient::nested")]
    pub address: Option<RunActionAnswerAddress>,
    /// `line_items`.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub line_items: Option<Vec<RunActionAnswerLineItemsItem>>,
    /// `discounts`.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub discounts: Option<Vec<RunActionAnswerDiscountsItem>>,
    /// `payment`.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub payment: Option<RunActionAnswerPayment>,
    /// `attachment_ids`.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub attachment_ids: Option<Vec<String>>,
    /// `average_exchange_rate_enabled`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub average_exchange_rate_enabled: Option<bool>,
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
    /// Indicates wheter document number is unique among Bills in status other than DRAFT.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub valid: Option<bool>,
    /// Unique Bill document number available to use. When valid is 'true' then this value is null.
    #[serde(default, deserialize_with = "lenient::text")]
    pub next_available_no: Option<String>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}
