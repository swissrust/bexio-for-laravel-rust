//! Quotes.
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

/// The operations on quotes. Get it with [`Bexio::quotes`].
#[derive(Debug, Clone)]
pub struct Quotes {
    pub(crate) bexio: Bexio,
}

impl Quotes {
    /// Fetch a list of quotes
    ///
    /// This action fetches a list of all quotes
    ///
    /// `GET /2.0/kb_offer`
    ///
    /// Scopes: `kb_offer_show`.
    pub async fn list(&self, params: &ListParams) -> Result<Vec<Quote>> {
        let path = "/2.0/kb_offer".to_owned();
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Every result of [`Quotes::list`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn list_all(&self, params: &ListParams) -> Result<Vec<Quote>> {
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

    /// Create quote
    ///
    /// This action creates a new quote
    ///
    /// `POST /2.0/kb_offer`
    ///
    /// Scopes: `kb_offer_edit`.
    pub async fn create(&self, body: &QuoteInput) -> Result<Quote> {
        let path = "/2.0/kb_offer".to_owned();
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Search quotes
    ///
    /// Search quotes via query. Please refer to the Search section for detailed instructions. The following search fields are supported: * 'id' * 'kb_item_status_id' * 'document_nr' * 'title' * 'contact_id' * 'contact_sub_id' * 'user_id' * 'currency_id' * 'total_gross' * 'total_net' * 'total' * 'is_valid_from' * 'is_valid_to' * 'is_valid_until' * 'updated_at'
    ///
    /// `POST /2.0/kb_offer/search`
    ///
    /// Scopes: `kb_offer_show`.
    pub async fn search(&self, search: &Search, params: &ListParams) -> Result<Vec<Quote>> {
        let path = "/2.0/kb_offer/search".to_owned();
        self.bexio
            .json(
                Method::POST,
                &path,
                &params.to_query(),
                json_payload(search)?,
            )
            .await
    }

    /// Every result of [`Quotes::search`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn search_all(&self, search: &Search, params: &ListParams) -> Result<Vec<Quote>> {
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

    /// Fetch a quote
    ///
    /// This action fetches a single quote
    ///
    /// `GET /2.0/kb_offer/{quote_id}`
    ///
    /// Scopes: `kb_offer_show`.
    pub async fn show(&self, quote_id: i64) -> Result<Quote> {
        let path = format!("/2.0/kb_offer/{quote_id}");
        self.bexio
            .json(Method::GET, &path, &[], Payload::None)
            .await
    }

    /// Edit a quote
    ///
    /// This action edits a single quote
    ///
    /// `POST /2.0/kb_offer/{quote_id}`
    ///
    /// Scopes: `kb_offer_edit`.
    pub async fn edit(&self, quote_id: i64, body: &QuoteUpdate) -> Result<Quote> {
        let path = format!("/2.0/kb_offer/{quote_id}");
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Delete a quote
    ///
    /// This action permanently deletes a quote. It cannot be undone.
    ///
    /// `DELETE /2.0/kb_offer/{quote_id}`
    ///
    /// Scopes: `kb_offer_edit`.
    pub async fn delete(&self, quote_id: i64) -> Result<Success> {
        let path = format!("/2.0/kb_offer/{quote_id}");
        self.bexio
            .json(Method::DELETE, &path, &[], Payload::None)
            .await
    }

    /// Issue a quote
    ///
    /// This action issues a quote. The quote must be in the draft status.
    ///
    /// `POST /2.0/kb_offer/{quote_id}/issue`
    ///
    /// Scopes: `kb_offer_edit`.
    pub async fn issue(&self, quote_id: i64) -> Result<Success> {
        let path = format!("/2.0/kb_offer/{quote_id}/issue");
        self.bexio
            .json(Method::POST, &path, &[], Payload::None)
            .await
    }

    /// Revert issue a quote
    ///
    /// This action reverts a quote to the draft status
    ///
    /// `POST /2.0/kb_offer/{quote_id}/revertIssue`
    ///
    /// Scopes: `kb_offer_edit`.
    pub async fn revert_issue(&self, quote_id: i64) -> Result<Success> {
        let path = format!("/2.0/kb_offer/{quote_id}/revertIssue");
        self.bexio
            .json(Method::POST, &path, &[], Payload::None)
            .await
    }

    /// Accept a quote
    ///
    /// This action accepts a quote. The value 'kb_item_status_id' must be '2' in this case.
    ///
    /// `POST /2.0/kb_offer/{quote_id}/accept`
    ///
    /// Scopes: `kb_offer_edit`.
    pub async fn accept(&self, quote_id: i64) -> Result<Success> {
        let path = format!("/2.0/kb_offer/{quote_id}/accept");
        self.bexio
            .json(Method::POST, &path, &[], Payload::None)
            .await
    }

    /// Decline a quote
    ///
    /// This action declines a quote. The value 'kb_item_status_id' must be '2' in this case.
    ///
    /// `POST /2.0/kb_offer/{quote_id}/reject`
    ///
    /// Scopes: `kb_offer_edit`.
    pub async fn decline(&self, quote_id: i64) -> Result<Success> {
        let path = format!("/2.0/kb_offer/{quote_id}/reject");
        self.bexio
            .json(Method::POST, &path, &[], Payload::None)
            .await
    }

    /// Reissue a quote
    ///
    /// This action re-issues a quote. Meaning the status is changed to pending from either accepted or declined.
    ///
    /// `POST /2.0/kb_offer/{quote_id}/reissue`
    ///
    /// Scopes: `kb_offer_edit`.
    pub async fn reissue(&self, quote_id: i64) -> Result<Success> {
        let path = format!("/2.0/kb_offer/{quote_id}/reissue");
        self.bexio
            .json(Method::POST, &path, &[], Payload::None)
            .await
    }

    /// Mark quote as sent
    ///
    /// This action marks a quote as sent
    ///
    /// `POST /2.0/kb_offer/{quote_id}/mark_as_sent`
    ///
    /// Scopes: `kb_offer_edit`.
    pub async fn mark_as_sent(&self, quote_id: i64) -> Result<Success> {
        let path = format!("/2.0/kb_offer/{quote_id}/mark_as_sent");
        self.bexio
            .json(Method::POST, &path, &[], Payload::None)
            .await
    }

    /// Show PDF
    ///
    /// This action returns a pdf document of the quote.
    ///
    /// `GET /2.0/kb_offer/{quote_id}/pdf`
    ///
    /// Scopes: `kb_offer_show`.
    pub async fn show_pdf(&self, quote_id: i64, params: &ShowPdfParams) -> Result<Pdf> {
        let path = format!("/2.0/kb_offer/{quote_id}/pdf");
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Send a quote
    ///
    /// This action sends a quote by email.
    ///
    /// `POST /2.0/kb_offer/{quote_id}/send`
    ///
    /// Scopes: `kb_offer_edit`.
    pub async fn send(&self, quote_id: i64, body: &SendBody) -> Result<Success> {
        let path = format!("/2.0/kb_offer/{quote_id}/send");
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Copy a quote
    ///
    /// This action copies a quote.
    ///
    /// `POST /2.0/kb_offer/{quote_id}/copy`
    ///
    /// Scopes: `kb_offer_edit`.
    pub async fn copy(&self, quote_id: i64, body: &CopyBody) -> Result<Quote> {
        let path = format!("/2.0/kb_offer/{quote_id}/copy");
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Create order from quote
    ///
    /// This action creates an order from a quote.
    ///
    /// `POST /2.0/kb_offer/{quote_id}/order`
    ///
    /// Scopes: `kb_offer_edit`, `kb_order_edit`.
    pub async fn create_order(&self, quote_id: i64, body: &OrderInput) -> Result<Order> {
        let path = format!("/2.0/kb_offer/{quote_id}/order");
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Create invoice from quote
    ///
    /// This action creates an invoice from a quote.
    ///
    /// `POST /2.0/kb_offer/{quote_id}/invoice`
    ///
    /// Scopes: `kb_invoice_edit`, `kb_offer_edit`.
    pub async fn create_invoice(&self, quote_id: i64, body: &OrderInput) -> Result<Invoice> {
        let path = format!("/2.0/kb_offer/{quote_id}/invoice");
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct QuoteTaxsItem {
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
pub struct Quote {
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
    /// `is_valid_until`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub is_valid_until: Option<String>,
    /// `contact_address`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub contact_address: Option<String>,
    /// | value | description | |-------|-------------| | 0 | use invoice address | | 1 | use custom address |
    ///
    /// One of: `0`, `1`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub delivery_address_type: Option<i64>,
    /// `delivery_address`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub delivery_address: Option<String>,
    /// | value | description | |-----|------| | 1 | Draft | | 2 | Pending | | 3 | Confirmed | | 4 | Declined |
    ///
    /// One of: `1`, `2`, `3`, `4`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub kb_item_status_id: Option<i64>,
    /// This field can only be read and edited by the api. It can be used to save references to other systems.
    #[serde(default, deserialize_with = "lenient::text")]
    pub api_reference: Option<String>,
    /// `viewed_by_client_at`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub viewed_by_client_at: Option<String>,
    /// `kb_terms_of_payment_template_id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub kb_terms_of_payment_template_id: Option<i64>,
    /// `show_total`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub show_total: Option<bool>,
    /// `updated_at`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub updated_at: Option<String>,
    /// References a document template slug
    #[serde(default, deserialize_with = "lenient::text")]
    pub template_slug: Option<String>,
    /// `taxs`.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub taxs: Option<Vec<QuoteTaxsItem>>,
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
pub struct QuoteInput {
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
    /// `is_valid_until`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_valid_until: Option<String>,
    /// This field can be used to set a contact address manually. If not in use or 'null' the invoice address of the contact will be taken.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_address_manual: Option<String>,
    /// | value | description | |-------|-------------| | 0 | use invoice address | | 1 | use custom address |
    ///
    /// One of: `0`, `1`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivery_address_type: Option<i64>,
    /// This field can be used to set a delivery address manually if 'delivery_address_type' is set to '1'. If not in use or 'null' the invoice address will be taken.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivery_address_manual: Option<String>,
    /// This field can only be read and edited by the api. It can be used to save references to other systems.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_reference: Option<String>,
    /// `viewed_by_client_at`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub viewed_by_client_at: Option<String>,
    /// `kb_terms_of_payment_template_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kb_terms_of_payment_template_id: Option<i64>,
    /// References a document template slug
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_slug: Option<String>,
    /// Please note that you can combine multiple positions. This means that an array containing 'KbPositionCustom' and 'KbPositionArticle' positions is valid. **Recommendation**: use a maximum of 150 positions when creating sales documents. Other positions can be added using the item creation endpoint.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub positions: Option<Vec<Value>>,
}

/// What to send.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct QuoteUpdate {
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
    /// `is_valid_until`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_valid_until: Option<String>,
    /// This field can be used to set a contact address manually. If not in use or 'null' the invoice address of the contact will be taken.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_address_manual: Option<String>,
    /// | value | description | |-------|-------------| | 0 | use invoice address | | 1 | use custom address |
    ///
    /// One of: `0`, `1`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivery_address_type: Option<i64>,
    /// This field can be used to set a delivery address manually if 'delivery_address_type' is set to '1'. If not in use or 'null' the invoice address will be taken.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivery_address_manual: Option<String>,
    /// This field can only be read and edited by the api. It can be used to save references to other systems.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_reference: Option<String>,
    /// `viewed_by_client_at`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub viewed_by_client_at: Option<String>,
    /// `kb_terms_of_payment_template_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kb_terms_of_payment_template_id: Option<i64>,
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
    /// References a project object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pr_project_id: Option<i64>,
    /// `title`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

/// What to send.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct OrderInputPositionsItem {
    /// `id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i64>,
    /// `type`.
    ///
    /// One of: `KbPositionArticle`, `KbPositionCustom`, `KbPositionText`, `KbPositionSubposition`, `KbPositionSubtotal`, `KbPositionPagebreak`, `KbPositionDiscount`.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<String>,
    /// The amount can be given in one of the following formats
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<Value>,
}

/// What to send.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct OrderInput {
    /// Please note that the positions array can be omitted to create a document with all positions from the source document.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub positions: Option<Vec<OrderInputPositionsItem>>,
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct OrderTaxsItem {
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
pub struct Order {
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
    /// `contact_address`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub contact_address: Option<String>,
    /// | value | description | |-------|-------------| | 0 | use invoice address | | 1 | use custom address |
    ///
    /// One of: `0`, `1`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub delivery_address_type: Option<i64>,
    /// `delivery_address`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub delivery_address: Option<String>,
    /// | value | description | |-----|------| | 5 | Pending | | 6 | Done | | 15 | Partial | | 21 | Canceled |
    ///
    /// One of: `5`, `6`, `15`, `21`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub kb_item_status_id: Option<i64>,
    /// `is_recurring`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub is_recurring: Option<bool>,
    /// This field can only be read and edited by the api. It can be used to save references to other systems.
    #[serde(default, deserialize_with = "lenient::text")]
    pub api_reference: Option<String>,
    /// `viewed_by_client_at`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub viewed_by_client_at: Option<String>,
    /// `updated_at`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub updated_at: Option<String>,
    /// References a document template slug
    #[serde(default, deserialize_with = "lenient::text")]
    pub template_slug: Option<String>,
    /// `taxs`.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub taxs: Option<Vec<OrderTaxsItem>>,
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
