//! Outgoing Payment.
//!
//! Written by `tools/generate.py` from bexio's API description. Don't edit it by hand.

#![allow(clippy::too_many_arguments, unused_imports)]

use crate::client::{Payload, json_payload, segment};
use crate::{Bexio, Result, lenient};
use laravel::http::Method;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The operations on outgoing payment. Get it with [`Bexio::outgoing_payment`].
#[derive(Debug, Clone)]
pub struct OutgoingPaymentApi {
    pub(crate) bexio: Bexio,
}

impl OutgoingPaymentApi {
    /// Retrieve Outgoing Payments
    ///
    /// `GET /4.0/purchase/outgoing-payments`
    ///
    /// Scopes: `contact_show`, `openid`.
    pub async fn list(&self, params: &ListParams) -> Result<OutgoingPayment> {
        let path = "/4.0/purchase/outgoing-payments".to_owned();
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Create new Outgoing Payment
    ///
    /// Endpoint for creating Outgoing Payment
    ///
    /// `POST /4.0/purchase/outgoing-payments`
    ///
    /// Scopes: `contact_show`, `openid`.
    pub async fn create(&self, body: &OutgoingPaymentInput) -> Result<OutgoingPayment> {
        let path = "/4.0/purchase/outgoing-payments".to_owned();
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Edit Outgoing Payment
    ///
    /// Endpoint for editing Outgoing Payment
    ///
    /// `PUT /4.0/purchase/outgoing-payments`
    ///
    /// Scopes: `bank_payment_edit`, `contact_show`, `openid`.
    pub async fn update(&self, body: &OutgoingPaymentUpdate) -> Result<OutgoingPayment> {
        let path = "/4.0/purchase/outgoing-payments".to_owned();
        self.bexio
            .json(Method::PUT, &path, &[], json_payload(body)?)
            .await
    }

    /// Get Outgoing Payment
    ///
    /// Endpoint for retrieving Outgoing Payment by id
    ///
    /// `GET /4.0/purchase/outgoing-payments/{id}`
    ///
    /// Scopes: `contact_show`, `openid`.
    pub async fn show(&self, id: &str) -> Result<OutgoingPayment> {
        let path = format!("/4.0/purchase/outgoing-payments/{id}", id = segment(id));
        self.bexio
            .json(Method::GET, &path, &[], Payload::None)
            .await
    }

    /// Delete Outgoing Payment
    ///
    /// Payment cannot be removed when it is RECONCILED (transaction_id is not null). Payment cannot be removed when it's Business Year is Closed or Locked.
    ///
    /// `DELETE /4.0/purchase/outgoing-payments/{id}`
    ///
    /// Scopes: `contact_show`, `kb_bill_show`, `openid`.
    pub async fn delete(&self, id: &str) -> Result<()> {
        let path = format!("/4.0/purchase/outgoing-payments/{id}", id = segment(id));
        self.bexio
            .json::<serde_json::Value>(Method::DELETE, &path, &[], Payload::None)
            .await?;
        Ok(())
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct OutgoingPayment {
    /// `id`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub id: Option<String>,
    /// `status`.
    ///
    /// One of: `PENDING`, `TRANSFERRED`, `DOWNLOADED`, `ERROR`, `PAID`, `DISCOUNTED`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub status: Option<String>,
    /// `created_at`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub created_at: Option<String>,
    /// `bill_id`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub bill_id: Option<String>,
    /// RECONCILED payment cannot be created via this API.
    ///
    /// One of: `IBAN`, `MANUAL`, `CASH_DISCOUNT`, `RECONCILED`, `QR`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub payment_type: Option<String>,
    /// `execution_date`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub execution_date: Option<String>,
    /// `amount`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub amount: Option<f64>,
    /// `currency_code`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub currency_code: Option<String>,
    /// `exchange_rate`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub exchange_rate: Option<f64>,
    /// `note`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub note: Option<String>,
    /// `sender_bank_account_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub sender_bank_account_id: Option<i64>,
    /// `sender_iban`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub sender_iban: Option<String>,
    /// `sender_name`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub sender_name: Option<String>,
    /// `sender_street`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub sender_street: Option<String>,
    /// `sender_house_no`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub sender_house_no: Option<String>,
    /// `sender_city`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub sender_city: Option<String>,
    /// `sender_postcode`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub sender_postcode: Option<String>,
    /// `sender_country_code`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub sender_country_code: Option<String>,
    /// `sender_bc_no`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub sender_bc_no: Option<String>,
    /// `sender_bank_no`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub sender_bank_no: Option<String>,
    /// `sender_bank_name`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub sender_bank_name: Option<String>,
    /// `receiver_account_no`.
    ///
    /// Deprecated by bexio.
    #[serde(default, deserialize_with = "lenient::text")]
    pub receiver_account_no: Option<String>,
    /// `receiver_iban`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub receiver_iban: Option<String>,
    /// `receiver_name`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub receiver_name: Option<String>,
    /// `receiver_street`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub receiver_street: Option<String>,
    /// `receiver_house_no`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub receiver_house_no: Option<String>,
    /// `receiver_city`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub receiver_city: Option<String>,
    /// `receiver_postcode`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub receiver_postcode: Option<String>,
    /// `receiver_country_code`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub receiver_country_code: Option<String>,
    /// `receiver_bc_no`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub receiver_bc_no: Option<String>,
    /// `receiver_bank_no`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub receiver_bank_no: Option<String>,
    /// `receiver_bank_name`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub receiver_bank_name: Option<String>,
    /// `fee_type`.
    ///
    /// One of: `BY_SENDER`, `BY_RECEIVER`, `BREAKDOWN`, `NO_FEE`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub fee_type: Option<String>,
    /// `is_salary_payment`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub is_salary_payment: Option<bool>,
    /// `reference_no`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub reference_no: Option<String>,
    /// `message`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub message: Option<String>,
    /// `booking_text`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub booking_text: Option<String>,
    /// Stores reference to Banking Payment Order. Applicable only for IBAN and QR.
    #[serde(default, deserialize_with = "lenient::text")]
    pub banking_payment_id: Option<String>,
    /// Stores reference to KbClientAccountEntry after Payment being reconciled. Applicable only for IBAN and QR.
    #[serde(default, deserialize_with = "lenient::text")]
    pub banking_payment_entry_id: Option<String>,
    /// When Payment is RECONCILED then 'transaction_id' stores reconciled Transaction id.
    #[serde(default, deserialize_with = "lenient::text")]
    pub transaction_id: Option<String>,
    /// `data`.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub data: Option<OutgoingPaymentData>,
    /// `paging`.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub paging: Option<OutgoingPaymentPaging>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What to ask for. Everything is optional: `Default::default()` asks for bexio's defaults.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ListParams {
    /// id of Bill for which Outgoing Payments were created
    pub bill_id: Option<String>,
    /// results per page
    pub limit: Option<i64>,
    /// current page
    pub page: Option<i64>,
    /// sorting order
    ///
    /// One of: `asc`, `desc`.
    pub order: Option<String>,
    /// field to sort by
    pub sort: Option<String>,
}

impl ListParams {
    fn to_query(&self) -> Vec<(String, String)> {
        let mut query = Vec::new();
        if let Some(value) = &self.bill_id {
            query.push(("bill_id".to_owned(), value.to_string()));
        }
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
        query
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct OutgoingPaymentData {
    /// `id`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub id: Option<String>,
    /// `bill_id`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub bill_id: Option<String>,
    /// `payment_type`.
    ///
    /// One of: `IBAN`, `MANUAL`, `CASH_DISCOUNT`, `RECONCILED`, `QR`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub payment_type: Option<String>,
    /// `status`.
    ///
    /// One of: `PENDING`, `TRANSFERRED`, `DOWNLOADED`, `ERROR`, `PAID`, `DISCOUNTED`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub status: Option<String>,
    /// `execution_date`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub execution_date: Option<String>,
    /// `amount`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub amount: Option<f64>,
    /// `sender_bank_account_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub sender_bank_account_id: Option<i64>,
    /// `receiver_account_no`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub receiver_account_no: Option<String>,
    /// `receiver_iban`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub receiver_iban: Option<String>,
    /// Stores reference to Banking Payment Order. Applicable only for IBAN and QR.
    #[serde(default, deserialize_with = "lenient::text")]
    pub banking_payment_id: Option<String>,
    /// When Payment is RECONCILED then 'transaction_id' stores reconciled Transaction id.
    #[serde(default, deserialize_with = "lenient::text")]
    pub transaction_id: Option<String>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct OutgoingPaymentPaging {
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

/// What to send.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct OutgoingPaymentInput {
    /// Payment can be created only for Bill that is not in status DRAFT.
    pub bill_id: String,
    /// Bill's amount cannot be covered only by CASH_DISCOUNT payments.
    ///
    /// One of: `IBAN`, `MANUAL`, `CASH_DISCOUNT`, `QR`.
    pub payment_type: String,
    /// Must be after or equal to Bill's 'bill_date'. Cannot be in CLOSED or LOCKED Business Year. Must be in existing Business Year. For IBAN and QR must be in present or future and cannot be on the weekend.
    pub execution_date: String,
    /// Must be less or equal to Bill's 'pending_amount'. Maximum of 17 digits and maximum of 2 decimal digits.
    pub amount: f64,
    /// Must be equal to Bill's 'currency_code'. Only 'CHF' and 'EUR' is allowed for QR.
    pub currency_code: String,
    /// Maximum of 5 digits and maximum of 10 decimal digits.
    pub exchange_rate: f64,
    /// Not allowed for IBAN, QR.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// Required for IBAN, MANUAL, QR. Not allowed for CASH_DISCOUNT. For (IBAN, QR) it must be Bank Account with type 'bank'. For MANUAL it could be Bank Account with type 'bank' or 'cash'.
    pub sender_bank_account_id: i64,
    /// Required for IBAN, QR. Not allowed for CASH_DISCOUNT.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sender_iban: Option<String>,
    /// Required for IBAN, QR. Not allowed for CASH_DISCOUNT.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sender_name: Option<String>,
    /// Required for IBAN, QR. Not allowed for CASH_DISCOUNT.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sender_street: Option<String>,
    /// Not allowed for CASH_DISCOUNT.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sender_house_no: Option<String>,
    /// Required for IBAN, QR. Not allowed for CASH_DISCOUNT.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sender_city: Option<String>,
    /// Required for IBAN, QR. Not allowed for CASH_DISCOUNT.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sender_postcode: Option<String>,
    /// Not allowed for CASH_DISCOUNT.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sender_country_code: Option<String>,
    /// Not allowed for CASH_DISCOUNT.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sender_bc_no: Option<String>,
    /// Not allowed for CASH_DISCOUNT.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sender_bank_no: Option<String>,
    /// Not allowed for CASH_DISCOUNT.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sender_bank_name: Option<String>,
    /// Not allowed for IBAN, QR, MANUAL, CASH_DISCOUNT.
    ///
    /// Deprecated by bexio.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub receiver_account_no: Option<String>,
    /// Required for IBAN, QR. Not allowed for MANUAL, CASH_DISCOUNT. Must be valid Iban for IBAN Payment or must be valid QR Iban for QR Payment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub receiver_iban: Option<String>,
    /// Required for IBAN, QR. Not allowed for MANUAL, CASH_DISCOUNT.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub receiver_name: Option<String>,
    /// Required for IBAN, QR. Not allowed for MANUAL, CASH_DISCOUNT.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub receiver_street: Option<String>,
    /// Required for IBAN, QR. Not allowed for MANUAL, CASH_DISCOUNT.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub receiver_house_no: Option<String>,
    /// Required for IBAN, QR. Not allowed for MANUAL, CASH_DISCOUNT.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub receiver_city: Option<String>,
    /// Required for IBAN, QR. Not allowed for MANUAL, CASH_DISCOUNT.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub receiver_postcode: Option<String>,
    /// Required for IBAN, QR. Not allowed for MANUAL, CASH_DISCOUNT.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub receiver_country_code: Option<String>,
    /// Not allowed for MANUAL, CASH_DISCOUNT.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub receiver_bc_no: Option<String>,
    /// Not allowed for MANUAL, CASH_DISCOUNT.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub receiver_bank_no: Option<String>,
    /// Not allowed for MANUAL, CASH_DISCOUNT.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub receiver_bank_name: Option<String>,
    /// Required for IBAN. Not allowed for QR, MANUAL, CASH_DISCOUNT. Must be set to NO_FEE when 'receiver_iban' is a domestic IBAN (same country as 'sender_bank_account_id' Bank Account IBAN country). Cannot be set to NO_FEE when 'receiver_iban' is not a domestic IBAN.
    ///
    /// One of: `BY_SENDER`, `BY_RECEIVER`, `BREAKDOWN`, `NO_FEE`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fee_type: Option<String>,
    /// Allowed to be set to true only for IBAN.
    pub is_salary_payment: bool,
    /// Not allowed for IBAN, MANUAL, CASH_DISCOUNT. For QR, when 'receiver_iban' is QR Iban then 'reference_no' must be valid Isr Account number. For QR, when 'receiver_iban' is not QR Iban then 'reference_no' must be valid Creaditor Reference.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference_no: Option<String>,
    /// Not allowed for QR, MANUAL, CASH_DISCOUNT.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// Not allowed for MANUAL, CASH_DISCOUNT.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub booking_text: Option<String>,
}

/// What to send.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct OutgoingPaymentUpdate {
    /// `payment_id`.
    pub payment_id: String,
    /// Must be after or equal to Bill's 'bill_date'. Cannot be in CLOSED or LOCKED Business Year. Must be in existing Business Year. For IBAN and QR must be in present or future and cannot be on the weekend.
    pub execution_date: String,
    /// Must be less or equal to Bill's 'pending_amount'. Maximum of 17 digits and maximum of 2 decimal digits.
    pub amount: f64,
    /// Required for IBAN. Not allowed for QR, MANUAL, CASH_DISCOUNT. Must be set to NO_FEE when 'receiver_iban' is a domestic IBAN (same country as 'sender_bank_account_id' Bank Account IBAN country). Cannot be set to NO_FEE when 'receiver_iban' is not a domestic IBAN.
    ///
    /// One of: `BY_SENDER`, `BY_RECEIVER`, `BREAKDOWN`, `NO_FEE`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fee_type: Option<String>,
    /// Allowed to be set to true only for IBAN.
    pub is_salary_payment: bool,
    /// Not allowed for IBAN, MANUAL, CASH_DISCOUNT. For QR, when 'receiver_iban' is QR Iban then 'reference_no' must be valid Isr Account number. For QR, when 'receiver_iban' is not QR Iban then 'reference_no' must be valid Creditor Reference.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference_no: Option<String>,
    /// Not allowed for QR, MANUAL, CASH_DISCOUNT.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// Required for IBAN, QR. Not allowed for MANUAL, CASH_DISCOUNT. Must be valid Iban for IBAN Payment or must be valid QR Iban for QR Payment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub receiver_iban: Option<String>,
    /// Required for IBAN, QR. Not allowed for MANUAL, CASH_DISCOUNT.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub receiver_name: Option<String>,
    /// Required for IBAN, QR. Not allowed for MANUAL, CASH_DISCOUNT.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub receiver_street: Option<String>,
    /// Required for IBAN, QR. Not allowed for MANUAL, CASH_DISCOUNT.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub receiver_house_no: Option<String>,
    /// Required for IBAN, QR. Not allowed for MANUAL, CASH_DISCOUNT.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub receiver_city: Option<String>,
    /// Required for IBAN, QR. Not allowed for MANUAL, CASH_DISCOUNT.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub receiver_postcode: Option<String>,
    /// `receiver_country_code`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub receiver_country_code: Option<String>,
}

impl OutgoingPaymentUpdate {
    /// With what bexio requires. Set the rest on the fields.
    pub fn new(
        payment_id: impl Into<String>,
        execution_date: impl Into<String>,
        amount: f64,
        is_salary_payment: bool,
    ) -> Self {
        Self {
            payment_id: payment_id.into(),
            execution_date: execution_date.into(),
            amount,
            is_salary_payment,
            ..Self::default()
        }
    }
}
