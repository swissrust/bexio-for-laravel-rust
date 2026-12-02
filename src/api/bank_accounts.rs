//! Bank Accounts.
//!
//! Written by `tools/generate.py` from bexio's API description. Don't edit it by hand.

#![allow(clippy::too_many_arguments, unused_imports)]

use crate::client::{Payload, json_payload, segment};
use crate::{Bexio, Result, lenient};
use laravel::http::Method;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// How many results the methods that fetch everything ask for at a time.
const PAGE: i64 = 500;

/// The operations on bank accounts. Get it with [`Bexio::bank_accounts`].
#[derive(Debug, Clone)]
pub struct BankAccounts {
    pub(crate) bexio: Bexio,
}

impl BankAccounts {
    /// Fetch a list of bank accounts
    ///
    /// This action fetches a list of all bank accounts which are shown on the banking component page
    ///
    /// `GET /3.0/banking/accounts`
    ///
    /// Scopes: `bank_account_show`.
    pub async fn list(&self, params: &ListParams) -> Result<Vec<BankAccount>> {
        let path = "/3.0/banking/accounts".to_owned();
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Every result of [`BankAccounts::list`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn list_all(&self, params: &ListParams) -> Result<Vec<BankAccount>> {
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

    /// Fetch a single bank account
    ///
    /// This action fetches a single bank account which is shown on the banking component page
    ///
    /// `GET /3.0/banking/accounts/{bank_account_id}`
    ///
    /// Scopes: `bank_account_show`.
    pub async fn show(&self, bank_account_id: i64) -> Result<BankAccount> {
        let path = format!("/3.0/banking/accounts/{bank_account_id}");
        self.bexio
            .json(Method::GET, &path, &[], Payload::None)
            .await
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BankAccount {
    /// The id of the bank account
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// The uuid of a bank account
    #[serde(default, deserialize_with = "lenient::text")]
    pub uuid: Option<String>,
    /// The name of the bank account
    #[serde(default, deserialize_with = "lenient::text")]
    pub name: Option<String>,
    /// The owner of the bank account
    #[serde(default, deserialize_with = "lenient::text")]
    pub owner: Option<String>,
    /// The address of the bank account owner
    #[serde(default, deserialize_with = "lenient::text")]
    pub owner_address: Option<String>,
    /// The house number of the bank account owner
    #[serde(default, deserialize_with = "lenient::text")]
    pub owner_house_number: Option<String>,
    /// The zip code (PLZ) of the bank account owner
    #[serde(default, deserialize_with = "lenient::text")]
    pub owner_zip: Option<String>,
    /// The city / place of the bank account owner
    #[serde(default, deserialize_with = "lenient::text")]
    pub owner_city: Option<String>,
    /// The country code of the bank account owner
    #[serde(default, deserialize_with = "lenient::text")]
    pub owner_country_code: Option<String>,
    /// The bank clearing number of the bank account
    #[serde(default, deserialize_with = "lenient::text")]
    pub bc_nr: Option<String>,
    /// The name of the bank
    #[serde(default, deserialize_with = "lenient::text")]
    pub bank_name: Option<String>,
    /// The BIC / SWIFT Code of the bank account
    #[serde(default, deserialize_with = "lenient::text")]
    pub bank_nr: Option<String>,
    /// The account number of the bank account
    #[serde(default, deserialize_with = "lenient::text")]
    pub bank_account_nr: Option<String>,
    /// The IBAN of the bank account
    #[serde(default, deserialize_with = "lenient::text")]
    pub iban_nr: Option<String>,
    /// The ID of the related currency object. Can be embedded with the keyword "currency". References a currency object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub currency_id: Option<i64>,
    /// The ID of the related account object. Can be embedded with the keyword "account". References an account object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub account_id: Option<i64>,
    /// This is a free text field where the user can add an additional description for a bank account
    #[serde(default, deserialize_with = "lenient::text")]
    pub remarks: Option<String>,
    /// The QR IBAN of the bank account
    #[serde(default, deserialize_with = "lenient::text")]
    pub qr_invoice_iban: Option<String>,
    /// QR invoice type of bank account.
    ///
    /// One of: `none`, `qr_iban`, `iban_with_creditor_reference`, `iban_only`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub invoice_mode: Option<String>,
    /// Describes whether the orange inpayment slip (ISR) is activated or not
    ///
    /// Deprecated by bexio.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub is_esr: Option<bool>,
    /// The BESR ID of the ESR configuration
    ///
    /// Deprecated by bexio.
    #[serde(default, deserialize_with = "lenient::text")]
    pub esr_besr_id: Option<String>,
    /// The post account number of the ESR configuration
    ///
    /// Deprecated by bexio.
    #[serde(default, deserialize_with = "lenient::text")]
    pub esr_post_account_nr: Option<String>,
    /// The default text shown in the "Payment For"-Section of an ESR document
    ///
    /// Deprecated by bexio.
    #[serde(default, deserialize_with = "lenient::text")]
    pub esr_payment_for_text: Option<String>,
    /// The default text shown in the "In favour of"-Section of an ESR document
    ///
    /// Deprecated by bexio.
    #[serde(default, deserialize_with = "lenient::text")]
    pub esr_in_favour_of_text: Option<String>,
    /// Will always be "bank" for this call
    #[serde(rename = "type", default, deserialize_with = "lenient::text")]
    pub type_: Option<String>,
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
