//! Payments.
//!
//! Written by `tools/generate.py` from bexio's API description. Don't edit it by hand.

#![allow(clippy::too_many_arguments, unused_imports)]

use crate::client::{Payload, json_payload, segment};
use crate::{Bexio, Result, Success, lenient};
use laravel::http::Method;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The operations on payments. Get it with [`Bexio::payments`].
#[derive(Debug, Clone)]
pub struct Payments {
    pub(crate) bexio: Bexio,
}

impl Payments {
    /// Fetch a list of all payments
    ///
    /// This action returns list of all payments
    ///
    /// `GET /4.0/banking/payments`
    ///
    /// Scopes: `bank_payment_show`.
    pub async fn list(&self, params: &ListParams) -> Result<Payment> {
        let path = "/4.0/banking/payments".to_owned();
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Create a payment
    ///
    /// This action creates a new payment
    ///
    /// `POST /4.0/banking/payments`
    ///
    /// Scopes: `bank_payment_edit`.
    pub async fn create(&self, body: &PaymentInput) -> Result<Payment> {
        let path = "/4.0/banking/payments".to_owned();
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Get a payment
    ///
    /// This action returns single payment
    ///
    /// `GET /4.0/banking/payments/{payment_id}`
    ///
    /// Scopes: `bank_payment_show`.
    pub async fn show(&self, payment_id: &str) -> Result<Payment> {
        let path = format!(
            "/4.0/banking/payments/{payment_id}",
            payment_id = segment(payment_id)
        );
        self.bexio
            .json(Method::GET, &path, &[], Payload::None)
            .await
    }

    /// Update a payment
    ///
    /// This action updates a payment
    ///
    /// `PUT /4.0/banking/payments/{payment_id}`
    ///
    /// Scopes: `bank_payment_edit`.
    pub async fn update(&self, payment_id: &str, body: &Value) -> Result<Payment> {
        let path = format!(
            "/4.0/banking/payments/{payment_id}",
            payment_id = segment(payment_id)
        );
        self.bexio
            .json(Method::PUT, &path, &[], json_payload(body)?)
            .await
    }

    /// Delete a payment
    ///
    /// This action permanently deletes an existing payment. It cannot be undone.
    ///
    /// `DELETE /4.0/banking/payments/{payment_id}`
    ///
    /// Scopes: `bank_payment_edit`.
    pub async fn delete(&self, payment_id: &str) -> Result<Success> {
        let path = format!(
            "/4.0/banking/payments/{payment_id}",
            payment_id = segment(payment_id)
        );
        self.bexio
            .json(Method::DELETE, &path, &[], Payload::None)
            .await
    }

    /// Cancel a payment
    ///
    /// This action cancels an existing payment. Please note that a payment can only be cancelled when the status is "downloaded", "transferred" or "error".
    ///
    /// `POST /4.0/banking/payments/{payment_id}/cancel`
    ///
    /// Scopes: `bank_payment_edit`.
    pub async fn cancel(&self, payment_id: &str) -> Result<CancelAnswer> {
        let path = format!(
            "/4.0/banking/payments/{payment_id}/cancel",
            payment_id = segment(payment_id)
        );
        self.bexio
            .json(Method::POST, &path, &[], Payload::None)
            .await
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PaymentSender {
    /// `id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// `uuid`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub uuid: Option<String>,
    /// `iban`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub iban: Option<String>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PaymentRecipientAddress {
    /// `street_name`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub street_name: Option<String>,
    /// `house_number`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub house_number: Option<String>,
    /// `zip`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub zip: Option<String>,
    /// `city`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub city: Option<String>,
    /// Country code according to ISO 3166-1 alpha-2
    #[serde(default, deserialize_with = "lenient::text")]
    pub country_code: Option<String>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PaymentRecipient {
    /// The name of the owner of the bank account which can be an individual or a legal entity
    #[serde(default, deserialize_with = "lenient::text")]
    pub name: Option<String>,
    /// IBAN according to ISO 13616
    #[serde(default, deserialize_with = "lenient::text")]
    pub iban: Option<String>,
    /// `address`.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub address: Option<PaymentRecipientAddress>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PaymentPurchaseReference {
    /// `bill_id`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub bill_id: Option<String>,
    /// `bill_payment_id`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub bill_payment_id: Option<String>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Payment {
    /// `id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// `uuid`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub uuid: Option<String>,
    /// `sender`.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub sender: Option<PaymentSender>,
    /// `recipient`.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub recipient: Option<PaymentRecipient>,
    /// The amount (decimal number) to send in the chosen currency. The amount may be exchanged by the bank if a currency is different from the currency of an account
    #[serde(default, deserialize_with = "lenient::number")]
    pub amount: Option<f64>,
    /// Currency in which send a payment, according to ISO 4217
    #[serde(default, deserialize_with = "lenient::text")]
    pub currency: Option<String>,
    /// Date according to ISO 8601. Execution date of a payment (when the payment should be carried out by the bank), should be at least the next working day
    #[serde(default, deserialize_with = "lenient::text")]
    pub execution_date: Option<String>,
    /// For payments to other countries or with different currencies
    ///
    /// One of: `fee_paid_by_payer`, `fee_paid_by_payee`, `fee_split`, `no_fee`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub allowance: Option<String>,
    /// If it is a salary payment
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub is_salary: Option<bool>,
    /// `instruction_id`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub instruction_id: Option<String>,
    /// `purchase_reference`.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub purchase_reference: Option<PaymentPurchaseReference>,
    /// The document number of the purchase bill. This will be empty if there is no purchase bill.
    #[serde(default, deserialize_with = "lenient::text")]
    pub document_no: Option<String>,
    /// QR IBAN or SCOR reference number (required for QR Invoice Payment), SCOR starts with 'RF' string, otherwise it is QR IBAN
    #[serde(default, deserialize_with = "lenient::text")]
    pub qr_reference_number: Option<String>,
    /// Additional information for QR Invoice payment
    #[serde(default, deserialize_with = "lenient::text")]
    pub additional_information: Option<String>,
    /// Status of the payment.
    ///
    /// One of: `open`, `transmitted`, `downloaded`, `paid`, `failed`, `cancelled`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub status: Option<String>,
    /// Type of the payment. Each payment requires different fields
    ///
    /// One of: `iban`, `qr`.
    #[serde(rename = "type", default, deserialize_with = "lenient::text")]
    pub type_: Option<String>,
    /// Due date for the purchase payment
    #[serde(default, deserialize_with = "lenient::text")]
    pub due_date: Option<String>,
    /// `created_at`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub created_at: Option<String>,
    /// If set to true, editing will be restricted to the api client id which created the payment
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub is_editing_restricted: Option<bool>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What to ask for. Everything is optional: `Default::default()` asks for bexio's defaults.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ListParams {
    /// Filters can be used in range '_', separated by ';', example multiple filter - 'filter-by=amount:11.16_16.11;execution_date:2025-11-16_2025-12-16'
    pub filter_by: Option<String>,
    /// Skip over a number of elements by specifying an offset value for the query
    pub page: Option<i64>,
    /// Limit the number of results (max is 2000)
    pub per_page: Option<i64>,
}

impl ListParams {
    fn to_query(&self) -> Vec<(String, String)> {
        let mut query = Vec::new();
        if let Some(value) = &self.filter_by {
            query.push(("filter-by".to_owned(), value.to_string()));
        }
        if let Some(value) = &self.page {
            query.push(("page".to_owned(), value.to_string()));
        }
        if let Some(value) = &self.per_page {
            query.push(("per-page".to_owned(), value.to_string()));
        }
        query
    }
}

/// What to send.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct PaymentInputRecipientAddress {
    /// `street_name`.
    pub street_name: String,
    /// `house_number`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub house_number: Option<String>,
    /// `zip`.
    pub zip: String,
    /// `city`.
    pub city: String,
    /// Country code according to ISO 3166-1 alpha-2
    pub country_code: String,
}

impl PaymentInputRecipientAddress {
    /// With what bexio requires. Set the rest on the fields.
    pub fn new(
        street_name: impl Into<String>,
        zip: impl Into<String>,
        city: impl Into<String>,
        country_code: impl Into<String>,
    ) -> Self {
        Self {
            street_name: street_name.into(),
            zip: zip.into(),
            city: city.into(),
            country_code: country_code.into(),
            ..Self::default()
        }
    }
}

/// What to send.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct PaymentInputRecipient {
    /// The name of the owner of the bank account which can be an individual or a legal entity
    pub name: String,
    /// IBAN according to ISO 13616
    pub iban: String,
    /// `address`.
    pub address: PaymentInputRecipientAddress,
}

impl PaymentInputRecipient {
    /// With what bexio requires. Set the rest on the fields.
    pub fn new(
        name: impl Into<String>,
        iban: impl Into<String>,
        address: PaymentInputRecipientAddress,
    ) -> Self {
        Self {
            name: name.into(),
            iban: iban.into(),
            address,
        }
    }
}

/// What to send.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct PaymentInputPurchaseReference {
    /// `bill_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bill_id: Option<String>,
    /// `bill_payment_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bill_payment_id: Option<String>,
}

/// What to send.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct PaymentInput {
    /// `account_id`.
    pub account_id: String,
    /// For payments to other countries or with different currencies
    ///
    /// One of: `fee_paid_by_payer`, `fee_paid_by_payee`, `fee_split`, `no_fee`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowance: Option<String>,
    /// The amount (decimal number) to send in the chosen currency. The amount may be exchanged by the bank if a currency is different from the currency of an account
    pub amount: f64,
    /// Currency in which send a payment, according to ISO 4217
    pub currency: String,
    /// Date according to ISO 8601. Execution date of a payment (when the payment should be carried out by the bank), should be at least the next working day
    pub execution_date: String,
    /// If it is a salary payment and is only valid with IBAN type
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_salary: Option<bool>,
    /// `recipient`.
    pub recipient: PaymentInputRecipient,
    /// Type of the payment. Each payment requires different fields
    ///
    /// One of: `iban`, `qr`.
    #[serde(rename = "type")]
    pub type_: String,
    /// A QR reference number or creditor reference number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub qr_reference_number: Option<String>,
    /// Additional information on the payment slip
    #[serde(skip_serializing_if = "Option::is_none")]
    pub additional_information: Option<String>,
    /// `purchase_reference`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purchase_reference: Option<PaymentInputPurchaseReference>,
    /// If set to true, editing will be restricted to the api client id which created the payment
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_editing_restricted: Option<bool>,
    /// Multiline description of the payment
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

impl PaymentInput {
    /// With what bexio requires. Set the rest on the fields.
    pub fn new(
        account_id: impl Into<String>,
        amount: f64,
        currency: impl Into<String>,
        execution_date: impl Into<String>,
        recipient: PaymentInputRecipient,
        type_: impl Into<String>,
    ) -> Self {
        Self {
            account_id: account_id.into(),
            amount,
            currency: currency.into(),
            execution_date: execution_date.into(),
            recipient,
            type_: type_.into(),
            ..Self::default()
        }
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CancelAnswerSender {
    /// `id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// `uuid`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub uuid: Option<String>,
    /// `iban`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub iban: Option<String>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CancelAnswerRecipientAddress {
    /// `street_name`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub street_name: Option<String>,
    /// `house_number`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub house_number: Option<String>,
    /// `zip`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub zip: Option<String>,
    /// `city`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub city: Option<String>,
    /// Country code according to ISO 3166-1 alpha-2
    #[serde(default, deserialize_with = "lenient::text")]
    pub country_code: Option<String>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CancelAnswerRecipient {
    /// The name of the owner of the bank account which can be an individual or a legal entity
    #[serde(default, deserialize_with = "lenient::text")]
    pub name: Option<String>,
    /// IBAN according to ISO 13616
    #[serde(default, deserialize_with = "lenient::text")]
    pub iban: Option<String>,
    /// `address`.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub address: Option<CancelAnswerRecipientAddress>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CancelAnswerPurchaseReference {
    /// `bill_id`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub bill_id: Option<String>,
    /// `bill_payment_id`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub bill_payment_id: Option<String>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CancelAnswer {
    /// `id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// `uuid`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub uuid: Option<String>,
    /// `sender`.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub sender: Option<CancelAnswerSender>,
    /// `recipient`.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub recipient: Option<CancelAnswerRecipient>,
    /// The amount (decimal number) to send in the chosen currency. The amount may be exchanged by the bank if a currency is different from the currency of an account
    #[serde(default, deserialize_with = "lenient::number")]
    pub amount: Option<f64>,
    /// Currency in which send a payment, according to ISO 4217
    #[serde(default, deserialize_with = "lenient::text")]
    pub currency: Option<String>,
    /// Date according to ISO 8601. Execution date of a payment (when the payment should be carried out by the bank), should be at least the next working day
    #[serde(default, deserialize_with = "lenient::text")]
    pub execution_date: Option<String>,
    /// For payments to other countries or with different currencies
    ///
    /// One of: `fee_paid_by_payer`, `fee_paid_by_payee`, `fee_split`, `no_fee`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub allowance: Option<String>,
    /// If it is a salary payment
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub is_salary: Option<bool>,
    /// `instruction_id`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub instruction_id: Option<String>,
    /// `purchase_reference`.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub purchase_reference: Option<CancelAnswerPurchaseReference>,
    /// The document number of the purchase bill. This will be empty if there is no purchase bill.
    #[serde(default, deserialize_with = "lenient::text")]
    pub document_no: Option<String>,
    /// QR IBAN or SCOR reference number (required for QR Invoice Payment), SCOR starts with 'RF' string, otherwise it is QR IBAN
    #[serde(default, deserialize_with = "lenient::text")]
    pub qr_reference_number: Option<String>,
    /// Additional information for QR Invoice payment
    #[serde(default, deserialize_with = "lenient::text")]
    pub additional_information: Option<String>,
    /// Status of the payment.
    ///
    /// One of: `open`, `transmitted`, `downloaded`, `paid`, `failed`, `cancelled`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub status: Option<String>,
    /// Type of the payment. Each payment requires different fields
    ///
    /// One of: `iban`, `qr`.
    #[serde(rename = "type", default, deserialize_with = "lenient::text")]
    pub type_: Option<String>,
    /// Due date for the purchase payment
    #[serde(default, deserialize_with = "lenient::text")]
    pub due_date: Option<String>,
    /// `created_at`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub created_at: Option<String>,
    /// If set to true, editing will be restricted to the api client id which created the payment
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub is_editing_restricted: Option<bool>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}
