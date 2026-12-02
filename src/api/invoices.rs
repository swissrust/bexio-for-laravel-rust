//! Invoices.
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

/// The operations on invoices. Get it with [`Bexio::invoices`].
#[derive(Debug, Clone)]
pub struct Invoices {
    pub(crate) bexio: Bexio,
}

impl Invoices {
    /// Fetch a list of invoices
    ///
    /// This action fetches a list of all invoices
    ///
    /// `GET /2.0/kb_invoice`
    ///
    /// Scopes: `kb_invoice_show`.
    pub async fn list(&self, params: &ListParams) -> Result<Vec<Invoice>> {
        let path = "/2.0/kb_invoice".to_owned();
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Every result of [`Invoices::list`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn list_all(&self, params: &ListParams) -> Result<Vec<Invoice>> {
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

    /// Create invoice
    ///
    /// This action creates a new invoice
    ///
    /// `POST /2.0/kb_invoice`
    ///
    /// Scopes: `kb_invoice_edit`.
    pub async fn create(&self, body: &InvoiceInput) -> Result<Invoice> {
        let path = "/2.0/kb_invoice".to_owned();
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Search invoices
    ///
    /// Search invoices via query. Please refer to the Search section for detailed instructions. The following search fields are supported: * 'id' * 'kb_item_status_id' * 'document_nr' * 'title' * 'api_reference' * 'contact_id' * 'contact_sub_id' * 'user_id' * 'currency_id' * 'total_gross' * 'total_net' * 'total' * 'is_valid_from' * 'is_valid_to' * 'updated_at'
    ///
    /// `POST /2.0/kb_invoice/search`
    ///
    /// Scopes: `kb_invoice_show`.
    pub async fn search(&self, search: &Search, params: &ListParams) -> Result<Vec<Invoice>> {
        let path = "/2.0/kb_invoice/search".to_owned();
        self.bexio
            .json(
                Method::POST,
                &path,
                &params.to_query(),
                json_payload(search)?,
            )
            .await
    }

    /// Every result of [`Invoices::search`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn search_all(&self, search: &Search, params: &ListParams) -> Result<Vec<Invoice>> {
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

    /// Fetch an invoice
    ///
    /// This action fetches a single invoice
    ///
    /// `GET /2.0/kb_invoice/{invoice_id}`
    ///
    /// Scopes: `kb_invoice_show`.
    pub async fn show(&self, invoice_id: i64) -> Result<Invoice> {
        let path = format!("/2.0/kb_invoice/{invoice_id}");
        self.bexio
            .json(Method::GET, &path, &[], Payload::None)
            .await
    }

    /// Edit an invoice
    ///
    /// This action edits a single invoice
    ///
    /// `POST /2.0/kb_invoice/{invoice_id}`
    ///
    /// Scopes: `kb_invoice_edit`.
    pub async fn edit(&self, invoice_id: i64, body: &InvoiceUpdate) -> Result<Invoice> {
        let path = format!("/2.0/kb_invoice/{invoice_id}");
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Delete an invoice
    ///
    /// This action permanently deletes an invoice. It cannot be undone.
    ///
    /// `DELETE /2.0/kb_invoice/{invoice_id}`
    ///
    /// Scopes: `kb_invoice_edit`.
    pub async fn delete(&self, invoice_id: i64) -> Result<Success> {
        let path = format!("/2.0/kb_invoice/{invoice_id}");
        self.bexio
            .json(Method::DELETE, &path, &[], Payload::None)
            .await
    }

    /// Show PDF
    ///
    /// This action returns a pdf document of the invoice.
    ///
    /// `GET /2.0/kb_invoice/{invoice_id}/pdf`
    ///
    /// Scopes: `kb_invoice_show`.
    pub async fn show_pdf(&self, invoice_id: i64, params: &ShowPdfParams) -> Result<Pdf> {
        let path = format!("/2.0/kb_invoice/{invoice_id}/pdf");
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Copy a invoice
    ///
    /// This action copies a invoice.
    ///
    /// `POST /2.0/kb_invoice/{invoice_id}/copy`
    ///
    /// Scopes: `kb_invoice_edit`.
    pub async fn copy(&self, invoice_id: i64, body: &CopyBody) -> Result<Invoice> {
        let path = format!("/2.0/kb_invoice/{invoice_id}/copy");
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Issue an invoice
    ///
    /// This action issues an invoice. The invoice must be in the draft status.
    ///
    /// `POST /2.0/kb_invoice/{invoice_id}/issue`
    ///
    /// Scopes: `kb_invoice_edit`.
    pub async fn issue(&self, invoice_id: i64) -> Result<Success> {
        let path = format!("/2.0/kb_invoice/{invoice_id}/issue");
        self.bexio
            .json(Method::POST, &path, &[], Payload::None)
            .await
    }

    /// Sets issued invoice to draft
    ///
    /// This action set an already issued invoice to state draft.
    ///
    /// `POST /2.0/kb_invoice/{invoice_id}/revert_issue`
    ///
    /// Scopes: `kb_invoice_edit`.
    pub async fn revert_issue(&self, invoice_id: i64) -> Result<Success> {
        let path = format!("/2.0/kb_invoice/{invoice_id}/revert_issue");
        self.bexio
            .json(Method::POST, &path, &[], Payload::None)
            .await
    }

    /// Cancel an invoice
    ///
    /// This action cancels an already issued invoice.
    ///
    /// `POST /2.0/kb_invoice/{invoice_id}/cancel`
    ///
    /// Scopes: `kb_invoice_edit`.
    pub async fn cancel(&self, invoice_id: i64) -> Result<Success> {
        let path = format!("/2.0/kb_invoice/{invoice_id}/cancel");
        self.bexio
            .json(Method::POST, &path, &[], Payload::None)
            .await
    }

    /// Mark invoice as sent
    ///
    /// This action marks an invoice as sent
    ///
    /// `POST /2.0/kb_invoice/{invoice_id}/mark_as_sent`
    ///
    /// Scopes: `kb_invoice_edit`.
    pub async fn mark_as_sent(&self, invoice_id: i64) -> Result<Success> {
        let path = format!("/2.0/kb_invoice/{invoice_id}/mark_as_sent");
        self.bexio
            .json(Method::POST, &path, &[], Payload::None)
            .await
    }

    /// Send an invoice
    ///
    /// This action sends an invoice by email.
    ///
    /// `POST /2.0/kb_invoice/{invoice_id}/send`
    ///
    /// Scopes: `kb_invoice_edit`.
    pub async fn send(&self, invoice_id: i64, body: &SendBody) -> Result<Success> {
        let path = format!("/2.0/kb_invoice/{invoice_id}/send");
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Fetch a list of payments
    ///
    /// This action fetches a list of all payments for the invoice
    ///
    /// `GET /2.0/kb_invoice/{invoice_id}/payment`
    ///
    /// Scopes: `kb_invoice_show`.
    pub async fn list_payments(
        &self,
        invoice_id: i64,
        params: &ListPaymentsParams,
    ) -> Result<Vec<Payment>> {
        let path = format!("/2.0/kb_invoice/{invoice_id}/payment");
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Every result of [`Invoices::list_payments`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn list_payments_all(
        &self,
        invoice_id: i64,
        params: &ListPaymentsParams,
    ) -> Result<Vec<Payment>> {
        let mut params = params.clone();
        let mut all = Vec::new();

        loop {
            params.limit = Some(PAGE);
            params.offset = Some(all.len() as i64);
            let page = self.list_payments(invoice_id, &params).await?;
            let last = (page.len() as i64) < PAGE;
            all.extend(page);

            if last {
                return Ok(all);
            }
        }
    }

    /// Create payment
    ///
    /// This action creates a new payment for an invoice
    ///
    /// `POST /2.0/kb_invoice/{invoice_id}/payment`
    ///
    /// Scopes: `kb_invoice_edit`.
    pub async fn create_payment(&self, invoice_id: i64, body: &PaymentInput) -> Result<Payment> {
        let path = format!("/2.0/kb_invoice/{invoice_id}/payment");
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Fetch a payment
    ///
    /// This action fetches a payment
    ///
    /// `GET /2.0/kb_invoice/{invoice_id}/payment/{payment_id}`
    ///
    /// Scopes: `kb_invoice_show`.
    pub async fn show_payment(&self, invoice_id: i64, payment_id: i64) -> Result<Payment> {
        let path = format!("/2.0/kb_invoice/{invoice_id}/payment/{payment_id}");
        self.bexio
            .json(Method::GET, &path, &[], Payload::None)
            .await
    }

    /// Delete a payment
    ///
    /// This action permanently deletes a payment. It cannot be undone.
    ///
    /// `DELETE /2.0/kb_invoice/{invoice_id}/payment/{payment_id}`
    ///
    /// Scopes: `kb_invoice_edit`.
    pub async fn delete_payment(&self, invoice_id: i64, payment_id: i64) -> Result<Success> {
        let path = format!("/2.0/kb_invoice/{invoice_id}/payment/{payment_id}");
        self.bexio
            .json(Method::DELETE, &path, &[], Payload::None)
            .await
    }

    /// Fetch a list of reminders
    ///
    /// This action fetches a list of all reminders for the invoice
    ///
    /// `GET /2.0/kb_invoice/{invoice_id}/kb_reminder`
    ///
    /// Scopes: `kb_invoice_show`.
    pub async fn list_reminders(&self, invoice_id: i64) -> Result<Vec<Reminder>> {
        let path = format!("/2.0/kb_invoice/{invoice_id}/kb_reminder");
        self.bexio
            .json(Method::GET, &path, &[], Payload::None)
            .await
    }

    /// Create reminder
    ///
    /// This action creates a new reminder for an invoice
    ///
    /// `POST /2.0/kb_invoice/{invoice_id}/kb_reminder`
    ///
    /// Scopes: `kb_invoice_edit`.
    pub async fn create_reminder(&self, invoice_id: i64) -> Result<Reminder> {
        let path = format!("/2.0/kb_invoice/{invoice_id}/kb_reminder");
        self.bexio
            .json(Method::POST, &path, &[], Payload::None)
            .await
    }

    /// Search invoice reminders
    ///
    /// Search invoice reminders via query. Please refer to the Search section for detailed instructions. The following search fields are supported: * 'title' * 'reminder_level' * 'is_sent' * 'is_valid_from' * 'is_valid_to'
    ///
    /// `POST /2.0/kb_invoice/{invoice_id}/kb_reminder/search`
    ///
    /// Scopes: `kb_invoice_show`.
    pub async fn search_reminders(
        &self,
        invoice_id: i64,
        search: &Search,
    ) -> Result<Vec<Reminder>> {
        let path = format!("/2.0/kb_invoice/{invoice_id}/kb_reminder/search");
        self.bexio
            .json(Method::POST, &path, &[], json_payload(search)?)
            .await
    }

    /// Fetch a reminder
    ///
    /// This action deletes the most recent reminder
    ///
    /// `GET /2.0/kb_invoice/{invoice_id}/kb_reminder/{reminder_id}`
    ///
    /// Scopes: `kb_invoice_show`.
    pub async fn show_reminder(&self, invoice_id: i64, reminder_id: i64) -> Result<Reminder> {
        let path = format!("/2.0/kb_invoice/{invoice_id}/kb_reminder/{reminder_id}");
        self.bexio
            .json(Method::GET, &path, &[], Payload::None)
            .await
    }

    /// Delete a reminder
    ///
    /// This action permanently deletes the most recent reminder. It cannot be undone.
    ///
    /// `DELETE /2.0/kb_invoice/{invoice_id}/kb_reminder/{reminder_id}`
    ///
    /// Scopes: `kb_invoice_edit`.
    pub async fn delete_reminder(&self, invoice_id: i64, reminder_id: i64) -> Result<Success> {
        let path = format!("/2.0/kb_invoice/{invoice_id}/kb_reminder/{reminder_id}");
        self.bexio
            .json(Method::DELETE, &path, &[], Payload::None)
            .await
    }

    /// Mark reminder as sent
    ///
    /// This action marks an invoice reminder as sent
    ///
    /// `POST /2.0/kb_invoice/{invoice_id}/kb_reminder/{reminder_id}/mark_as_sent`
    ///
    /// Scopes: `kb_invoice_edit`.
    pub async fn mark_reminder_as_sent(
        &self,
        invoice_id: i64,
        reminder_id: i64,
    ) -> Result<Success> {
        let path = format!("/2.0/kb_invoice/{invoice_id}/kb_reminder/{reminder_id}/mark_as_sent");
        self.bexio
            .json(Method::POST, &path, &[], Payload::None)
            .await
    }

    /// Mark reminder as unsent
    ///
    /// This action marks an invoice reminder as unsent
    ///
    /// `POST /2.0/kb_invoice/{invoice_id}/kb_reminder/{reminder_id}/mark_as_unsent`
    ///
    /// Scopes: `kb_invoice_edit`.
    pub async fn mark_reminder_as_unsent(
        &self,
        invoice_id: i64,
        reminder_id: i64,
    ) -> Result<Success> {
        let path = format!("/2.0/kb_invoice/{invoice_id}/kb_reminder/{reminder_id}/mark_as_unsent");
        self.bexio
            .json(Method::POST, &path, &[], Payload::None)
            .await
    }

    /// Send a reminder
    ///
    /// This action sends an invoice reminder by email.
    ///
    /// `POST /2.0/kb_invoice/{invoice_id}/kb_reminder/{reminder_id}/send`
    ///
    /// Scopes: `kb_invoice_edit`.
    pub async fn send_reminder(
        &self,
        invoice_id: i64,
        reminder_id: i64,
        body: &SendReminderBody,
    ) -> Result<Success> {
        let path = format!("/2.0/kb_invoice/{invoice_id}/kb_reminder/{reminder_id}/send");
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Show reminder PDF
    ///
    /// This action returns a pdf document of the invoice reminder.
    ///
    /// `GET /2.0/kb_invoice/{invoice_id}/kb_reminder/{reminder_id}/pdf`
    ///
    /// Scopes: `kb_invoice_show`.
    pub async fn show_reminder_pdf(
        &self,
        invoice_id: i64,
        reminder_id: i64,
        params: &ShowPdfParams,
    ) -> Result<ReminderPdf> {
        let path = format!("/2.0/kb_invoice/{invoice_id}/kb_reminder/{reminder_id}/pdf");
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct InvoiceTaxsItem {
    /// `percentage`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub percentage: Option<String>,
    /// `value`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub value: Option<String>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Invoice {
    /// `id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// Can not be used if “automatic numbering” is activated in frontend-settings. Required if “automatic numbering” deactivated. <https://help.bexio.com/s/article/000001784>
    #[serde(default, deserialize_with = "lenient::text")]
    pub document_nr: Option<String>,
    /// `title`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub title: Option<String>,
    /// References a contact object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub contact_id: Option<i64>,
    /// References a contact object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub contact_sub_id: Option<i64>,
    /// References a user object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub user_id: Option<i64>,
    /// References a project object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub project_id: Option<i64>,
    /// `logopaper_id`.
    ///
    /// Deprecated by bexio.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub logopaper_id: Option<i64>,
    /// References a language object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub language_id: Option<i64>,
    /// References a bank account object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub bank_account_id: Option<i64>,
    /// References a currency object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub currency_id: Option<i64>,
    /// References a payment type object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub payment_type_id: Option<i64>,
    /// `header`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub header: Option<String>,
    /// `footer`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub footer: Option<String>,
    /// `total_gross`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub total_gross: Option<String>,
    /// `total_net`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub total_net: Option<String>,
    /// `total_taxes`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub total_taxes: Option<String>,
    /// `total_received_payments`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub total_received_payments: Option<String>,
    /// `total_credit_vouchers`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub total_credit_vouchers: Option<String>,
    /// `total_remaining_payments`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub total_remaining_payments: Option<String>,
    /// `total`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub total: Option<String>,
    /// `total_rounding_difference`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub total_rounding_difference: Option<f64>,
    /// | value | description | |-----|------| | 0 | including taxes | | 1 | excluding taxes | | 2 | exempt from taxes |
    ///
    /// One of: `0`, `1`, `2`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub mwst_type: Option<i64>,
    /// This value affects the total if the field 'mwst_type' has been set to 0. 'false' = Taxes are included in the total 'true' = Taxes will be added to the total
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub mwst_is_net: Option<bool>,
    /// `show_position_taxes`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub show_position_taxes: Option<bool>,
    /// `is_valid_from`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub is_valid_from: Option<String>,
    /// `is_valid_to`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub is_valid_to: Option<String>,
    /// `contact_address`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub contact_address: Option<String>,
    /// | value | description | |-----|------| | 7 | Draft | | 8 | Pending | | 9 | Paid | | 16 | Partial | | 19 | Canceled | | 31 | Unpaid |
    ///
    /// One of: `7`, `8`, `9`, `16`, `19`, `31`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub kb_item_status_id: Option<i64>,
    /// `reference`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub reference: Option<String>,
    /// This field can only be read and edited by the api. It can be used to save references to other systems.
    #[serde(default, deserialize_with = "lenient::text")]
    pub api_reference: Option<String>,
    /// `viewed_by_client_at`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub viewed_by_client_at: Option<String>,
    /// `updated_at`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub updated_at: Option<String>,
    /// `esr_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub esr_id: Option<i64>,
    /// `qr_invoice_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub qr_invoice_id: Option<i64>,
    /// References a document template slug
    #[serde(default, deserialize_with = "lenient::text")]
    pub template_slug: Option<String>,
    /// `taxs`.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub taxs: Option<Vec<InvoiceTaxsItem>>,
    /// `network_link`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub network_link: Option<String>,
    /// Please note that you can combine multiple positions. This means that an array containing 'KbPositionCustom' and 'KbPositionArticle' positions is valid. **Recommendation**: use a maximum of 150 positions when creating sales documents. Other positions can be added using the item creation endpoint.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub positions: Option<Vec<Value>>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What to ask for. Everything is optional: `Default::default()` asks for bexio's defaults.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ListParams {
    /// Defines the order of the results. Multiple sort parameters can be combined by using a comma separator. '_asc' and '_desc' can be appended to any parameter to either sort ascending (default) or descending.
    ///
    /// One of: `id`, `total`, `total_net`, `total_gross`, `updated_at`.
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
pub struct InvoiceInput {
    /// Can not be used if “automatic numbering” is activated in frontend-settings. Required if “automatic numbering” deactivated. <https://help.bexio.com/s/article/000001784>
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document_nr: Option<String>,
    /// `title`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// References a contact object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_id: Option<i64>,
    /// References a contact object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_sub_id: Option<i64>,
    /// References a user object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<i64>,
    /// References a project object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pr_project_id: Option<i64>,
    /// `logopaper_id`.
    ///
    /// Deprecated by bexio.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logopaper_id: Option<i64>,
    /// References a language object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language_id: Option<i64>,
    /// References a bank account object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bank_account_id: Option<i64>,
    /// References a currency object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency_id: Option<i64>,
    /// References a payment type object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_type_id: Option<i64>,
    /// `header`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub header: Option<String>,
    /// `footer`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub footer: Option<String>,
    /// | value | description | |-----|------| | 0 | including taxes | | 1 | excluding taxes | | 2 | exempt from taxes |
    ///
    /// One of: `0`, `1`, `2`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mwst_type: Option<i64>,
    /// This value affects the total if the field 'mwst_type' has been set to 0. 'false' = Taxes are included in the total 'true' = Taxes will be added to the total
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mwst_is_net: Option<bool>,
    /// `show_position_taxes`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show_position_taxes: Option<bool>,
    /// `is_valid_from`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_valid_from: Option<String>,
    /// `is_valid_to`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_valid_to: Option<String>,
    /// This field can be used to set a contact address manually. If not in use or 'null' the invoice address of the contact will be taken.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_address_manual: Option<String>,
    /// `reference`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
    /// This field can only be read and edited by the api. It can be used to save references to other systems.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_reference: Option<String>,
    /// References a document template slug
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_slug: Option<String>,
    /// Please note that you can combine multiple positions. This means that an array containing 'KbPositionCustom' and 'KbPositionArticle' positions is valid. **Recommendation**: use a maximum of 150 positions when creating sales documents. Other positions can be added using the item creation endpoint.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub positions: Option<Vec<Value>>,
}

/// What to send.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct InvoiceUpdate {
    /// Can not be used if “automatic numbering” is activated in frontend-settings. Required if “automatic numbering” deactivated. <https://help.bexio.com/s/article/000001784>
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document_nr: Option<String>,
    /// `title`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// References a contact object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_id: Option<i64>,
    /// References a contact object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_sub_id: Option<i64>,
    /// References a user object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<i64>,
    /// References a project object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pr_project_id: Option<i64>,
    /// `logopaper_id`.
    ///
    /// Deprecated by bexio.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logopaper_id: Option<i64>,
    /// References a language object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language_id: Option<i64>,
    /// References a bank account object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bank_account_id: Option<i64>,
    /// References a currency object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency_id: Option<i64>,
    /// References a payment type object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_type_id: Option<i64>,
    /// `header`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub header: Option<String>,
    /// `footer`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub footer: Option<String>,
    /// | value | description | |-----|------| | 0 | including taxes | | 1 | excluding taxes | | 2 | exempt from taxes |
    ///
    /// One of: `0`, `1`, `2`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mwst_type: Option<i64>,
    /// This value affects the total if the field 'mwst_type' has been set to 0. 'false' = Taxes are included in the total 'true' = Taxes will be added to the total
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mwst_is_net: Option<bool>,
    /// `show_position_taxes`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show_position_taxes: Option<bool>,
    /// `is_valid_from`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_valid_from: Option<String>,
    /// `is_valid_to`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_valid_to: Option<String>,
    /// This field can be used to set a contact address manually. If not in use or 'null' the invoice address of the contact will be taken.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_address_manual: Option<String>,
    /// `reference`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
    /// This field can only be read and edited by the api. It can be used to save references to other systems.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_reference: Option<String>,
    /// References a document template slug
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_slug: Option<String>,
}

/// What to ask for. Everything is optional: `Default::default()` asks for bexio's defaults.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ShowPdfParams {
    /// Whether the PDF should be generated using the letterhead, or not.
    ///
    /// One of: `0`, `1`.
    pub logopaper: Option<i64>,
}

impl ShowPdfParams {
    fn to_query(&self) -> Vec<(String, String)> {
        let mut query = Vec::new();
        if let Some(value) = &self.logopaper {
            query.push(("logopaper".to_owned(), value.to_string()));
        }
        query
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Pdf {
    /// `name`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub name: Option<String>,
    /// `size`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub size: Option<f64>,
    /// `mime`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub mime: Option<String>,
    /// base64 encoded pdf file content
    #[serde(default, deserialize_with = "lenient::text")]
    pub content: Option<String>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What to send.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct CopyBody {
    /// References a contact object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_id: Option<i64>,
    /// References a contact object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_sub_id: Option<i64>,
    /// `is_valid_from`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_valid_from: Option<String>,
    /// `title`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

/// What to send.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct SendBody {
    /// During the trial period, the recipient is limited to the email address associated to the access token provided.
    pub recipient_email: String,
    /// `subject`.
    pub subject: String,
    /// The placeholder "(Network Link)" must be part of the text.
    pub message: String,
    /// `mark_as_open`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mark_as_open: Option<bool>,
    /// Attach PDF directly to the email
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attach_pdf: Option<bool>,
}

impl SendBody {
    /// With what bexio requires. Set the rest on the fields.
    pub fn new(
        recipient_email: impl Into<String>,
        subject: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            recipient_email: recipient_email.into(),
            subject: subject.into(),
            message: message.into(),
            ..Self::default()
        }
    }
}

/// What to ask for. Everything is optional: `Default::default()` asks for bexio's defaults.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ListPaymentsParams {
    /// Limit the number of results (max is 2000)
    pub limit: Option<i64>,
    /// Skip over a number of elements by specifying an offset value for the query
    pub offset: Option<i64>,
}

impl ListPaymentsParams {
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
pub struct Payment {
    /// `id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// `date`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub date: Option<String>,
    /// `value`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub value: Option<String>,
    /// References a bank account object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub bank_account_id: Option<i64>,
    /// `title`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub title: Option<i64>,
    /// | value | description | |-----|------| | 1 | PayPal | | 2 | Stripe | | 3 | SIX Payments |
    ///
    /// One of: `0`, `1`, `2`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub payment_service_id: Option<i64>,
    /// `is_client_account_redemption`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub is_client_account_redemption: Option<bool>,
    /// `is_cash_discount`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub is_cash_discount: Option<bool>,
    /// References an invoice object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub kb_invoice_id: Option<i64>,
    /// `kb_credit_voucher_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub kb_credit_voucher_id: Option<i64>,
    /// `kb_bill_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub kb_bill_id: Option<i64>,
    /// `kb_credit_voucher_text`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub kb_credit_voucher_text: Option<String>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What to send.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct PaymentInput {
    /// `date`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    /// `value`.
    pub value: String,
    /// References a bank account object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bank_account_id: Option<i64>,
    /// | value | description | |-----|------| | 1 | PayPal | | 2 | Stripe | | 3 | SIX Payments |
    ///
    /// One of: `0`, `1`, `2`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_service_id: Option<i64>,
}

impl PaymentInput {
    /// With what bexio requires. Set the rest on the fields.
    pub fn new(value: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            ..Self::default()
        }
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Reminder {
    /// `id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// References an invoice object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub kb_invoice_id: Option<i64>,
    /// `title`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub title: Option<String>,
    /// `is_valid_from`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub is_valid_from: Option<String>,
    /// `is_valid_to`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub is_valid_to: Option<String>,
    /// `reminder_period_in_days`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub reminder_period_in_days: Option<i64>,
    /// `reminder_level`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub reminder_level: Option<i64>,
    /// `show_positions`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub show_positions: Option<bool>,
    /// `remaining_price`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub remaining_price: Option<String>,
    /// `received_total`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub received_total: Option<String>,
    /// `is_sent`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub is_sent: Option<bool>,
    /// `header`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub header: Option<String>,
    /// `footer`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub footer: Option<String>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What to send.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct SendReminderBody {
    /// During the trial period, the recipient is limited to the email address associated to the access token provided.
    pub recipient_email: String,
    /// `subject`.
    pub subject: String,
    /// The placeholder "(Network Link)" must be part of the text.
    pub message: String,
}

impl SendReminderBody {
    /// With what bexio requires. Set the rest on the fields.
    pub fn new(
        recipient_email: impl Into<String>,
        subject: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            recipient_email: recipient_email.into(),
            subject: subject.into(),
            message: message.into(),
        }
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ReminderPdf {
    /// `name`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub name: Option<String>,
    /// `size`.
    #[serde(default, deserialize_with = "lenient::number")]
    pub size: Option<f64>,
    /// `mime`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub mime: Option<String>,
    /// base64 encoded pdf file content
    #[serde(default, deserialize_with = "lenient::text")]
    pub content: Option<String>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}
