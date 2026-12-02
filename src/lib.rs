//! The whole bexio API for Laravel for Rust applications.
//!
//! ```no_run
//! # async fn example() -> bexio::Result<()> {
//! use bexio::Search;
//!
//! let bexio = bexio::client().await?;
//!
//! let contacts = bexio.contacts().list_all(&Default::default()).await?;
//! let meyers = bexio
//!     .contacts()
//!     .search(&Search::new().equal("name_1", "Meyer"), &Default::default())
//!     .await?;
//! # Ok(())
//! # }
//! ```
//!
//! Every part of the API is a method on [`Bexio`], and every operation a method on what it
//! returns. [`api::OPERATIONS`] lists them all.

pub mod api;
pub mod base64;
mod client;
mod commands;
mod config;
mod error;
#[doc(hidden)]
pub mod lenient;
pub mod oauth;
mod provider;
mod search;
mod tools;

pub use client::{Bexio, Success, Upload};
pub use config::BexioConfig;
pub use error::{ApiError, Error, Result};
pub use oauth::Tokens;
pub use provider::BexioServiceProvider;
pub use search::{Criterion, Search};

/// The connection of the company whose token is in `BEXIO_TOKEN`.
///
/// # Errors
///
/// Fails when `BEXIO_TOKEN` isn't set, or the service provider isn't registered. With the
/// tokens of your users, use [`Bexio::with_token`] instead.
pub async fn client() -> Result<Bexio> {
    laravel::container::resolve::<Bexio>()
        .await
        .map(|bexio| (*bexio).clone())
        .map_err(|_| {
            Error::Setup(
                "BEXIO_TOKEN isn't set, or BexioServiceProvider isn't registered.".to_owned(),
            )
        })
}
