//! Company Profile.
//!
//! Written by `tools/generate.py` from bexio's API description. Don't edit it by hand.

#![allow(clippy::too_many_arguments, unused_imports)]

use crate::client::{Payload, json_payload, segment};
use crate::{Bexio, Result, lenient};
use laravel::http::Method;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The operations on company profile. Get it with [`Bexio::company_profile`].
#[derive(Debug, Clone)]
pub struct CompanyProfileApi {
    pub(crate) bexio: Bexio,
}

impl CompanyProfileApi {
    /// Fetch a list of company profiles
    ///
    /// Please note that each account currently has only one company profile.
    ///
    /// `GET /2.0/company_profile`
    ///
    /// Scopes: `general`.
    pub async fn list(&self) -> Result<Vec<CompanyProfile>> {
        let path = "/2.0/company_profile".to_owned();
        self.bexio
            .json(Method::GET, &path, &[], Payload::None)
            .await
    }

    /// Show company profile
    ///
    /// This action fetches a single company profile
    ///
    /// `GET /2.0/company_profile/{profile_id}`
    ///
    /// Scopes: `general`.
    pub async fn show(&self, profile_id: i64) -> Result<CompanyProfile> {
        let path = format!("/2.0/company_profile/{profile_id}");
        self.bexio
            .json(Method::GET, &path, &[], Payload::None)
            .await
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CompanyProfile {
    /// `id`.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// `name`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub name: Option<String>,
    /// `address`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub address: Option<String>,
    /// Please note that the field description is missleading as this field should not be used for the street number but can be used as an additional address line (e.g. for a mail box)
    #[serde(default, deserialize_with = "lenient::text")]
    pub address_nr: Option<String>,
    /// `postcode`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub postcode: Option<String>,
    /// `city`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub city: Option<String>,
    /// References a country object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub country_id: Option<i64>,
    /// `legal_form`.
    ///
    /// One of: `sole_proprietorship`, `joint_partnership`, `foundation`, `corporation`, `limited_liability_company`, `association`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub legal_form: Option<String>,
    /// `country_name`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub country_name: Option<String>,
    /// `mail`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub mail: Option<String>,
    /// `phone_fixed`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub phone_fixed: Option<String>,
    /// `phone_mobile`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub phone_mobile: Option<String>,
    /// `fax`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub fax: Option<String>,
    /// `url`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub url: Option<String>,
    /// `skype_name`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub skype_name: Option<String>,
    /// `facebook_name`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub facebook_name: Option<String>,
    /// `twitter_name`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub twitter_name: Option<String>,
    /// `description`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub description: Option<String>,
    /// `ust_id_nr`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub ust_id_nr: Option<String>,
    /// `mwst_nr`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub mwst_nr: Option<String>,
    /// `trade_register_nr`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub trade_register_nr: Option<String>,
    /// `has_own_logo`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub has_own_logo: Option<bool>,
    /// `is_public_profile`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub is_public_profile: Option<bool>,
    /// `is_logo_public`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub is_logo_public: Option<bool>,
    /// `is_address_public`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub is_address_public: Option<bool>,
    /// `is_phone_public`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub is_phone_public: Option<bool>,
    /// `is_mobile_public`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub is_mobile_public: Option<bool>,
    /// `is_fax_public`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub is_fax_public: Option<bool>,
    /// `is_mail_public`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub is_mail_public: Option<bool>,
    /// `is_url_public`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub is_url_public: Option<bool>,
    /// `is_skype_public`.
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub is_skype_public: Option<bool>,
    /// base64-encoded image content
    #[serde(default, deserialize_with = "lenient::text")]
    pub logo_base64: Option<String>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}
