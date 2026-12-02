//! Currencies.
//!
//! Written by `tools/generate.py` from bexio's API description. Don't edit it by hand.

#![allow(clippy::too_many_arguments, unused_imports)]

use crate::client::{Payload, json_payload, segment};
use crate::{Bexio, Result, Success, lenient};
use laravel::http::Method;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// How many results the methods that fetch everything ask for at a time.
const PAGE: i64 = 500;

/// The operations on currencies. Get it with [`Bexio::currencies`].
#[derive(Debug, Clone)]
pub struct Currencies {
    pub(crate) bexio: Bexio,
}

impl Currencies {
    /// Fetch a list of currencies
    ///
    /// This action fetches a list of all currencies
    ///
    /// `GET /3.0/currencies`
    pub async fn list(&self, params: &ListParams) -> Result<Vec<Currency>> {
        let path = "/3.0/currencies".to_owned();
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Every result of [`Currencies::list`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn list_all(&self, params: &ListParams) -> Result<Vec<Currency>> {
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

    /// Create a currency
    ///
    /// This action creates a new currency
    ///
    /// `POST /3.0/currencies`
    pub async fn create(&self, body: &CurrencyInput) -> Result<Currency> {
        let path = "/3.0/currencies".to_owned();
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Fetch a currency
    ///
    /// This action fetches a single currency
    ///
    /// `GET /3.0/currencies/{currency_id}`
    pub async fn show(&self, currency_id: i64) -> Result<Currency> {
        let path = format!("/3.0/currencies/{currency_id}");
        self.bexio
            .json(Method::GET, &path, &[], Payload::None)
            .await
    }

    /// Update a currency
    ///
    /// This action updates an existing currency
    ///
    /// `PATCH /3.0/currencies/{currency_id}`
    pub async fn update(&self, currency_id: i64, body: &Value) -> Result<Currency> {
        let path = format!("/3.0/currencies/{currency_id}");
        self.bexio
            .json(Method::PATCH, &path, &[], json_payload(body)?)
            .await
    }

    /// Delete a currency
    ///
    /// This action permanently deletes a currency. It cannot be undone.
    ///
    /// `DELETE /3.0/currencies/{currency_id}`
    pub async fn delete(&self, currency_id: i64) -> Result<Success> {
        let path = format!("/3.0/currencies/{currency_id}");
        self.bexio
            .json(Method::DELETE, &path, &[], Payload::None)
            .await
    }

    /// Fetch exchange rates for currencies
    ///
    /// This action fetches all configured exchange rates for a given currency
    ///
    /// `GET /3.0/currencies/{currency_id}/exchange_rates`
    pub async fn list_exchange_rates(
        &self,
        currency_id: i64,
        params: &ListExchangeRatesParams,
    ) -> Result<Vec<ExchangeRate>> {
        let path = format!("/3.0/currencies/{currency_id}/exchange_rates");
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Fetch all possible currency codes
    ///
    /// This endpoint can be used to retrieve all available currency codes (in the format CHF, EUR, etc.)
    ///
    /// `GET /3.0/currencies/codes`
    pub async fn list_codes(&self) -> Result<Vec<Vec<Value>>> {
        let path = "/3.0/currencies/codes".to_owned();
        self.bexio
            .json(Method::GET, &path, &[], Payload::None)
            .await
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Currency {
    /// The id of the main resource
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// A name of the currency. Must be in the format "ISO 4217" and must be unique.
    #[serde(default, deserialize_with = "lenient::text")]
    pub name: Option<String>,
    /// The round factor of the currency. E.g.: In order to round CHF to 5 Rp. the round_factor must be set to 0.05
    #[serde(default, deserialize_with = "lenient::number")]
    pub round_factor: Option<f64>,
    /// The exchange rate of the currency
    #[serde(default, deserialize_with = "lenient::number")]
    pub exchange_rate: Option<f64>,
    /// The id of the exchange rate
    #[serde(default, deserialize_with = "lenient::number")]
    pub exchange_rate_id: Option<f64>,
    /// The ratio representing how much of the base currency equals one unit of the quote currency
    #[serde(default, deserialize_with = "lenient::number")]
    pub ratio: Option<f64>,
    /// The exchange rate of the currency multiplied by the ratio
    #[serde(default, deserialize_with = "lenient::number")]
    pub exchange_rate_to_ratio: Option<f64>,
    /// The source where the exchange rate is fetched from **Possible sources:** | Source | Description | |-----|-----| | custom | If a custom exchange rate is set or the monthly average exchange rates are activated for this customer and the rates were not successfully fetched | | monthly_average | If monthly average exchange rates are activated for this customer and the rate was successfully fetched |
    ///
    /// One of: `custom`, `monthly_average`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub source: Option<String>,
    /// The reason why the source of the exchange rate was chosen **Possible sources:** | Source | Description | |-----|-----| | monthly_average_provided | Monthly average exchange rates are activated and work | | monthly_average_unavailable | Monthly average exchange rates are activated, but there is no monthly average exchange rate for this currency | | monthly_average_unreachable | Monthly average exch
    ///
    /// One of: `monthly_average_provided`, `monthly_average_unavailable`, `monthly_average_unreachable`, `source_custom`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub source_reason: Option<String>,
    /// The validity date of the exchange rate. For custom exchange rates the date is always today. For monthly average exchange rate it is always the first of the according month.
    #[serde(default, deserialize_with = "lenient::text")]
    pub exchange_rate_date: Option<String>,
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
    /// The embed parameters is being used for embedding related resources in the response. **Example** In case of '''embed=exchange_rate''' the fields '''exchange_rate''', '''exchange_rate_id''', '''ratio''', '''exchange_rate_to_ratio''', '''source''', '''source_reason''' and '''exchange_rate_date''' are shown
    pub embed: Option<String>,
    /// the validity date for the fetched exchange rate
    pub date: Option<String>,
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
        if let Some(value) = &self.embed {
            query.push(("embed".to_owned(), value.to_string()));
        }
        if let Some(value) = &self.date {
            query.push(("date".to_owned(), value.to_string()));
        }
        query
    }
}

/// What to send.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct CurrencyInput {
    /// A name of the currency. Must be in the format "ISO 4217" and must be unique.
    pub name: String,
    /// The round factor of the currency. E.g.: In order to round CHF to 5 Rp. the round_factor must be set to 0.05
    pub round_factor: f64,
}

impl CurrencyInput {
    /// With what bexio requires. Set the rest on the fields.
    pub fn new(name: impl Into<String>, round_factor: f64) -> Self {
        Self {
            name: name.into(),
            round_factor,
        }
    }
}

/// What to ask for. Everything is optional: `Default::default()` asks for bexio's defaults.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ListExchangeRatesParams {
    /// the validity date for the fetched exchange rate
    pub date: Option<String>,
}

impl ListExchangeRatesParams {
    fn to_query(&self) -> Vec<(String, String)> {
        let mut query = Vec::new();
        if let Some(value) = &self.date {
            query.push(("date".to_owned(), value.to_string()));
        }
        query
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ExchangeRateExchangeCurrency {
    /// The id of the main resource
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// A name of the currency. Must be in the format "ISO 4217" and must be unique.
    #[serde(default, deserialize_with = "lenient::text")]
    pub name: Option<String>,
    /// The round factor of the currency. E.g.: In order to round CHF to 5 Rp. the round_factor must be set to 0.05
    #[serde(default, deserialize_with = "lenient::number")]
    pub round_factor: Option<f64>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ExchangeRate {
    /// The exchange rate of the currency in comparison with the currency listed in the field exchange_currency
    #[serde(default, deserialize_with = "lenient::number")]
    pub factor_nr: Option<f64>,
    /// `exchange_currency`.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub exchange_currency: Option<ExchangeRateExchangeCurrency>,
    /// The ratio representing how much of the base currency equals one unit of the quote currency
    #[serde(default, deserialize_with = "lenient::number")]
    pub ratio: Option<f64>,
    /// The exchange rate of the currency multiplied by the ratio
    #[serde(default, deserialize_with = "lenient::number")]
    pub exchange_rate_to_ratio: Option<f64>,
    /// The source where the exchange rate is fetched from **Possible sources:** | Source | Description | |-----|-----| | custom | If a custom exchange rate is set or the monthly average exchange rates are activated for this customer and the rates were not successfully fetched | | monthly_average | If monthly average exchange rates are activated for this customer and the rate was successfully fetched |
    ///
    /// One of: `custom`, `monthly_average`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub source: Option<String>,
    /// The reason why the source of the exchange rate was chosen **Possible sources:** | Source | Description | |-----|-----| | monthly_average_provided | Monthly average exchange rates are activated and work | | monthly_average_unavailable | Monthly average exchange rates are activated, but there is no monthly average exchange rate for this currency | | monthly_average_unreachable | Monthly average exch
    ///
    /// One of: `monthly_average_provided`, `monthly_average_unavailable`, `monthly_average_unreachable`, `source_custom`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub source_reason: Option<String>,
    /// The validity date of the exchange rate. For custom exchange rates the date is always today. For monthly average exchange rate it is always the first of the according month.
    #[serde(default, deserialize_with = "lenient::text")]
    pub exchange_rate_date: Option<String>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}
