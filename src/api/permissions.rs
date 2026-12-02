//! Permissions.
//!
//! Written by `tools/generate.py` from bexio's API description. Don't edit it by hand.

#![allow(clippy::too_many_arguments, unused_imports)]

use crate::client::{Payload, json_payload, segment};
use crate::{Bexio, Result, lenient};
use laravel::http::Method;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The operations on permissions. Get it with [`Bexio::permissions`].
#[derive(Debug, Clone)]
pub struct Permissions {
    pub(crate) bexio: Bexio,
}

impl Permissions {
    /// Get access information of logged in user
    ///
    /// Get components and user permissions of logged in user
    ///
    /// `GET /3.0/permissions`
    ///
    /// Scopes: `general`.
    pub async fn show(&self) -> Result<Permission> {
        let path = "/3.0/permissions".to_owned();
        self.bexio
            .json(Method::GET, &path, &[], Payload::None)
            .await
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PermissionPermissionsProperty {
    /// `attribute1`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub attribute1: Option<String>,
    /// `attribute2`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub attribute2: Option<String>,
    /// `attribute3`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub attribute3: Option<String>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// All user permissions for the logged in user. Please note that the provided example is incomplete and varies for each user. The following example explains how the data can be read: ''' "contact": { "activation": "enabled", "edit": "own", "show": "all" } ''' This means, that the contact module is activated, the user has write access to his/her own contacts and has read access to all contacts. If the
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PermissionPermissions {
    /// `property`.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub property: Option<PermissionPermissionsProperty>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Permission {
    /// The components part of the response contains all activated modules for the signed in user. This list can be used to identify activated features / functionalities.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub components: Option<Vec<Value>>,
    /// All user permissions for the logged in user. Please note that the provided example is incomplete and varies for each user. The following example explains how the data can be read: ''' "contact": { "activation": "enabled", "edit": "own", "show": "all" } ''' This means, that the contact module is activated, the user has write access to his/her own contacts and has read access to all contacts. If the
    #[serde(default, deserialize_with = "lenient::nested")]
    pub permissions: Option<PermissionPermissions>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}
