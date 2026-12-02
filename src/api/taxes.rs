//! Taxes.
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

/// The operations on taxes. Get it with [`Bexio::taxes`].
#[derive(Debug, Clone)]
pub struct Taxes {
    pub(crate) bexio: Bexio,
}

impl Taxes {
    /// Fetch a list of taxes
    ///
    /// This action fetches a list of all taxes
    ///
    /// `GET /3.0/taxes`
    pub async fn list(&self, params: &ListParams) -> Result<Vec<Tax>> {
        let path = "/3.0/taxes".to_owned();
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Every result of [`Taxes::list`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn list_all(&self, params: &ListParams) -> Result<Vec<Tax>> {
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

    /// Fetch a tax
    ///
    /// This action fetches a single tax
    ///
    /// `GET /3.0/taxes/{tax_id}`
    pub async fn show(&self, tax_id: i64) -> Result<Tax> {
        let path = format!("/3.0/taxes/{tax_id}");
        self.bexio
            .json(Method::GET, &path, &[], Payload::None)
            .await
    }

    /// Delete a tax
    ///
    /// This action permanently deletes a tax. It cannot be undone. Please note that taxes which are used and/or referenced within bexio, and taxes assigned to the digit 000 can not be deleted. In that case, the API will throw a 409 error.
    ///
    /// `DELETE /3.0/taxes/{tax_id}`
    pub async fn delete(&self, tax_id: i64) -> Result<Success> {
        let path = format!("/3.0/taxes/{tax_id}");
        self.bexio
            .json(Method::DELETE, &path, &[], Payload::None)
            .await
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Tax {
    /// The id of the tax
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// The uuid of the tax
    #[serde(default, deserialize_with = "lenient::text")]
    pub uuid: Option<String>,
    /// An internal name (Please use display_name as the representation value)
    #[serde(default, deserialize_with = "lenient::text")]
    pub name: Option<String>,
    /// The tax code. Also used within the value display_name.
    #[serde(default, deserialize_with = "lenient::text")]
    pub code: Option<String>,
    /// `digit`.
    ///
    /// One of: `200`, `205`, `205.301`, `205.302`, `205.303`, `205.311`, `205.312`, `205.313`, `205.341`, `205.342`, `205.343`, `220`, `221`, `225`, `230`, `235`, `280`, `301`, `302`, `303`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub digit: Option<String>,
    /// `type`.
    ///
    /// One of: `net_tax`, `non_consideration_sales_tax`, `pre_customs_tax_investment`, `pre_customs_tax_material`, `pre_regards_tax_investment`, `pre_regards_tax_material`, `pre_tax_investment`, `pre_tax_material`, `sales_tax`, `not_taxable_turnover`, `opted_net_tax`, `opted_sales_tax`.
    #[serde(rename = "type", default, deserialize_with = "lenient::text")]
    pub type_: Option<String>,
    /// The id of the associated account, references an account object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub account_id: Option<i64>,
    /// `tax_settlement_type`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub tax_settlement_type: Option<String>,
    /// The tax percentage
    #[serde(default, deserialize_with = "lenient::number")]
    pub value: Option<f64>,
    /// The net tax percentage (this field is only used, if the tax has the type 'net_tax')
    #[serde(default, deserialize_with = "lenient::text")]
    pub net_tax_value: Option<String>,
    /// The start year from which on the tax is valid. If set to null, every year before the end_year is valid.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub start_year: Option<i64>,
    /// The end year until the tax is valid. If set to null, every year starting from the start_year is valid.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub end_year: Option<i64>,
    /// Whether the tax is active. If the tax is inactive, it can not be used for new bookings.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub is_active: Option<bool>,
    /// A human readable description of the tax. Includes the code.
    #[serde(default, deserialize_with = "lenient::text")]
    pub display_name: Option<String>,
    /// `start_month`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub start_month: Option<i64>,
    /// `end_month`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub end_month: Option<i64>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What to ask for. Everything is optional: `Default::default()` asks for bexio's defaults.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ListParams {
    /// Can be used to filter for active or inactive taxes
    ///
    /// One of: `active`, `inactive`.
    pub scope: Option<String>,
    /// Displays all taxes which are active at the date given
    pub date: Option<String>,
    /// Filter the types of the tax
    ///
    /// One of: `sales_tax`, `pre_tax`.
    pub types: Option<String>,
    /// Limit the number of results (max is 2000)
    pub limit: Option<i64>,
    /// Skip over a number of elements by specifying an offset value for the query
    pub offset: Option<i64>,
}

impl ListParams {
    fn to_query(&self) -> Vec<(String, String)> {
        let mut query = Vec::new();
        if let Some(value) = &self.scope {
            query.push(("scope".to_owned(), value.to_string()));
        }
        if let Some(value) = &self.date {
            query.push(("date".to_owned(), value.to_string()));
        }
        if let Some(value) = &self.types {
            query.push(("types".to_owned(), value.to_string()));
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
