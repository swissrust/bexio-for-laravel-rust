//! Manual Entries.
//!
//! Written by `tools/generate.py` from bexio's API description. Don't edit it by hand.

#![allow(clippy::too_many_arguments, unused_imports)]

use crate::client::{Payload, json_payload, segment};
use crate::{Bexio, Result, Success, Upload, lenient};
use laravel::http::Method;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// How many results the methods that fetch everything ask for at a time.
const PAGE: i64 = 500;

/// The operations on manual entries. Get it with [`Bexio::manual_entries`].
#[derive(Debug, Clone)]
pub struct ManualEntries {
    pub(crate) bexio: Bexio,
}

impl ManualEntries {
    /// Fetch a list of manual entries
    ///
    /// This action fetches a list of all manual entries which have been added in the accounting module
    ///
    /// `GET /3.0/accounting/manual_entries`
    ///
    /// Scopes: `accounting`.
    pub async fn list(&self, params: &ListParams) -> Result<Vec<ManualEntry>> {
        let path = "/3.0/accounting/manual_entries".to_owned();
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Every result of [`ManualEntries::list`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn list_all(&self, params: &ListParams) -> Result<Vec<ManualEntry>> {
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

    /// Create manual entry
    ///
    /// This action creates a new manual entry for the account ledger
    ///
    /// `POST /3.0/accounting/manual_entries`
    ///
    /// Scopes: `accounting`.
    pub async fn create(&self, body: &ManualEntryInput) -> Result<ManualEntry> {
        let path = "/3.0/accounting/manual_entries".to_owned();
        self.bexio
            .json(Method::POST, &path, &[], json_payload(body)?)
            .await
    }

    /// Update manual entry
    ///
    /// This action updates a manual entry
    ///
    /// `PUT /3.0/accounting/manual_entries/{manual_entry_id}`
    ///
    /// Scopes: `accounting`.
    pub async fn update(
        &self,
        manual_entry_id: i64,
        body: &ManualEntryUpdate,
    ) -> Result<ManualEntry> {
        let path = format!("/3.0/accounting/manual_entries/{manual_entry_id}");
        self.bexio
            .json(Method::PUT, &path, &[], json_payload(body)?)
            .await
    }

    /// Delete manual entry
    ///
    /// This action permanently deletes a manual entry. It cannot be undone. It also deletes the connection between the specific manual entry and any linked files.
    ///
    /// `DELETE /3.0/accounting/manual_entries/{manual_entry_id}`
    pub async fn delete(&self, manual_entry_id: i64) -> Result<Success> {
        let path = format!("/3.0/accounting/manual_entries/{manual_entry_id}");
        self.bexio
            .json(Method::DELETE, &path, &[], Payload::None)
            .await
    }

    /// Get next reference number
    ///
    /// This action can be used to get the next reference number for a manual entry (will only work if last entry contained a number)
    ///
    /// `GET /3.0/accounting/manual_entries/next_ref_nr`
    ///
    /// Scopes: `accounting`.
    pub async fn get_next_reference_number(&self) -> Result<NextReferenceNumber> {
        let path = "/3.0/accounting/manual_entries/next_ref_nr".to_owned();
        self.bexio
            .json(Method::GET, &path, &[], Payload::None)
            .await
    }

    /// Fetch files of manual entry line
    ///
    /// This action fetches a list of all files associated to a specific manual entry line
    ///
    /// `GET /3.0/accounting/manual_entries/{manual_entry_id}/entries/{entry_id}/files`
    pub async fn list_files(
        &self,
        manual_entry_id: i64,
        entry_id: i64,
        params: &ListParams,
    ) -> Result<Vec<File>> {
        let path =
            format!("/3.0/accounting/manual_entries/{manual_entry_id}/entries/{entry_id}/files");
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Every result of [`ManualEntries::list_files`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn list_files_all(
        &self,
        manual_entry_id: i64,
        entry_id: i64,
        params: &ListParams,
    ) -> Result<Vec<File>> {
        let mut params = params.clone();
        let mut all = Vec::new();

        loop {
            params.limit = Some(PAGE);
            params.offset = Some(all.len() as i64);
            let page = self.list_files(manual_entry_id, entry_id, &params).await?;
            let last = (page.len() as i64) < PAGE;
            all.extend(page);

            if last {
                return Ok(all);
            }
        }
    }

    /// Add file to manual entry line
    ///
    /// This action uploads one or multiple files and attaches the files to an existing accounting entry line (only for entry types manual_single_entry and manual_group_entry) Please note that you must set the content-type to 'multipart/form-data'. You can upload multiple files with one request by providing different identifiers (e.g. 'fileName1' and 'fileName2'). Max. file size is 12MB and supported file formats are PNG, JPG, JPEG, GIF, DOC, DOCX, XLS, XLSX, PPT, PPTX, PDF.
    ///
    /// `POST /3.0/accounting/manual_entries/{manual_entry_id}/entries/{entry_id}/files`
    pub async fn upload_file(
        &self,
        manual_entry_id: i64,
        entry_id: i64,
        file: &Upload,
    ) -> Result<Vec<UploadFileAnswer>> {
        let path =
            format!("/3.0/accounting/manual_entries/{manual_entry_id}/entries/{entry_id}/files");
        self.bexio
            .json(Method::POST, &path, &[], Payload::File("fileName", file))
            .await
    }

    /// Fetch file of manual entry line
    ///
    /// This action fetches a file associated to a specific manual entry line (only for entry types manual_single_entry and manual_group_entry)
    ///
    /// `GET /3.0/accounting/manual_entries/{manual_entry_id}/entries/{entry_id}/files/{file_id}`
    pub async fn show_file(
        &self,
        manual_entry_id: i64,
        entry_id: i64,
        file_id: i64,
    ) -> Result<File> {
        let path = format!(
            "/3.0/accounting/manual_entries/{manual_entry_id}/entries/{entry_id}/files/{file_id}"
        );
        self.bexio
            .json(Method::GET, &path, &[], Payload::None)
            .await
    }

    /// Delete connection between file and manual entry line
    ///
    /// This action deletes the connection between the file and the specific manual entry line (only for entry types manual_single_entry and manual_group_entry).
    ///
    /// `DELETE /3.0/accounting/manual_entries/{manual_entry_id}/entries/{entry_id}/files/{file_id}`
    pub async fn delete_file(
        &self,
        manual_entry_id: i64,
        entry_id: i64,
        file_id: i64,
    ) -> Result<Success> {
        let path = format!(
            "/3.0/accounting/manual_entries/{manual_entry_id}/entries/{entry_id}/files/{file_id}"
        );
        self.bexio
            .json(Method::DELETE, &path, &[], Payload::None)
            .await
    }

    /// Fetch files of manual compound entry
    ///
    /// This action fetches a list of all files associated with a specific manual compound entry
    ///
    /// `GET /3.0/accounting/manual_entries/{manual_entry_id}/files`
    pub async fn list_compound_files(
        &self,
        manual_entry_id: i64,
        params: &ListParams,
    ) -> Result<Vec<CompoundFile>> {
        let path = format!("/3.0/accounting/manual_entries/{manual_entry_id}/files");
        self.bexio
            .json(Method::GET, &path, &params.to_query(), Payload::None)
            .await
    }

    /// Every result of [`ManualEntries::list_compound_files`], however many there are: it asks page after page.
    ///
    /// `limit` and `offset` in the parameters are ignored.
    pub async fn list_compound_files_all(
        &self,
        manual_entry_id: i64,
        params: &ListParams,
    ) -> Result<Vec<CompoundFile>> {
        let mut params = params.clone();
        let mut all = Vec::new();

        loop {
            params.limit = Some(PAGE);
            params.offset = Some(all.len() as i64);
            let page = self.list_compound_files(manual_entry_id, &params).await?;
            let last = (page.len() as i64) < PAGE;
            all.extend(page);

            if last {
                return Ok(all);
            }
        }
    }

    /// Add file to manual compound entry
    ///
    /// This action uploads one or multiple files and attaches the files to an existing manual compound entry Please note that you must set the content-type to 'multipart/form-data'. You can upload multiple files with one request by providing different identifiers (e.g. 'fileName1' and 'fileName2'). Max. file size is 12MB and supported file formats are PNG, JPG, JPEG, GIF, DOC, DOCX, XLS, XLSX, PPT, PPTX, PDF.
    ///
    /// `POST /3.0/accounting/manual_entries/{manual_entry_id}/files`
    pub async fn upload_compound_file(
        &self,
        manual_entry_id: i64,
        file: &Upload,
    ) -> Result<Vec<UploadCompoundFileAnswer>> {
        let path = format!("/3.0/accounting/manual_entries/{manual_entry_id}/files");
        self.bexio
            .json(Method::POST, &path, &[], Payload::File("fileName", file))
            .await
    }

    /// Fetch file of manual compound entry
    ///
    /// This action fetches a file associated with a specific compound entry
    ///
    /// `GET /3.0/accounting/manual_entries/{manual_entry_id}/files/{file_id}`
    pub async fn show_compound_file(
        &self,
        manual_entry_id: i64,
        file_id: i64,
    ) -> Result<CompoundFile> {
        let path = format!("/3.0/accounting/manual_entries/{manual_entry_id}/files/{file_id}");
        self.bexio
            .json(Method::GET, &path, &[], Payload::None)
            .await
    }

    /// Delete connection between file and manual compound entry
    ///
    /// This action deletes the connection between the file and the specific manual compound entry
    ///
    /// `DELETE /3.0/accounting/manual_entries/{manual_entry_id}/files/{file_id}`
    pub async fn delete_compound_file(
        &self,
        manual_entry_id: i64,
        file_id: i64,
    ) -> Result<Success> {
        let path = format!("/3.0/accounting/manual_entries/{manual_entry_id}/files/{file_id}");
        self.bexio
            .json(Method::DELETE, &path, &[], Payload::None)
            .await
    }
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

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ManualEntryEntriesItem {
    /// The id of the entry resource
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// `date`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub date: Option<String>,
    /// The id of the debit account, references an account object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub debit_account_id: Option<i64>,
    /// The id of the credit account, references an account object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub credit_account_id: Option<i64>,
    /// References a tax object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub tax_id: Option<i64>,
    /// References an account object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub tax_account_id: Option<i64>,
    /// A description for the entry
    #[serde(default, deserialize_with = "lenient::text")]
    pub description: Option<String>,
    /// The total amount of the entry
    #[serde(default, deserialize_with = "lenient::number")]
    pub amount: Option<f64>,
    /// References a currency object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub currency_id: Option<i64>,
    /// The id of the currency used in the general ledger, references a currency object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub base_currency_id: Option<i64>,
    /// The exchange factor of the currency_id and base_currency_id. Will always be set to 1 if the currency_id is identical to the base_currency_id
    #[serde(default, deserialize_with = "lenient::number")]
    pub currency_factor: Option<f64>,
    /// The total amount of the entry in the currency of the general ledger
    #[serde(default, deserialize_with = "lenient::number")]
    pub base_currency_amount: Option<f64>,
    /// The id of the user which originally created the entry, references a user object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub created_by_user_id: Option<i64>,
    /// The id of the user which made the latest modification to the entry, references a user object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub edited_by_user_id: Option<i64>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ManualEntry {
    /// The id of the main resource
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// Choose one of the following three types: **manual_single_entry** Can be used to create a simple one line booking such as: | debit account | credit account | amount | |-----|------|----:| | 1020 | 3200 | 13600 | **manual_compound_entry** Can be used to create a more complex booking where the total amount can be distributed among multiple accounts. The following example shows how a received bank tra
    ///
    /// One of: `manual_single_entry`, `manual_compound_entry`, `manual_group_entry`.
    #[serde(rename = "type", default, deserialize_with = "lenient::text")]
    pub type_: Option<String>,
    /// `date`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub date: Option<String>,
    /// A reference number for the booking
    #[serde(default, deserialize_with = "lenient::text")]
    pub reference_nr: Option<String>,
    /// The id of the user which originally created the entry
    #[serde(default, deserialize_with = "lenient::integer")]
    pub created_by_user_id: Option<i64>,
    /// The id of the user which made the latest modification to the entry, references a user object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub edited_by_user_id: Option<i64>,
    /// `entries`.
    #[serde(default, deserialize_with = "lenient::nested")]
    pub entries: Option<Vec<ManualEntryEntriesItem>>,
    /// Whether the booking is locked or not. If the entry is locked, it can no longer be edited. References a user object
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub is_locked: Option<bool>,
    /// `locked_info`.
    ///
    /// One of: `closed_business_year`, `closed_tax_period`, `is_generated`, `Banking_transaction`, `locked_business_year`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub locked_info: Option<String>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What to send.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct ManualEntryInputEntriesItem {
    /// The id of the debit account, references an account object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub debit_account_id: Option<i64>,
    /// The id of the credit account, references an account object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credit_account_id: Option<i64>,
    /// References a tax object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_id: Option<i64>,
    /// The id of the debit account or credit account, references an account object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_account_id: Option<i64>,
    /// A description for the entry
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The total amount of the entry
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,
    /// References a currency object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency_id: Option<i64>,
    /// The exchange factor of the currency_id and base_currency_id. Will always be set to 1 if the currency_id is identical to the base_currency_id
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency_factor: Option<f64>,
}

/// What to send.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct ManualEntryInput {
    /// Choose one of the following three types: **manual_single_entry** Can be used to create a simple one line booking such as: | debit account | credit account | amount | |-----|------|----:| | 1020 | 3200 | 13600 | **manual_compound_entry** Can be used to create a more complex booking where the total amount can be distributed among multiple accounts. The following example shows how a received bank tra
    ///
    /// One of: `manual_single_entry`, `manual_compound_entry`, `manual_group_entry`.
    #[serde(rename = "type")]
    pub type_: String,
    /// the booking date
    pub date: String,
    /// A reference number for the booking
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference_nr: Option<String>,
    /// `entries`.
    pub entries: Vec<ManualEntryInputEntriesItem>,
}

impl ManualEntryInput {
    /// With what bexio requires. Set the rest on the fields.
    pub fn new(
        type_: impl Into<String>,
        date: impl Into<String>,
        entries: Vec<ManualEntryInputEntriesItem>,
    ) -> Self {
        Self {
            type_: type_.into(),
            date: date.into(),
            entries,
            ..Self::default()
        }
    }
}

/// What to send.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct ManualEntryUpdateEntriesItem {
    /// The id of the debit account, references an account object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub debit_account_id: Option<i64>,
    /// The id of the credit account, references an account object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credit_account_id: Option<i64>,
    /// References a tax object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_id: Option<i64>,
    /// The id of the debit account or credit account, references an account object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_account_id: Option<i64>,
    /// A description for the entry
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The total amount of the entry
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,
    /// References a currency object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency_id: Option<i64>,
    /// The exchange factor of the currency_id and base_currency_id. Will always be set to 1 if the currency_id is identical to the base_currency_id
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency_factor: Option<f64>,
    /// The id of the entry resource
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<f64>,
}

/// What to send.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct ManualEntryUpdate {
    /// Choose one of the following three types: **manual_single_entry** Can be used to create a simple one line booking such as: | debit account | credit account | amount | |-----|------|----:| | 1020 | 3200 | 13600 | **manual_compound_entry** Can be used to create a more complex booking where the total amount can be distributed among multiple accounts. The following example shows how a received bank tra
    ///
    /// One of: `manual_single_entry`, `manual_compound_entry`, `manual_group_entry`.
    #[serde(rename = "type")]
    pub type_: String,
    /// the booking date
    pub date: String,
    /// A reference number for the booking
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference_nr: Option<String>,
    /// `entries`.
    pub entries: Vec<ManualEntryUpdateEntriesItem>,
    /// The id of the main resource
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<f64>,
}

impl ManualEntryUpdate {
    /// With what bexio requires. Set the rest on the fields.
    pub fn new(
        type_: impl Into<String>,
        date: impl Into<String>,
        entries: Vec<ManualEntryUpdateEntriesItem>,
    ) -> Self {
        Self {
            type_: type_.into(),
            date: date.into(),
            entries,
            ..Self::default()
        }
    }
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct NextReferenceNumber {
    /// The reference number which is suggested for the next manual entry
    #[serde(default, deserialize_with = "lenient::text")]
    pub next_ref_nr: Option<String>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct File {
    /// The id of the file
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// The uuid of the file
    #[serde(default, deserialize_with = "lenient::text")]
    pub uuid: Option<String>,
    /// The name of the file
    #[serde(default, deserialize_with = "lenient::text")]
    pub name: Option<String>,
    /// The size of the file in bytes
    #[serde(default, deserialize_with = "lenient::integer")]
    pub size_in_bytes: Option<i64>,
    /// The extension of the file
    #[serde(default, deserialize_with = "lenient::text")]
    pub extension: Option<String>,
    /// The mime type of the file
    #[serde(default, deserialize_with = "lenient::text")]
    pub mime_type: Option<String>,
    /// Returns the email of the sender if the file was added by email.
    #[serde(default, deserialize_with = "lenient::text")]
    pub uploader_email: Option<String>,
    /// The id of the user which originally uploaded the file, references a user object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub user_id: Option<i64>,
    /// Is file archived?
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub is_archived: Option<bool>,
    /// ID of the source (web, mobile, etc.) this file has been uploaded from
    ///
    /// Deprecated by bexio.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub source_id: Option<i64>,
    /// type of the source (web, mobile, etc.) this file has been uploaded from
    ///
    /// One of: `web`, `email`, `mobile`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub source_type: Option<String>,
    /// Whether the file is referenced to a document or not
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub is_referenced: Option<bool>,
    /// file upload date
    #[serde(default, deserialize_with = "lenient::text")]
    pub created_at: Option<String>,
    /// base64-encoded file content
    #[serde(default, deserialize_with = "lenient::text")]
    pub data: Option<String>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct UploadFileAnswer {
    /// The id of the file
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// The uuid of the file
    #[serde(default, deserialize_with = "lenient::text")]
    pub uuid: Option<String>,
    /// The name of the file
    #[serde(default, deserialize_with = "lenient::text")]
    pub name: Option<String>,
    /// The size of the file in bytes
    #[serde(default, deserialize_with = "lenient::integer")]
    pub size_in_bytes: Option<i64>,
    /// The extension of the file
    #[serde(default, deserialize_with = "lenient::text")]
    pub extension: Option<String>,
    /// The mime type of the file
    #[serde(default, deserialize_with = "lenient::text")]
    pub mime_type: Option<String>,
    /// Returns the email of the sender if the file was added by email.
    #[serde(default, deserialize_with = "lenient::text")]
    pub uploader_email: Option<String>,
    /// The id of the user which originally uploaded the file, references a user object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub user_id: Option<i64>,
    /// Is file archived?
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub is_archived: Option<bool>,
    /// ID of the source (web, mobile, etc.) this file has been uploaded from
    ///
    /// Deprecated by bexio.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub source_id: Option<i64>,
    /// type of the source (web, mobile, etc.) this file has been uploaded from
    ///
    /// One of: `web`, `email`, `mobile`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub source_type: Option<String>,
    /// Whether the file is referenced to a document or not
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub is_referenced: Option<bool>,
    /// file upload date
    #[serde(default, deserialize_with = "lenient::text")]
    pub created_at: Option<String>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CompoundFile {
    /// The id of the file
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// The uuid of the file
    #[serde(default, deserialize_with = "lenient::text")]
    pub uuid: Option<String>,
    /// The name of the file
    #[serde(default, deserialize_with = "lenient::text")]
    pub name: Option<String>,
    /// The size of the file in bytes
    #[serde(default, deserialize_with = "lenient::integer")]
    pub size_in_bytes: Option<i64>,
    /// The extension of the file
    #[serde(default, deserialize_with = "lenient::text")]
    pub extension: Option<String>,
    /// The mime type of the file
    #[serde(default, deserialize_with = "lenient::text")]
    pub mime_type: Option<String>,
    /// Returns the email of the sender if the file was added by email.
    #[serde(default, deserialize_with = "lenient::text")]
    pub uploader_email: Option<String>,
    /// The id of the user which originally uploaded the file, references a user object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub user_id: Option<i64>,
    /// Is file archived?
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub is_archived: Option<bool>,
    /// ID of the source (web, mobile, etc.) this file has been uploaded from
    ///
    /// Deprecated by bexio.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub source_id: Option<i64>,
    /// type of the source (web, mobile, etc.) this file has been uploaded from
    ///
    /// One of: `web`, `email`, `mobile`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub source_type: Option<String>,
    /// Whether the file is referenced to a document or not
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub is_referenced: Option<bool>,
    /// file upload date
    #[serde(default, deserialize_with = "lenient::text")]
    pub created_at: Option<String>,
    /// base64-encoded file content
    #[serde(default, deserialize_with = "lenient::text")]
    pub data: Option<String>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

/// What bexio answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct UploadCompoundFileAnswer {
    /// The id of the file
    #[serde(default, deserialize_with = "lenient::integer")]
    pub id: Option<i64>,
    /// The uuid of the file
    #[serde(default, deserialize_with = "lenient::text")]
    pub uuid: Option<String>,
    /// The name of the file
    #[serde(default, deserialize_with = "lenient::text")]
    pub name: Option<String>,
    /// The size of the file in bytes
    #[serde(default, deserialize_with = "lenient::integer")]
    pub size_in_bytes: Option<i64>,
    /// The extension of the file
    #[serde(default, deserialize_with = "lenient::text")]
    pub extension: Option<String>,
    /// The mime type of the file
    #[serde(default, deserialize_with = "lenient::text")]
    pub mime_type: Option<String>,
    /// Returns the email of the sender if the file was added by email.
    #[serde(default, deserialize_with = "lenient::text")]
    pub uploader_email: Option<String>,
    /// The id of the user which originally uploaded the file, references a user object
    #[serde(default, deserialize_with = "lenient::integer")]
    pub user_id: Option<i64>,
    /// Is file archived?
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub is_archived: Option<bool>,
    /// ID of the source (web, mobile, etc.) this file has been uploaded from
    ///
    /// Deprecated by bexio.
    #[serde(default, deserialize_with = "lenient::integer")]
    pub source_id: Option<i64>,
    /// type of the source (web, mobile, etc.) this file has been uploaded from
    ///
    /// One of: `web`, `email`, `mobile`.
    #[serde(default, deserialize_with = "lenient::text")]
    pub source_type: Option<String>,
    /// Whether the file is referenced to a document or not
    #[serde(default, deserialize_with = "lenient::boolean")]
    pub is_referenced: Option<bool>,
    /// file upload date
    #[serde(default, deserialize_with = "lenient::text")]
    pub created_at: Option<String>,
    /// Whatever else bexio sent that its documentation doesn't mention.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}
