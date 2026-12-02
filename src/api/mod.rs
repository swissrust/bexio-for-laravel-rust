//! Every part of bexio's API, one module for each.
//!
//! Written by `tools/generate.py` from bexio's API description. Don't edit it by hand.

use crate::Bexio;

pub mod absences;
pub mod account_groups;
pub mod accounts;
pub mod additional_addresses;
pub mod bank_accounts;
pub mod bills;
pub mod business_activities;
pub mod business_years;
pub mod calendar_years;
pub mod comments;
pub mod communication_types;
pub mod company_profile;
pub mod contact_groups;
pub mod contact_relations;
pub mod contact_sectors;
pub mod contacts;
pub mod countries;
pub mod currencies;
pub mod default_positions;
pub mod deliveries;
pub mod discount_positions;
pub mod document_settings;
pub mod document_templates;
pub mod documents;
pub mod employees;
pub mod expenses;
pub mod files;
pub mod invoices;
pub mod item_positions;
pub mod items;
pub mod languages;
pub mod manual_entries;
pub mod notes;
pub mod orders;
pub mod outgoing_payment;
pub mod pagebreak_positions;
pub mod payment_types;
pub mod payments;
pub mod permissions;
pub mod projects;
pub mod purchase_orders;
pub mod quotes;
pub mod reports;
pub mod salutations;
pub mod stock_areas;
pub mod stock_locations;
pub mod sub_positions;
pub mod subtotal_positions;
pub mod tasks;
pub mod taxes;
pub mod text_positions;
pub mod timesheets;
pub mod titles;
pub mod units;
pub mod user_management;
pub mod vat_periods;

impl Bexio {
    /// Absences: 5 operations.
    pub fn absences(&self) -> absences::Absences {
        absences::Absences {
            bexio: self.clone(),
        }
    }

    /// Account Groups: 1 operations.
    pub fn account_groups(&self) -> account_groups::AccountGroups {
        account_groups::AccountGroups {
            bexio: self.clone(),
        }
    }

    /// Accounts: 2 operations.
    pub fn accounts(&self) -> accounts::Accounts {
        accounts::Accounts {
            bexio: self.clone(),
        }
    }

    /// Additional Addresses: 6 operations.
    pub fn additional_addresses(&self) -> additional_addresses::AdditionalAddresses {
        additional_addresses::AdditionalAddresses {
            bexio: self.clone(),
        }
    }

    /// Bank Accounts: 2 operations.
    pub fn bank_accounts(&self) -> bank_accounts::BankAccounts {
        bank_accounts::BankAccounts {
            bexio: self.clone(),
        }
    }

    /// Bills: 8 operations.
    pub fn bills(&self) -> bills::Bills {
        bills::Bills {
            bexio: self.clone(),
        }
    }

    /// Business Activities: 3 operations.
    pub fn business_activities(&self) -> business_activities::BusinessActivities {
        business_activities::BusinessActivities {
            bexio: self.clone(),
        }
    }

    /// Business Years: 2 operations.
    pub fn business_years(&self) -> business_years::BusinessYears {
        business_years::BusinessYears {
            bexio: self.clone(),
        }
    }

    /// Calendar Years: 4 operations.
    pub fn calendar_years(&self) -> calendar_years::CalendarYears {
        calendar_years::CalendarYears {
            bexio: self.clone(),
        }
    }

    /// Comments: 3 operations.
    pub fn comments(&self) -> comments::Comments {
        comments::Comments {
            bexio: self.clone(),
        }
    }

    /// Communication Types: 2 operations.
    pub fn communication_types(&self) -> communication_types::CommunicationTypes {
        communication_types::CommunicationTypes {
            bexio: self.clone(),
        }
    }

    /// Company Profile: 2 operations.
    pub fn company_profile(&self) -> company_profile::CompanyProfileApi {
        company_profile::CompanyProfileApi {
            bexio: self.clone(),
        }
    }

    /// Contact Groups: 6 operations.
    pub fn contact_groups(&self) -> contact_groups::ContactGroups {
        contact_groups::ContactGroups {
            bexio: self.clone(),
        }
    }

    /// Contact Relations: 6 operations.
    pub fn contact_relations(&self) -> contact_relations::ContactRelations {
        contact_relations::ContactRelations {
            bexio: self.clone(),
        }
    }

    /// Contact Sectors: 2 operations.
    pub fn contact_sectors(&self) -> contact_sectors::ContactSectors {
        contact_sectors::ContactSectors {
            bexio: self.clone(),
        }
    }

    /// Contacts: 8 operations.
    pub fn contacts(&self) -> contacts::Contacts {
        contacts::Contacts {
            bexio: self.clone(),
        }
    }

    /// Countries: 6 operations.
    pub fn countries(&self) -> countries::Countries {
        countries::Countries {
            bexio: self.clone(),
        }
    }

    /// Currencies: 7 operations.
    pub fn currencies(&self) -> currencies::Currencies {
        currencies::Currencies {
            bexio: self.clone(),
        }
    }

    /// Default positions: 5 operations.
    pub fn default_positions(&self) -> default_positions::DefaultPositions {
        default_positions::DefaultPositions {
            bexio: self.clone(),
        }
    }

    /// Deliveries: 3 operations.
    pub fn deliveries(&self) -> deliveries::Deliveries {
        deliveries::Deliveries {
            bexio: self.clone(),
        }
    }

    /// Discount positions: 5 operations.
    pub fn discount_positions(&self) -> discount_positions::DiscountPositions {
        discount_positions::DiscountPositions {
            bexio: self.clone(),
        }
    }

    /// Document Settings: 1 operations.
    pub fn document_settings(&self) -> document_settings::DocumentSettings {
        document_settings::DocumentSettings {
            bexio: self.clone(),
        }
    }

    /// Document templates: 1 operations.
    pub fn document_templates(&self) -> document_templates::DocumentTemplates {
        document_templates::DocumentTemplates {
            bexio: self.clone(),
        }
    }

    /// Documents: 2 operations.
    pub fn documents(&self) -> documents::Documents {
        documents::Documents {
            bexio: self.clone(),
        }
    }

    /// Employees: 4 operations.
    pub fn employees(&self) -> employees::Employees {
        employees::Employees {
            bexio: self.clone(),
        }
    }

    /// Expenses: 8 operations.
    pub fn expenses(&self) -> expenses::Expenses {
        expenses::Expenses {
            bexio: self.clone(),
        }
    }

    /// Files: 9 operations.
    pub fn files(&self) -> files::Files {
        files::Files {
            bexio: self.clone(),
        }
    }

    /// Invoices: 26 operations.
    pub fn invoices(&self) -> invoices::Invoices {
        invoices::Invoices {
            bexio: self.clone(),
        }
    }

    /// Item positions: 5 operations.
    pub fn item_positions(&self) -> item_positions::ItemPositions {
        item_positions::ItemPositions {
            bexio: self.clone(),
        }
    }

    /// Items: 6 operations.
    pub fn items(&self) -> items::Items {
        items::Items {
            bexio: self.clone(),
        }
    }

    /// Languages: 2 operations.
    pub fn languages(&self) -> languages::Languages {
        languages::Languages {
            bexio: self.clone(),
        }
    }

    /// Manual Entries: 13 operations.
    pub fn manual_entries(&self) -> manual_entries::ManualEntries {
        manual_entries::ManualEntries {
            bexio: self.clone(),
        }
    }

    /// Notes: 6 operations.
    pub fn notes(&self) -> notes::Notes {
        notes::Notes {
            bexio: self.clone(),
        }
    }

    /// Orders: 12 operations.
    pub fn orders(&self) -> orders::Orders {
        orders::Orders {
            bexio: self.clone(),
        }
    }

    /// Outgoing Payment: 5 operations.
    pub fn outgoing_payment(&self) -> outgoing_payment::OutgoingPaymentApi {
        outgoing_payment::OutgoingPaymentApi {
            bexio: self.clone(),
        }
    }

    /// Pagebreak positions: 5 operations.
    pub fn pagebreak_positions(&self) -> pagebreak_positions::PagebreakPositions {
        pagebreak_positions::PagebreakPositions {
            bexio: self.clone(),
        }
    }

    /// Payment Types: 2 operations.
    pub fn payment_types(&self) -> payment_types::PaymentTypes {
        payment_types::PaymentTypes {
            bexio: self.clone(),
        }
    }

    /// Payments: 6 operations.
    pub fn payments(&self) -> payments::Payments {
        payments::Payments {
            bexio: self.clone(),
        }
    }

    /// Permissions: 1 operations.
    pub fn permissions(&self) -> permissions::Permissions {
        permissions::Permissions {
            bexio: self.clone(),
        }
    }

    /// Projects: 20 operations.
    pub fn projects(&self) -> projects::Projects {
        projects::Projects {
            bexio: self.clone(),
        }
    }

    /// Purchase Orders: 5 operations.
    pub fn purchase_orders(&self) -> purchase_orders::PurchaseOrders {
        purchase_orders::PurchaseOrders {
            bexio: self.clone(),
        }
    }

    /// Quotes: 17 operations.
    pub fn quotes(&self) -> quotes::Quotes {
        quotes::Quotes {
            bexio: self.clone(),
        }
    }

    /// Reports: 1 operations.
    pub fn reports(&self) -> reports::Reports {
        reports::Reports {
            bexio: self.clone(),
        }
    }

    /// Salutations: 6 operations.
    pub fn salutations(&self) -> salutations::Salutations {
        salutations::Salutations {
            bexio: self.clone(),
        }
    }

    /// Stock Areas: 2 operations.
    pub fn stock_areas(&self) -> stock_areas::StockAreas {
        stock_areas::StockAreas {
            bexio: self.clone(),
        }
    }

    /// Stock locations: 2 operations.
    pub fn stock_locations(&self) -> stock_locations::StockLocations {
        stock_locations::StockLocations {
            bexio: self.clone(),
        }
    }

    /// Sub positions: 5 operations.
    pub fn sub_positions(&self) -> sub_positions::SubPositions {
        sub_positions::SubPositions {
            bexio: self.clone(),
        }
    }

    /// Subtotal positions: 5 operations.
    pub fn subtotal_positions(&self) -> subtotal_positions::SubtotalPositions {
        subtotal_positions::SubtotalPositions {
            bexio: self.clone(),
        }
    }

    /// Tasks: 8 operations.
    pub fn tasks(&self) -> tasks::Tasks {
        tasks::Tasks {
            bexio: self.clone(),
        }
    }

    /// Taxes: 3 operations.
    pub fn taxes(&self) -> taxes::Taxes {
        taxes::Taxes {
            bexio: self.clone(),
        }
    }

    /// Text positions: 5 operations.
    pub fn text_positions(&self) -> text_positions::TextPositions {
        text_positions::TextPositions {
            bexio: self.clone(),
        }
    }

    /// Timesheets: 7 operations.
    pub fn timesheets(&self) -> timesheets::Timesheets {
        timesheets::Timesheets {
            bexio: self.clone(),
        }
    }

    /// Titles: 6 operations.
    pub fn titles(&self) -> titles::Titles {
        titles::Titles {
            bexio: self.clone(),
        }
    }

    /// Units: 6 operations.
    pub fn units(&self) -> units::Units {
        units::Units {
            bexio: self.clone(),
        }
    }

    /// User Management: 8 operations.
    pub fn user_management(&self) -> user_management::UserManagement {
        user_management::UserManagement {
            bexio: self.clone(),
        }
    }

    /// Vat Periods: 2 operations.
    pub fn vat_periods(&self) -> vat_periods::VatPeriods {
        vat_periods::VatPeriods {
            bexio: self.clone(),
        }
    }
}

/// One operation of bexio's API, and where the package has it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Operation {
    /// The operation's ID in bexio's documentation, such as `v2ListContacts`.
    pub id: &'static str,
    /// The HTTP method.
    pub method: &'static str,
    /// The path, such as `/2.0/contact/{contact_id}`.
    pub path: &'static str,
    /// What it does, in bexio's words.
    pub summary: &'static str,
    /// The package's method for it, such as `contacts().show`.
    pub call: &'static str,
    /// The scopes bexio's documentation names for it.
    pub scopes: &'static [&'static str],
}

/// All 310 operations of bexio's API. The package has a method for each.
pub const OPERATIONS: &[Operation] = &[
    Operation {
        id: "v2ListAccounts",
        method: "GET",
        path: "/2.0/accounts",
        call: "accounts().list",
        summary: "Fetch a list of accounts",
        scopes: &[],
    },
    Operation {
        id: "v2SearchAccounts",
        method: "POST",
        path: "/2.0/accounts/search",
        call: "accounts().search",
        summary: "Search Accounts",
        scopes: &[],
    },
    Operation {
        id: "v2ListAccountGroups",
        method: "GET",
        path: "/2.0/account_groups",
        call: "account_groups().list",
        summary: "Fetch a list of account groups",
        scopes: &[],
    },
    Operation {
        id: "v2ListItems",
        method: "GET",
        path: "/2.0/article",
        call: "items().list",
        summary: "Fetch a list of items",
        scopes: &["article_show"],
    },
    Operation {
        id: "v2CreateItem",
        method: "POST",
        path: "/2.0/article",
        call: "items().create",
        summary: "Create item",
        scopes: &["article_edit"],
    },
    Operation {
        id: "v2SearchItems",
        method: "POST",
        path: "/2.0/article/search",
        call: "items().search",
        summary: "Search items",
        scopes: &["article_show"],
    },
    Operation {
        id: "v2ShowItem",
        method: "GET",
        path: "/2.0/article/{article_id}",
        call: "items().show",
        summary: "Fetch an item",
        scopes: &["article_show"],
    },
    Operation {
        id: "v2EditItem",
        method: "POST",
        path: "/2.0/article/{article_id}",
        call: "items().edit",
        summary: "Edit an item",
        scopes: &["article_edit"],
    },
    Operation {
        id: "DeleteItem",
        method: "DELETE",
        path: "/2.0/article/{article_id}",
        call: "items().delete",
        summary: "Delete an item",
        scopes: &["article_edit"],
    },
    Operation {
        id: "v2ListBusinessActivities",
        method: "GET",
        path: "/2.0/client_service",
        call: "business_activities().list",
        summary: "Fetch a list of business activities",
        scopes: &["general"],
    },
    Operation {
        id: "v2CreateBusinessActivity",
        method: "POST",
        path: "/2.0/client_service",
        call: "business_activities().create",
        summary: "Create business activity",
        scopes: &["general"],
    },
    Operation {
        id: "v2SearchBusinessActivities",
        method: "POST",
        path: "/2.0/client_service/search",
        call: "business_activities().search",
        summary: "Search business activities",
        scopes: &["general"],
    },
    Operation {
        id: "v2ListCommunicationTypes",
        method: "GET",
        path: "/2.0/communication_kind",
        call: "communication_types().list",
        summary: "Fetch a list of communication types",
        scopes: &["general"],
    },
    Operation {
        id: "v2SearchCommunicationTypes",
        method: "POST",
        path: "/2.0/communication_kind/search",
        call: "communication_types().search",
        summary: "Search communication types",
        scopes: &["general"],
    },
    Operation {
        id: "v2ListCompanyProfile",
        method: "GET",
        path: "/2.0/company_profile",
        call: "company_profile().list",
        summary: "Fetch a list of company profiles",
        scopes: &["general"],
    },
    Operation {
        id: "v2ShowCompanyProfile",
        method: "GET",
        path: "/2.0/company_profile/{profile_id}",
        call: "company_profile().show",
        summary: "Show company profile",
        scopes: &["general"],
    },
    Operation {
        id: "v2ListContacts",
        method: "GET",
        path: "/2.0/contact",
        call: "contacts().list",
        summary: "Fetch a list of contacts",
        scopes: &["contact_show"],
    },
    Operation {
        id: "v2CreateContact",
        method: "POST",
        path: "/2.0/contact",
        call: "contacts().create",
        summary: "Create contact",
        scopes: &["contact_edit"],
    },
    Operation {
        id: "v2SearchContact",
        method: "POST",
        path: "/2.0/contact/search",
        call: "contacts().search",
        summary: "Search contacts",
        scopes: &["contact_show"],
    },
    Operation {
        id: "v2ShowContact",
        method: "GET",
        path: "/2.0/contact/{contact_id}",
        call: "contacts().show",
        summary: "Fetch a contact",
        scopes: &["contact_show"],
    },
    Operation {
        id: "v2EditContact",
        method: "POST",
        path: "/2.0/contact/{contact_id}",
        call: "contacts().edit",
        summary: "Edit a contact",
        scopes: &["contact_edit"],
    },
    Operation {
        id: "v2DeleteContact",
        method: "DELETE",
        path: "/2.0/contact/{contact_id}",
        call: "contacts().delete",
        summary: "Delete a contact",
        scopes: &["contact_edit"],
    },
    Operation {
        id: "v2BulkCreateContacts",
        method: "POST",
        path: "/2.0/contact/_bulk_create",
        call: "contacts().bulk_create",
        summary: "Bulk create contacts",
        scopes: &["contact_edit"],
    },
    Operation {
        id: "v2RestoreContact",
        method: "PATCH",
        path: "/2.0/contact/{contact_id}/restore",
        call: "contacts().restore",
        summary: "Restore a contact",
        scopes: &["contact_edit"],
    },
    Operation {
        id: "v2ListAdditionalAddresses",
        method: "GET",
        path: "/2.0/contact/{contact_id}/additional_address",
        call: "additional_addresses().list",
        summary: "Fetch a list of additional addresses",
        scopes: &["contact_show"],
    },
    Operation {
        id: "v2CreateAdditionalAddress",
        method: "POST",
        path: "/2.0/contact/{contact_id}/additional_address",
        call: "additional_addresses().create",
        summary: "Create additional address",
        scopes: &["contact_edit"],
    },
    Operation {
        id: "v2SearchAdditionalAddresses",
        method: "POST",
        path: "/2.0/contact/{contact_id}/additional_address/search",
        call: "additional_addresses().search",
        summary: "Search additional addresses",
        scopes: &["contact_show"],
    },
    Operation {
        id: "v2ShowAdditionalAddress",
        method: "GET",
        path: "/2.0/contact/{contact_id}/additional_address/{additional_address_id}",
        call: "additional_addresses().show",
        summary: "Fetch an additional address",
        scopes: &["contact_show"],
    },
    Operation {
        id: "v2EditAdditionalAddress",
        method: "POST",
        path: "/2.0/contact/{contact_id}/additional_address/{additional_address_id}",
        call: "additional_addresses().edit",
        summary: "Edit an additional address",
        scopes: &["contact_edit"],
    },
    Operation {
        id: "v2DeleteAdditionalAddress",
        method: "DELETE",
        path: "/2.0/contact/{contact_id}/additional_address/{additional_address_id}",
        call: "additional_addresses().delete",
        summary: "Delete an additional address",
        scopes: &["contact_edit"],
    },
    Operation {
        id: "v2ListContactSectors",
        method: "GET",
        path: "/2.0/contact_branch",
        call: "contact_sectors().list",
        summary: "Fetch a list of contact sectors",
        scopes: &["general"],
    },
    Operation {
        id: "v2SearchContactSectors",
        method: "POST",
        path: "/2.0/contact_branch/search",
        call: "contact_sectors().search",
        summary: "Search contact sectors",
        scopes: &["general"],
    },
    Operation {
        id: "v2ListContactGroups",
        method: "GET",
        path: "/2.0/contact_group",
        call: "contact_groups().list",
        summary: "Fetch a list of contact groups",
        scopes: &["general"],
    },
    Operation {
        id: "v2CreateContactGroup",
        method: "POST",
        path: "/2.0/contact_group",
        call: "contact_groups().create",
        summary: "Create contact group",
        scopes: &["general"],
    },
    Operation {
        id: "v2SearchContactGroups",
        method: "POST",
        path: "/2.0/contact_group/search",
        call: "contact_groups().search",
        summary: "Search contact groups",
        scopes: &["general"],
    },
    Operation {
        id: "v2ShowContactGroup",
        method: "GET",
        path: "/2.0/contact_group/{contact_group_id}",
        call: "contact_groups().show",
        summary: "Fetch a contact group",
        scopes: &["general"],
    },
    Operation {
        id: "v2EditContactGroup",
        method: "POST",
        path: "/2.0/contact_group/{contact_group_id}",
        call: "contact_groups().edit",
        summary: "Edit a contact group",
        scopes: &["general"],
    },
    Operation {
        id: "v2DeleteContactGroup",
        method: "DELETE",
        path: "/2.0/contact_group/{contact_group_id}",
        call: "contact_groups().delete",
        summary: "Delete a contact group",
        scopes: &["general"],
    },
    Operation {
        id: "v2ListContactRelations",
        method: "GET",
        path: "/2.0/contact_relation",
        call: "contact_relations().list",
        summary: "Fetch a list of contact relations",
        scopes: &["contact_show"],
    },
    Operation {
        id: "v2CreateContactRelation",
        method: "POST",
        path: "/2.0/contact_relation",
        call: "contact_relations().create",
        summary: "Create contact relation",
        scopes: &["contact_edit"],
    },
    Operation {
        id: "v2SearchContactRelations",
        method: "POST",
        path: "/2.0/contact_relation/search",
        call: "contact_relations().search",
        summary: "Search contact relations",
        scopes: &["contact_show"],
    },
    Operation {
        id: "v2ShowContactRelation",
        method: "GET",
        path: "/2.0/contact_relation/{contact_relation_id}",
        call: "contact_relations().show",
        summary: "Fetch a contact relation",
        scopes: &["contact_show"],
    },
    Operation {
        id: "v2EditContactRelation",
        method: "POST",
        path: "/2.0/contact_relation/{contact_relation_id}",
        call: "contact_relations().edit",
        summary: "Edit a contact relation",
        scopes: &["contact_edit"],
    },
    Operation {
        id: "v2DeleteContactRelation",
        method: "DELETE",
        path: "/2.0/contact_relation/{contact_relation_id}",
        call: "contact_relations().delete",
        summary: "Delete a contact relation",
        scopes: &["contact_edit"],
    },
    Operation {
        id: "v2ListCountries",
        method: "GET",
        path: "/2.0/country",
        call: "countries().list",
        summary: "Fetch a list of countries",
        scopes: &["general"],
    },
    Operation {
        id: "v2CreateCountry",
        method: "POST",
        path: "/2.0/country",
        call: "countries().create",
        summary: "Create country",
        scopes: &["general"],
    },
    Operation {
        id: "v2SearchCountries",
        method: "POST",
        path: "/2.0/country/search",
        call: "countries().search",
        summary: "Search countries",
        scopes: &["general"],
    },
    Operation {
        id: "v2ShowCountry",
        method: "GET",
        path: "/2.0/country/{country_id}",
        call: "countries().show",
        summary: "Fetch a country",
        scopes: &["general"],
    },
    Operation {
        id: "v2EditCountry",
        method: "POST",
        path: "/2.0/country/{country_id}",
        call: "countries().edit",
        summary: "Edit a country",
        scopes: &["general"],
    },
    Operation {
        id: "DeleteCountry",
        method: "DELETE",
        path: "/2.0/country/{country_id}",
        call: "countries().delete",
        summary: "Delete a country",
        scopes: &["general"],
    },
    Operation {
        id: "v2ListDeliveries",
        method: "GET",
        path: "/2.0/kb_delivery",
        call: "deliveries().list",
        summary: "Fetch a list of deliveries",
        scopes: &["kb_delivery_show"],
    },
    Operation {
        id: "v2ShowDelivery",
        method: "GET",
        path: "/2.0/kb_delivery/{delivery_id}",
        call: "deliveries().show",
        summary: "Fetch a delivery",
        scopes: &["kb_delivery_show"],
    },
    Operation {
        id: "v2IssueDelivery",
        method: "POST",
        path: "/2.0/kb_delivery/{delivery_id}/issue",
        call: "deliveries().issue",
        summary: "Issue a delivery",
        scopes: &["kb_delivery_edit"],
    },
    Operation {
        id: "v2ListInvoices",
        method: "GET",
        path: "/2.0/kb_invoice",
        call: "invoices().list",
        summary: "Fetch a list of invoices",
        scopes: &["kb_invoice_show"],
    },
    Operation {
        id: "v2CreateInvoice",
        method: "POST",
        path: "/2.0/kb_invoice",
        call: "invoices().create",
        summary: "Create invoice",
        scopes: &["kb_invoice_edit"],
    },
    Operation {
        id: "v2SearchInvoices",
        method: "POST",
        path: "/2.0/kb_invoice/search",
        call: "invoices().search",
        summary: "Search invoices",
        scopes: &["kb_invoice_show"],
    },
    Operation {
        id: "v2ShowInvoice",
        method: "GET",
        path: "/2.0/kb_invoice/{invoice_id}",
        call: "invoices().show",
        summary: "Fetch an invoice",
        scopes: &["kb_invoice_show"],
    },
    Operation {
        id: "v2EditInvoice",
        method: "POST",
        path: "/2.0/kb_invoice/{invoice_id}",
        call: "invoices().edit",
        summary: "Edit an invoice",
        scopes: &["kb_invoice_edit"],
    },
    Operation {
        id: "DeleteInvoice",
        method: "DELETE",
        path: "/2.0/kb_invoice/{invoice_id}",
        call: "invoices().delete",
        summary: "Delete an invoice",
        scopes: &["kb_invoice_edit"],
    },
    Operation {
        id: "v2ShowInvoicePDF",
        method: "GET",
        path: "/2.0/kb_invoice/{invoice_id}/pdf",
        call: "invoices().show_pdf",
        summary: "Show PDF",
        scopes: &["kb_invoice_show"],
    },
    Operation {
        id: "v2CopyInvoice",
        method: "POST",
        path: "/2.0/kb_invoice/{invoice_id}/copy",
        call: "invoices().copy",
        summary: "Copy a invoice",
        scopes: &["kb_invoice_edit"],
    },
    Operation {
        id: "v2IssueInvoice",
        method: "POST",
        path: "/2.0/kb_invoice/{invoice_id}/issue",
        call: "invoices().issue",
        summary: "Issue an invoice",
        scopes: &["kb_invoice_edit"],
    },
    Operation {
        id: "v2RevertIssueInvoice",
        method: "POST",
        path: "/2.0/kb_invoice/{invoice_id}/revert_issue",
        call: "invoices().revert_issue",
        summary: "Sets issued invoice to draft",
        scopes: &["kb_invoice_edit"],
    },
    Operation {
        id: "v2CancelInvoice",
        method: "POST",
        path: "/2.0/kb_invoice/{invoice_id}/cancel",
        call: "invoices().cancel",
        summary: "Cancel an invoice",
        scopes: &["kb_invoice_edit"],
    },
    Operation {
        id: "v2RMarkAsSentInvoice",
        method: "POST",
        path: "/2.0/kb_invoice/{invoice_id}/mark_as_sent",
        call: "invoices().mark_as_sent",
        summary: "Mark invoice as sent",
        scopes: &["kb_invoice_edit"],
    },
    Operation {
        id: "v2SendInvoice",
        method: "POST",
        path: "/2.0/kb_invoice/{invoice_id}/send",
        call: "invoices().send",
        summary: "Send an invoice",
        scopes: &["kb_invoice_edit"],
    },
    Operation {
        id: "v2ListInvoicePayments",
        method: "GET",
        path: "/2.0/kb_invoice/{invoice_id}/payment",
        call: "invoices().list_payments",
        summary: "Fetch a list of payments",
        scopes: &["kb_invoice_show"],
    },
    Operation {
        id: "v2CreateInvoicePayment",
        method: "POST",
        path: "/2.0/kb_invoice/{invoice_id}/payment",
        call: "invoices().create_payment",
        summary: "Create payment",
        scopes: &["kb_invoice_edit"],
    },
    Operation {
        id: "v2ShowInvoicePayment",
        method: "GET",
        path: "/2.0/kb_invoice/{invoice_id}/payment/{payment_id}",
        call: "invoices().show_payment",
        summary: "Fetch a payment",
        scopes: &["kb_invoice_show"],
    },
    Operation {
        id: "DeleteInvoicePayment",
        method: "DELETE",
        path: "/2.0/kb_invoice/{invoice_id}/payment/{payment_id}",
        call: "invoices().delete_payment",
        summary: "Delete a payment",
        scopes: &["kb_invoice_edit"],
    },
    Operation {
        id: "v2ListInvoiceReminders",
        method: "GET",
        path: "/2.0/kb_invoice/{invoice_id}/kb_reminder",
        call: "invoices().list_reminders",
        summary: "Fetch a list of reminders",
        scopes: &["kb_invoice_show"],
    },
    Operation {
        id: "v2CreateInvoiceReminder",
        method: "POST",
        path: "/2.0/kb_invoice/{invoice_id}/kb_reminder",
        call: "invoices().create_reminder",
        summary: "Create reminder",
        scopes: &["kb_invoice_edit"],
    },
    Operation {
        id: "v2SearchReminders",
        method: "POST",
        path: "/2.0/kb_invoice/{invoice_id}/kb_reminder/search",
        call: "invoices().search_reminders",
        summary: "Search invoice reminders",
        scopes: &["kb_invoice_show"],
    },
    Operation {
        id: "v2ShowInvoiceReminder",
        method: "GET",
        path: "/2.0/kb_invoice/{invoice_id}/kb_reminder/{reminder_id}",
        call: "invoices().show_reminder",
        summary: "Fetch a reminder",
        scopes: &["kb_invoice_show"],
    },
    Operation {
        id: "v2DeleteInvoiceReminder",
        method: "DELETE",
        path: "/2.0/kb_invoice/{invoice_id}/kb_reminder/{reminder_id}",
        call: "invoices().delete_reminder",
        summary: "Delete a reminder",
        scopes: &["kb_invoice_edit"],
    },
    Operation {
        id: "v2RMarkAsSentInvoiceReminder",
        method: "POST",
        path: "/2.0/kb_invoice/{invoice_id}/kb_reminder/{reminder_id}/mark_as_sent",
        call: "invoices().mark_reminder_as_sent",
        summary: "Mark reminder as sent",
        scopes: &["kb_invoice_edit"],
    },
    Operation {
        id: "v2RMarkAsUnsentInvoiceReminder",
        method: "POST",
        path: "/2.0/kb_invoice/{invoice_id}/kb_reminder/{reminder_id}/mark_as_unsent",
        call: "invoices().mark_reminder_as_unsent",
        summary: "Mark reminder as unsent",
        scopes: &["kb_invoice_edit"],
    },
    Operation {
        id: "v2SendInvoiceReminder",
        method: "POST",
        path: "/2.0/kb_invoice/{invoice_id}/kb_reminder/{reminder_id}/send",
        call: "invoices().send_reminder",
        summary: "Send a reminder",
        scopes: &["kb_invoice_edit"],
    },
    Operation {
        id: "v2ShowInvoiceReminderPDF",
        method: "GET",
        path: "/2.0/kb_invoice/{invoice_id}/kb_reminder/{reminder_id}/pdf",
        call: "invoices().show_reminder_pdf",
        summary: "Show reminder PDF",
        scopes: &["kb_invoice_show"],
    },
    Operation {
        id: "v2ListDocumentSettings",
        method: "GET",
        path: "/2.0/kb_item_setting",
        call: "document_settings().list",
        summary: "Fetch a list of document settings",
        scopes: &["general"],
    },
    Operation {
        id: "v2ListQuotes",
        method: "GET",
        path: "/2.0/kb_offer",
        call: "quotes().list",
        summary: "Fetch a list of quotes",
        scopes: &["kb_offer_show"],
    },
    Operation {
        id: "v2CreateQuote",
        method: "POST",
        path: "/2.0/kb_offer",
        call: "quotes().create",
        summary: "Create quote",
        scopes: &["kb_offer_edit"],
    },
    Operation {
        id: "v2SearchQuotes",
        method: "POST",
        path: "/2.0/kb_offer/search",
        call: "quotes().search",
        summary: "Search quotes",
        scopes: &["kb_offer_show"],
    },
    Operation {
        id: "v2ShowQuote",
        method: "GET",
        path: "/2.0/kb_offer/{quote_id}",
        call: "quotes().show",
        summary: "Fetch a quote",
        scopes: &["kb_offer_show"],
    },
    Operation {
        id: "v2EditQuote",
        method: "POST",
        path: "/2.0/kb_offer/{quote_id}",
        call: "quotes().edit",
        summary: "Edit a quote",
        scopes: &["kb_offer_edit"],
    },
    Operation {
        id: "DeleteQuote",
        method: "DELETE",
        path: "/2.0/kb_offer/{quote_id}",
        call: "quotes().delete",
        summary: "Delete a quote",
        scopes: &["kb_offer_edit"],
    },
    Operation {
        id: "v2IssueQuote",
        method: "POST",
        path: "/2.0/kb_offer/{quote_id}/issue",
        call: "quotes().issue",
        summary: "Issue a quote",
        scopes: &["kb_offer_edit"],
    },
    Operation {
        id: "v2RevertIssueQuote",
        method: "POST",
        path: "/2.0/kb_offer/{quote_id}/revertIssue",
        call: "quotes().revert_issue",
        summary: "Revert issue a quote",
        scopes: &["kb_offer_edit"],
    },
    Operation {
        id: "v2AcceptQuote",
        method: "POST",
        path: "/2.0/kb_offer/{quote_id}/accept",
        call: "quotes().accept",
        summary: "Accept a quote",
        scopes: &["kb_offer_edit"],
    },
    Operation {
        id: "v2DeclineQuote",
        method: "POST",
        path: "/2.0/kb_offer/{quote_id}/reject",
        call: "quotes().decline",
        summary: "Decline a quote",
        scopes: &["kb_offer_edit"],
    },
    Operation {
        id: "v2ReissueQuote",
        method: "POST",
        path: "/2.0/kb_offer/{quote_id}/reissue",
        call: "quotes().reissue",
        summary: "Reissue a quote",
        scopes: &["kb_offer_edit"],
    },
    Operation {
        id: "v2RMarkAsSentQuote",
        method: "POST",
        path: "/2.0/kb_offer/{quote_id}/mark_as_sent",
        call: "quotes().mark_as_sent",
        summary: "Mark quote as sent",
        scopes: &["kb_offer_edit"],
    },
    Operation {
        id: "v2ShowQuotePDF",
        method: "GET",
        path: "/2.0/kb_offer/{quote_id}/pdf",
        call: "quotes().show_pdf",
        summary: "Show PDF",
        scopes: &["kb_offer_show"],
    },
    Operation {
        id: "v2SendQuote",
        method: "POST",
        path: "/2.0/kb_offer/{quote_id}/send",
        call: "quotes().send",
        summary: "Send a quote",
        scopes: &["kb_offer_edit"],
    },
    Operation {
        id: "v2CopyQuote",
        method: "POST",
        path: "/2.0/kb_offer/{quote_id}/copy",
        call: "quotes().copy",
        summary: "Copy a quote",
        scopes: &["kb_offer_edit"],
    },
    Operation {
        id: "v2CreateOrderFromQuote",
        method: "POST",
        path: "/2.0/kb_offer/{quote_id}/order",
        call: "quotes().create_order",
        summary: "Create order from quote",
        scopes: &["kb_offer_edit", "kb_order_edit"],
    },
    Operation {
        id: "v2CreateInvoiceFromQuote",
        method: "POST",
        path: "/2.0/kb_offer/{quote_id}/invoice",
        call: "quotes().create_invoice",
        summary: "Create invoice from quote",
        scopes: &["kb_invoice_edit", "kb_offer_edit"],
    },
    Operation {
        id: "v2ListOrders",
        method: "GET",
        path: "/2.0/kb_order",
        call: "orders().list",
        summary: "Fetch a list of orders",
        scopes: &["kb_order_show"],
    },
    Operation {
        id: "v2CreateOrder",
        method: "POST",
        path: "/2.0/kb_order",
        call: "orders().create",
        summary: "Create order",
        scopes: &["kb_order_edit"],
    },
    Operation {
        id: "v2SearchOrders",
        method: "POST",
        path: "/2.0/kb_order/search",
        call: "orders().search",
        summary: "Search orders",
        scopes: &["kb_order_show"],
    },
    Operation {
        id: "v2ShowOrder",
        method: "GET",
        path: "/2.0/kb_order/{order_id}",
        call: "orders().show",
        summary: "Fetch an order",
        scopes: &["kb_order_show"],
    },
    Operation {
        id: "v2EditOrder",
        method: "POST",
        path: "/2.0/kb_order/{order_id}",
        call: "orders().edit",
        summary: "Edit an order",
        scopes: &["kb_order_edit"],
    },
    Operation {
        id: "DeleteOrder",
        method: "DELETE",
        path: "/2.0/kb_order/{order_id}",
        call: "orders().delete",
        summary: "Delete an order",
        scopes: &["kb_order_edit"],
    },
    Operation {
        id: "v2CreateDeliveryFromOrder",
        method: "POST",
        path: "/2.0/kb_order/{order_id}/delivery",
        call: "orders().create_delivery",
        summary: "Create delivery from order",
        scopes: &["kb_delivery_edit", "kb_order_edit"],
    },
    Operation {
        id: "v2CreateInvoiceFromOrder",
        method: "POST",
        path: "/2.0/kb_order/{order_id}/invoice",
        call: "orders().create_invoice",
        summary: "Create invoice from order",
        scopes: &["kb_invoice_edit", "kb_order_edit"],
    },
    Operation {
        id: "v2ShowOrderPDF",
        method: "GET",
        path: "/2.0/kb_order/{order_id}/pdf",
        call: "orders().show_pdf",
        summary: "Show PDF",
        scopes: &["kb_order_show"],
    },
    Operation {
        id: "v2ShowOrderRepetition",
        method: "GET",
        path: "/2.0/kb_order/{order_id}/repetition",
        call: "orders().show_repetition",
        summary: "Show repetition",
        scopes: &["kb_order_show"],
    },
    Operation {
        id: "v2EditOrderRepetition",
        method: "POST",
        path: "/2.0/kb_order/{order_id}/repetition",
        call: "orders().edit_repetition",
        summary: "Edit a repetition",
        scopes: &["kb_order_edit"],
    },
    Operation {
        id: "DeleteOrderRepetition",
        method: "DELETE",
        path: "/2.0/kb_order/{order_id}/repetition",
        call: "orders().delete_repetition",
        summary: "Delete a repetition",
        scopes: &["kb_order_edit"],
    },
    Operation {
        id: "v2ListComments",
        method: "GET",
        path: "/2.0/{kb_document_type}/{document_id}/comment",
        call: "comments().list",
        summary: "Fetch a list of comments",
        scopes: &["kb_invoice_show", "kb_offer_show", "kb_order_show"],
    },
    Operation {
        id: "v2CreateComment",
        method: "POST",
        path: "/2.0/{kb_document_type}/{document_id}/comment",
        call: "comments().create",
        summary: "Create a comment",
        scopes: &["kb_invoice_edit", "kb_offer_edit", "kb_order_edit"],
    },
    Operation {
        id: "v2ShowComment",
        method: "GET",
        path: "/2.0/{kb_document_type}/{document_id}/comment/{comment_id}",
        call: "comments().show",
        summary: "Fetch a comment",
        scopes: &["kb_invoice_show", "kb_offer_show", "kb_order_show"],
    },
    Operation {
        id: "v2ListItemPositions",
        method: "GET",
        path: "/2.0/{kb_document_type}/{document_id}/kb_position_article",
        call: "item_positions().list",
        summary: "Fetch a list of item positions",
        scopes: &["kb_invoice_show", "kb_offer_show", "kb_order_show"],
    },
    Operation {
        id: "v2CreateItemPosition",
        method: "POST",
        path: "/2.0/{kb_document_type}/{document_id}/kb_position_article",
        call: "item_positions().create",
        summary: "Create an item position",
        scopes: &["kb_invoice_edit", "kb_offer_edit", "kb_order_edit"],
    },
    Operation {
        id: "v2ShowItemPosition",
        method: "GET",
        path: "/2.0/{kb_document_type}/{document_id}/kb_position_article/{position_id}",
        call: "item_positions().show",
        summary: "Fetch an item position",
        scopes: &["kb_invoice_show", "kb_offer_show", "kb_order_show"],
    },
    Operation {
        id: "v2EditItemPosition",
        method: "POST",
        path: "/2.0/{kb_document_type}/{document_id}/kb_position_article/{position_id}",
        call: "item_positions().edit",
        summary: "Edit an item position",
        scopes: &["kb_invoice_show", "kb_offer_show", "kb_order_show"],
    },
    Operation {
        id: "v2DeleteItemPosition",
        method: "DELETE",
        path: "/2.0/{kb_document_type}/{document_id}/kb_position_article/{position_id}",
        call: "item_positions().delete",
        summary: "Delete a item position",
        scopes: &["kb_invoice_show", "kb_offer_show", "kb_order_show"],
    },
    Operation {
        id: "v2ListDefaultPositions",
        method: "GET",
        path: "/2.0/{kb_document_type}/{document_id}/kb_position_custom",
        call: "default_positions().list",
        summary: "Fetch a list of default positions",
        scopes: &["kb_invoice_show", "kb_offer_show", "kb_order_show"],
    },
    Operation {
        id: "v2CreateDefaultPosition",
        method: "POST",
        path: "/2.0/{kb_document_type}/{document_id}/kb_position_custom",
        call: "default_positions().create",
        summary: "Create a default position",
        scopes: &["kb_invoice_edit", "kb_offer_edit", "kb_order_edit"],
    },
    Operation {
        id: "v2ShowDefaultPosition",
        method: "GET",
        path: "/2.0/{kb_document_type}/{document_id}/kb_position_custom/{position_id}",
        call: "default_positions().show",
        summary: "Fetch a default position",
        scopes: &["kb_invoice_show", "kb_offer_show", "kb_order_show"],
    },
    Operation {
        id: "v2EditDefaultPosition",
        method: "POST",
        path: "/2.0/{kb_document_type}/{document_id}/kb_position_custom/{position_id}",
        call: "default_positions().edit",
        summary: "Edit a default position",
        scopes: &["kb_invoice_show", "kb_offer_show", "kb_order_show"],
    },
    Operation {
        id: "v2DeleteDefaultPosition",
        method: "DELETE",
        path: "/2.0/{kb_document_type}/{document_id}/kb_position_custom/{position_id}",
        call: "default_positions().delete",
        summary: "Delete a default position",
        scopes: &["kb_invoice_show", "kb_offer_show", "kb_order_show"],
    },
    Operation {
        id: "v2ListDiscountPositions",
        method: "GET",
        path: "/2.0/{kb_document_type}/{document_id}/kb_position_discount",
        call: "discount_positions().list",
        summary: "Fetch a list of discount positions",
        scopes: &["kb_invoice_show", "kb_offer_show", "kb_order_show"],
    },
    Operation {
        id: "v2CreateDiscountPosition",
        method: "POST",
        path: "/2.0/{kb_document_type}/{document_id}/kb_position_discount",
        call: "discount_positions().create",
        summary: "Create a discount position",
        scopes: &["kb_invoice_edit", "kb_offer_edit", "kb_order_edit"],
    },
    Operation {
        id: "v2ShowDiscountPosition",
        method: "GET",
        path: "/2.0/{kb_document_type}/{document_id}/kb_position_discount/{position_id}",
        call: "discount_positions().show",
        summary: "Fetch a discount position",
        scopes: &["kb_invoice_show", "kb_offer_show", "kb_order_show"],
    },
    Operation {
        id: "v2EditDiscountPosition",
        method: "POST",
        path: "/2.0/{kb_document_type}/{document_id}/kb_position_discount/{position_id}",
        call: "discount_positions().edit",
        summary: "Edit a discount position",
        scopes: &["kb_invoice_show", "kb_offer_show", "kb_order_show"],
    },
    Operation {
        id: "v2DeleteDiscountPosition",
        method: "DELETE",
        path: "/2.0/{kb_document_type}/{document_id}/kb_position_discount/{position_id}",
        call: "discount_positions().delete",
        summary: "Delete a discount position",
        scopes: &["kb_invoice_show", "kb_offer_show", "kb_order_show"],
    },
    Operation {
        id: "v2ListPagebreakPositions",
        method: "GET",
        path: "/2.0/{kb_document_type}/{document_id}/kb_position_pagebreak",
        call: "pagebreak_positions().list",
        summary: "Fetch a list of pagebreak positions",
        scopes: &["kb_invoice_show", "kb_offer_show", "kb_order_show"],
    },
    Operation {
        id: "v2CreatePagebreakPosition",
        method: "POST",
        path: "/2.0/{kb_document_type}/{document_id}/kb_position_pagebreak",
        call: "pagebreak_positions().create",
        summary: "Create a pagebreak position",
        scopes: &["kb_invoice_edit", "kb_offer_edit", "kb_order_edit"],
    },
    Operation {
        id: "v2ShowPagebreakPosition",
        method: "GET",
        path: "/2.0/{kb_document_type}/{document_id}/kb_position_pagebreak/{position_id}",
        call: "pagebreak_positions().show",
        summary: "Fetch a pagebreak position",
        scopes: &["kb_invoice_show", "kb_offer_show", "kb_order_show"],
    },
    Operation {
        id: "v2EditPagebreakPosition",
        method: "POST",
        path: "/2.0/{kb_document_type}/{document_id}/kb_position_pagebreak/{position_id}",
        call: "pagebreak_positions().edit",
        summary: "Edit a pagebreak position",
        scopes: &["kb_invoice_show", "kb_offer_show", "kb_order_show"],
    },
    Operation {
        id: "v2DeletePagebreakPosition",
        method: "DELETE",
        path: "/2.0/{kb_document_type}/{document_id}/kb_position_pagebreak/{position_id}",
        call: "pagebreak_positions().delete",
        summary: "Delete a pagebreak position",
        scopes: &["kb_invoice_show", "kb_offer_show", "kb_order_show"],
    },
    Operation {
        id: "v2ListSubpositionPositions",
        method: "GET",
        path: "/2.0/{kb_document_type}/{document_id}/kb_position_subposition",
        call: "sub_positions().list",
        summary: "Fetch a list of sub positions",
        scopes: &["kb_invoice_show", "kb_offer_show", "kb_order_show"],
    },
    Operation {
        id: "v2CreateSubpositionPosition",
        method: "POST",
        path: "/2.0/{kb_document_type}/{document_id}/kb_position_subposition",
        call: "sub_positions().create",
        summary: "Create a sub position",
        scopes: &["kb_invoice_edit", "kb_offer_edit", "kb_order_edit"],
    },
    Operation {
        id: "v2ShowSubpositionPosition",
        method: "GET",
        path: "/2.0/{kb_document_type}/{document_id}/kb_position_subposition/{position_id}",
        call: "sub_positions().show",
        summary: "Fetch a sub position",
        scopes: &["kb_invoice_show", "kb_offer_show", "kb_order_show"],
    },
    Operation {
        id: "v2EditSubpositionPosition",
        method: "POST",
        path: "/2.0/{kb_document_type}/{document_id}/kb_position_subposition/{position_id}",
        call: "sub_positions().edit",
        summary: "Edit a sub position",
        scopes: &["kb_invoice_show", "kb_offer_show", "kb_order_show"],
    },
    Operation {
        id: "v2DeleteSubpositionPosition",
        method: "DELETE",
        path: "/2.0/{kb_document_type}/{document_id}/kb_position_subposition/{position_id}",
        call: "sub_positions().delete",
        summary: "Delete a sub position",
        scopes: &["kb_invoice_show", "kb_offer_show", "kb_order_show"],
    },
    Operation {
        id: "v2ListSubtotalPositions",
        method: "GET",
        path: "/2.0/{kb_document_type}/{document_id}/kb_position_subtotal",
        call: "subtotal_positions().list",
        summary: "Fetch a list of subtotal positions",
        scopes: &["kb_invoice_show", "kb_offer_show", "kb_order_show"],
    },
    Operation {
        id: "v2CreateSubtotalPosition",
        method: "POST",
        path: "/2.0/{kb_document_type}/{document_id}/kb_position_subtotal",
        call: "subtotal_positions().create",
        summary: "Create a subtotal position",
        scopes: &["kb_invoice_edit", "kb_offer_edit", "kb_order_edit"],
    },
    Operation {
        id: "v2ShowSubtotalPosition",
        method: "GET",
        path: "/2.0/{kb_document_type}/{document_id}/kb_position_subtotal/{position_id}",
        call: "subtotal_positions().show",
        summary: "Fetch a subtotal position",
        scopes: &["kb_invoice_show", "kb_offer_show", "kb_order_show"],
    },
    Operation {
        id: "v2EditSubtotalPosition",
        method: "POST",
        path: "/2.0/{kb_document_type}/{document_id}/kb_position_subtotal/{position_id}",
        call: "subtotal_positions().edit",
        summary: "Edit a subtotal position",
        scopes: &["kb_invoice_show", "kb_offer_show", "kb_order_show"],
    },
    Operation {
        id: "v2DeleteSubtotalPosition",
        method: "DELETE",
        path: "/2.0/{kb_document_type}/{document_id}/kb_position_subtotal/{position_id}",
        call: "subtotal_positions().delete",
        summary: "Delete a subtotal position",
        scopes: &["kb_invoice_show", "kb_offer_show", "kb_order_show"],
    },
    Operation {
        id: "v2ListTextPositions",
        method: "GET",
        path: "/2.0/{kb_document_type}/{document_id}/kb_position_text",
        call: "text_positions().list",
        summary: "Fetch a list of text positions",
        scopes: &["kb_invoice_show", "kb_offer_show", "kb_order_show"],
    },
    Operation {
        id: "v2CreateTextPosition",
        method: "POST",
        path: "/2.0/{kb_document_type}/{document_id}/kb_position_text",
        call: "text_positions().create",
        summary: "Create a text position",
        scopes: &["kb_invoice_edit", "kb_offer_edit", "kb_order_edit"],
    },
    Operation {
        id: "v2ShowTextPosition",
        method: "GET",
        path: "/2.0/{kb_document_type}/{document_id}/kb_position_text/{position_id}",
        call: "text_positions().show",
        summary: "Fetch a text position",
        scopes: &["kb_invoice_show", "kb_offer_show", "kb_order_show"],
    },
    Operation {
        id: "v2EditTextPosition",
        method: "POST",
        path: "/2.0/{kb_document_type}/{document_id}/kb_position_text/{position_id}",
        call: "text_positions().edit",
        summary: "Edit a text position",
        scopes: &["kb_invoice_show", "kb_offer_show", "kb_order_show"],
    },
    Operation {
        id: "v2DeleteTextPosition",
        method: "DELETE",
        path: "/2.0/{kb_document_type}/{document_id}/kb_position_text/{position_id}",
        call: "text_positions().delete",
        summary: "Delete a text position",
        scopes: &["kb_invoice_show", "kb_offer_show", "kb_order_show"],
    },
    Operation {
        id: "v2ListLanguages",
        method: "GET",
        path: "/2.0/language",
        call: "languages().list",
        summary: "Fetch a list of languages",
        scopes: &["general"],
    },
    Operation {
        id: "v2SearchLanguages",
        method: "POST",
        path: "/2.0/language/search",
        call: "languages().search",
        summary: "Search languages",
        scopes: &["general"],
    },
    Operation {
        id: "v2ListProjects",
        method: "GET",
        path: "/2.0/pr_project",
        call: "projects().list",
        summary: "Fetch a list of projects",
        scopes: &["project_show"],
    },
    Operation {
        id: "v2CreateProject",
        method: "POST",
        path: "/2.0/pr_project",
        call: "projects().create",
        summary: "Create project",
        scopes: &["project_edit"],
    },
    Operation {
        id: "v2SearchProjects",
        method: "POST",
        path: "/2.0/pr_project/search",
        call: "projects().search",
        summary: "Search projects",
        scopes: &["project_show"],
    },
    Operation {
        id: "v2ShowProject",
        method: "GET",
        path: "/2.0/pr_project/{project_id}",
        call: "projects().show",
        summary: "Fetch a project",
        scopes: &["project_show"],
    },
    Operation {
        id: "v2EditProject",
        method: "POST",
        path: "/2.0/pr_project/{project_id}",
        call: "projects().edit",
        summary: "Edit a project",
        scopes: &["project_edit"],
    },
    Operation {
        id: "DeleteProject",
        method: "DELETE",
        path: "/2.0/pr_project/{project_id}",
        call: "projects().delete",
        summary: "Delete a project",
        scopes: &["project_edit"],
    },
    Operation {
        id: "v2ArchiveProject",
        method: "POST",
        path: "/2.0/pr_project/{project_id}/archive",
        call: "projects().archive",
        summary: "Archive a project",
        scopes: &["project_edit"],
    },
    Operation {
        id: "v2UnarchiveProject",
        method: "POST",
        path: "/2.0/pr_project/{project_id}/reactivate",
        call: "projects().unarchive",
        summary: "Unarchive a project",
        scopes: &["project_edit"],
    },
    Operation {
        id: "v2ListProjectStatus",
        method: "GET",
        path: "/2.0/pr_project_state",
        call: "projects().list_status",
        summary: "Project status",
        scopes: &["general"],
    },
    Operation {
        id: "v2ListProjectType",
        method: "GET",
        path: "/2.0/pr_project_type",
        call: "projects().list_type",
        summary: "Project types",
        scopes: &["general"],
    },
    Operation {
        id: "ListMilestones",
        method: "GET",
        path: "/3.0/projects/{project_id}/milestones",
        call: "projects().list_milestones",
        summary: "Fetch a list of milestones",
        scopes: &["project_show"],
    },
    Operation {
        id: "CreateMilestone",
        method: "POST",
        path: "/3.0/projects/{project_id}/milestones",
        call: "projects().create_milestone",
        summary: "Create milestone",
        scopes: &["project_edit"],
    },
    Operation {
        id: "ShowMilestone",
        method: "GET",
        path: "/3.0/projects/{project_id}/milestones/{milestone_id}",
        call: "projects().show_milestone",
        summary: "Fetch a milestone",
        scopes: &["project_show"],
    },
    Operation {
        id: "EditMilestone",
        method: "POST",
        path: "/3.0/projects/{project_id}/milestones/{milestone_id}",
        call: "projects().edit_milestone",
        summary: "Edit a milestone",
        scopes: &["project_edit"],
    },
    Operation {
        id: "DeleteMilestone",
        method: "DELETE",
        path: "/3.0/projects/{project_id}/milestones/{milestone_id}",
        call: "projects().delete_milestone",
        summary: "Delete a milestone",
        scopes: &["project_edit"],
    },
    Operation {
        id: "ListWorkPackages",
        method: "GET",
        path: "/3.0/projects/{project_id}/packages",
        call: "projects().list_work_packages",
        summary: "Fetch a list of work packages",
        scopes: &["project_show"],
    },
    Operation {
        id: "CreateWorkPackage",
        method: "POST",
        path: "/3.0/projects/{project_id}/packages",
        call: "projects().create_work_package",
        summary: "Create work package",
        scopes: &["project_edit"],
    },
    Operation {
        id: "ShowWorkPackage",
        method: "GET",
        path: "/3.0/projects/{project_id}/packages/{package_id}",
        call: "projects().show_work_package",
        summary: "Fetch a work package",
        scopes: &["project_show"],
    },
    Operation {
        id: "EditWorkPackage",
        method: "PATCH",
        path: "/3.0/projects/{project_id}/packages/{package_id}",
        call: "projects().edit_work_package",
        summary: "Edit a work package",
        scopes: &["project_edit"],
    },
    Operation {
        id: "DeleteWorkPackage",
        method: "DELETE",
        path: "/3.0/projects/{project_id}/packages/{package_id}",
        call: "projects().delete_work_package",
        summary: "Delete a work package",
        scopes: &["project_edit"],
    },
    Operation {
        id: "v2ListNotes",
        method: "GET",
        path: "/2.0/note",
        call: "notes().list",
        summary: "Fetch a list of notes",
        scopes: &["note_show"],
    },
    Operation {
        id: "v2CreateNote",
        method: "POST",
        path: "/2.0/note",
        call: "notes().create",
        summary: "Create note",
        scopes: &["note_edit"],
    },
    Operation {
        id: "v2SearchNotes",
        method: "POST",
        path: "/2.0/note/search",
        call: "notes().search",
        summary: "Search notes",
        scopes: &["note_show"],
    },
    Operation {
        id: "v2ShowNote",
        method: "GET",
        path: "/2.0/note/{note_id}",
        call: "notes().show",
        summary: "Fetch a note",
        scopes: &["note_show"],
    },
    Operation {
        id: "v2EditNote",
        method: "POST",
        path: "/2.0/note/{note_id}",
        call: "notes().edit",
        summary: "Edit a note",
        scopes: &["note_edit"],
    },
    Operation {
        id: "DeleteNote",
        method: "DELETE",
        path: "/2.0/note/{note_id}",
        call: "notes().delete",
        summary: "Delete a note",
        scopes: &["note_edit"],
    },
    Operation {
        id: "v2ListPaymentTypes",
        method: "GET",
        path: "/2.0/payment_type",
        call: "payment_types().list",
        summary: "Fetch a list of payment types",
        scopes: &["general"],
    },
    Operation {
        id: "v2SearchPaymentTypes",
        method: "POST",
        path: "/2.0/payment_type/search",
        call: "payment_types().search",
        summary: "Search payment types",
        scopes: &["general"],
    },
    Operation {
        id: "v2ListSalutations",
        method: "GET",
        path: "/2.0/salutation",
        call: "salutations().list",
        summary: "Fetch a list of salutations",
        scopes: &["general"],
    },
    Operation {
        id: "v2CreateSalutation",
        method: "POST",
        path: "/2.0/salutation",
        call: "salutations().create",
        summary: "Create salutation",
        scopes: &["general"],
    },
    Operation {
        id: "v2SearchSalutations",
        method: "POST",
        path: "/2.0/salutation/search",
        call: "salutations().search",
        summary: "Search salutations",
        scopes: &["general"],
    },
    Operation {
        id: "v2ShowSalutation",
        method: "GET",
        path: "/2.0/salutation/{salutation_id}",
        call: "salutations().show",
        summary: "Fetch a salutation",
        scopes: &["general"],
    },
    Operation {
        id: "v2EditSalutation",
        method: "POST",
        path: "/2.0/salutation/{salutation_id}",
        call: "salutations().edit",
        summary: "Edit a salutation",
        scopes: &["general"],
    },
    Operation {
        id: "v2DeleteSalutation",
        method: "DELETE",
        path: "/2.0/salutation/{salutation_id}",
        call: "salutations().delete",
        summary: "Delete a salutation",
        scopes: &["general"],
    },
    Operation {
        id: "v2ListStockLocations",
        method: "GET",
        path: "/2.0/stock",
        call: "stock_locations().list",
        summary: "Fetch a list of stock locations",
        scopes: &["stock_edit"],
    },
    Operation {
        id: "v2SearchStockLocations",
        method: "POST",
        path: "/2.0/stock/search",
        call: "stock_locations().search",
        summary: "Search stock locations",
        scopes: &["stock_edit"],
    },
    Operation {
        id: "v2ListStockAreas",
        method: "GET",
        path: "/2.0/stock_place",
        call: "stock_areas().list",
        summary: "Fetch a list of stock areas",
        scopes: &["stock_edit"],
    },
    Operation {
        id: "v2SearchStockAreas",
        method: "POST",
        path: "/2.0/stock_place/search",
        call: "stock_areas().search",
        summary: "Search stock areas",
        scopes: &["stock_edit"],
    },
    Operation {
        id: "v2ListTasks",
        method: "GET",
        path: "/2.0/task",
        call: "tasks().list",
        summary: "Fetch a list of tasks",
        scopes: &["task_show"],
    },
    Operation {
        id: "v2CreateTask",
        method: "POST",
        path: "/2.0/task",
        call: "tasks().create",
        summary: "Create task",
        scopes: &["task_edit"],
    },
    Operation {
        id: "v2SearchTasks",
        method: "POST",
        path: "/2.0/task/search",
        call: "tasks().search",
        summary: "Search tasks",
        scopes: &["task_show"],
    },
    Operation {
        id: "v2ShowTask",
        method: "GET",
        path: "/2.0/task/{task_id}",
        call: "tasks().show",
        summary: "Fetch a task",
        scopes: &["task_show"],
    },
    Operation {
        id: "v2EditTask",
        method: "POST",
        path: "/2.0/task/{task_id}",
        call: "tasks().edit",
        summary: "Edit a task",
        scopes: &["task_show"],
    },
    Operation {
        id: "DeleteTask",
        method: "DELETE",
        path: "/2.0/task/{task_id}",
        call: "tasks().delete",
        summary: "Delete a task",
        scopes: &["task_edit"],
    },
    Operation {
        id: "v2ListTaskPriorities",
        method: "GET",
        path: "/2.0/todo_priority",
        call: "tasks().list_priorities",
        summary: "Task priorities",
        scopes: &["task_show"],
    },
    Operation {
        id: "v2ListTaskStatus",
        method: "GET",
        path: "/2.0/todo_status",
        call: "tasks().list_status",
        summary: "Task status",
        scopes: &["task_show"],
    },
    Operation {
        id: "v2ListTimesheets",
        method: "GET",
        path: "/2.0/timesheet",
        call: "timesheets().list",
        summary: "Fetch a list of timesheets",
        scopes: &["monitoring_show"],
    },
    Operation {
        id: "v2CreateTimesheet",
        method: "POST",
        path: "/2.0/timesheet",
        call: "timesheets().create",
        summary: "Create timesheet",
        scopes: &["monitoring_edit"],
    },
    Operation {
        id: "v2SearchTimesheets",
        method: "POST",
        path: "/2.0/timesheet/search",
        call: "timesheets().search",
        summary: "Search timesheets",
        scopes: &["monitoring_show"],
    },
    Operation {
        id: "v2ShowTimesheet",
        method: "GET",
        path: "/2.0/timesheet/{timesheet_id}",
        call: "timesheets().show",
        summary: "Fetch a timesheet",
        scopes: &["monitoring_show"],
    },
    Operation {
        id: "v2EditTimesheet",
        method: "POST",
        path: "/2.0/timesheet/{timesheet_id}",
        call: "timesheets().edit",
        summary: "Edit a timesheet",
        scopes: &["monitoring_edit"],
    },
    Operation {
        id: "DeleteTimesheet",
        method: "DELETE",
        path: "/2.0/timesheet/{timesheet_id}",
        call: "timesheets().delete",
        summary: "Delete a timesheet",
        scopes: &["monitoring_edit"],
    },
    Operation {
        id: "v2ListTimeSheetStatus",
        method: "GET",
        path: "/2.0/timesheet_status",
        call: "timesheets().list_status",
        summary: "Timesheet status",
        scopes: &["general"],
    },
    Operation {
        id: "v2ListTitles",
        method: "GET",
        path: "/2.0/title",
        call: "titles().list",
        summary: "Fetch a list of titles",
        scopes: &["general"],
    },
    Operation {
        id: "v2CreateTitle",
        method: "POST",
        path: "/2.0/title",
        call: "titles().create",
        summary: "Create title",
        scopes: &["general"],
    },
    Operation {
        id: "v2SearchTitles",
        method: "POST",
        path: "/2.0/title/search",
        call: "titles().search",
        summary: "Search titles",
        scopes: &["general"],
    },
    Operation {
        id: "v2ShowTitle",
        method: "GET",
        path: "/2.0/title/{title_id}",
        call: "titles().show",
        summary: "Fetch a title",
        scopes: &["general"],
    },
    Operation {
        id: "v2EditTitle",
        method: "POST",
        path: "/2.0/title/{title_id}",
        call: "titles().edit",
        summary: "Edit a title",
        scopes: &["general"],
    },
    Operation {
        id: "v2DeleteTitle",
        method: "DELETE",
        path: "/2.0/title/{title_id}",
        call: "titles().delete",
        summary: "Delete a title",
        scopes: &["general"],
    },
    Operation {
        id: "v2ListUnits",
        method: "GET",
        path: "/2.0/unit",
        call: "units().list",
        summary: "Fetch a list of units",
        scopes: &["general"],
    },
    Operation {
        id: "v2CreateUnit",
        method: "POST",
        path: "/2.0/unit",
        call: "units().create",
        summary: "Create unit",
        scopes: &["general"],
    },
    Operation {
        id: "v2SearchUnits",
        method: "POST",
        path: "/2.0/unit/search",
        call: "units().search",
        summary: "Search units",
        scopes: &["general"],
    },
    Operation {
        id: "v2ShowUnit",
        method: "GET",
        path: "/2.0/unit/{unit_id}",
        call: "units().show",
        summary: "Fetch a unit",
        scopes: &["general"],
    },
    Operation {
        id: "v2EditUnit",
        method: "POST",
        path: "/2.0/unit/{unit_id}",
        call: "units().edit",
        summary: "Edit a unit",
        scopes: &["general"],
    },
    Operation {
        id: "v2DeleteUnit",
        method: "DELETE",
        path: "/2.0/unit/{unit_id}",
        call: "units().delete",
        summary: "Delete a unit",
        scopes: &["general"],
    },
    Operation {
        id: "ListBusinessYears",
        method: "GET",
        path: "/3.0/accounting/business_years",
        call: "business_years().list",
        summary: "Fetch a list of business years",
        scopes: &[],
    },
    Operation {
        id: "ShowBusinessYear",
        method: "GET",
        path: "/3.0/accounting/business_years/{business_year_id}",
        call: "business_years().show",
        summary: "Fetch a business year",
        scopes: &[],
    },
    Operation {
        id: "ListCalendarYears",
        method: "GET",
        path: "/3.0/accounting/calendar_years",
        call: "calendar_years().list",
        summary: "Fetch a list of calendar years",
        scopes: &[],
    },
    Operation {
        id: "CreateCalendarYear",
        method: "POST",
        path: "/3.0/accounting/calendar_years",
        call: "calendar_years().create",
        summary: "Create calendar year.",
        scopes: &[],
    },
    Operation {
        id: "SearchCalendarYears",
        method: "POST",
        path: "/3.0/accounting/calendar_years/search",
        call: "calendar_years().search",
        summary: "Search calendar years",
        scopes: &[],
    },
    Operation {
        id: "ShowCalendarYear",
        method: "GET",
        path: "/3.0/accounting/calendar_years/{calendar_year_id}",
        call: "calendar_years().show",
        summary: "Fetch a calendar year",
        scopes: &[],
    },
    Operation {
        id: "ListJournalEntries",
        method: "GET",
        path: "/3.0/accounting/journal",
        call: "reports().list_journal_entries",
        summary: "Journal",
        scopes: &["accounting"],
    },
    Operation {
        id: "ListManualEntries",
        method: "GET",
        path: "/3.0/accounting/manual_entries",
        call: "manual_entries().list",
        summary: "Fetch a list of manual entries",
        scopes: &["accounting"],
    },
    Operation {
        id: "CreateManualEntry",
        method: "POST",
        path: "/3.0/accounting/manual_entries",
        call: "manual_entries().create",
        summary: "Create manual entry",
        scopes: &["accounting"],
    },
    Operation {
        id: "UpdateManualEntry",
        method: "PUT",
        path: "/3.0/accounting/manual_entries/{manual_entry_id}",
        call: "manual_entries().update",
        summary: "Update manual entry",
        scopes: &["accounting"],
    },
    Operation {
        id: "DeleteManualEntry",
        method: "DELETE",
        path: "/3.0/accounting/manual_entries/{manual_entry_id}",
        call: "manual_entries().delete",
        summary: "Delete manual entry",
        scopes: &[],
    },
    Operation {
        id: "GetNextReferenceNumber",
        method: "GET",
        path: "/3.0/accounting/manual_entries/next_ref_nr",
        call: "manual_entries().get_next_reference_number",
        summary: "Get next reference number",
        scopes: &["accounting"],
    },
    Operation {
        id: "ListManualEntryFiles",
        method: "GET",
        path: "/3.0/accounting/manual_entries/{manual_entry_id}/entries/{entry_id}/files",
        call: "manual_entries().list_files",
        summary: "Fetch files of manual entry line",
        scopes: &[],
    },
    Operation {
        id: "UploadManualEntryFile",
        method: "POST",
        path: "/3.0/accounting/manual_entries/{manual_entry_id}/entries/{entry_id}/files",
        call: "manual_entries().upload_file",
        summary: "Add file to manual entry line",
        scopes: &[],
    },
    Operation {
        id: "ShowManualEntryFile",
        method: "GET",
        path: "/3.0/accounting/manual_entries/{manual_entry_id}/entries/{entry_id}/files/{file_id}",
        call: "manual_entries().show_file",
        summary: "Fetch file of manual entry line",
        scopes: &[],
    },
    Operation {
        id: "DeleteManualEntryFile",
        method: "DELETE",
        path: "/3.0/accounting/manual_entries/{manual_entry_id}/entries/{entry_id}/files/{file_id}",
        call: "manual_entries().delete_file",
        summary: "Delete connection between file and manual entry line",
        scopes: &[],
    },
    Operation {
        id: "ListManualCompoundEntryFiles",
        method: "GET",
        path: "/3.0/accounting/manual_entries/{manual_entry_id}/files",
        call: "manual_entries().list_compound_files",
        summary: "Fetch files of manual compound entry",
        scopes: &[],
    },
    Operation {
        id: "UploadManualCompoundEntryFile",
        method: "POST",
        path: "/3.0/accounting/manual_entries/{manual_entry_id}/files",
        call: "manual_entries().upload_compound_file",
        summary: "Add file to manual compound entry",
        scopes: &[],
    },
    Operation {
        id: "ShowManualCompoundEntryFile",
        method: "GET",
        path: "/3.0/accounting/manual_entries/{manual_entry_id}/files/{file_id}",
        call: "manual_entries().show_compound_file",
        summary: "Fetch file of manual compound entry",
        scopes: &[],
    },
    Operation {
        id: "DeleteManualCompoundEntryFile",
        method: "DELETE",
        path: "/3.0/accounting/manual_entries/{manual_entry_id}/files/{file_id}",
        call: "manual_entries().delete_compound_file",
        summary: "Delete connection between file and manual compound entry",
        scopes: &[],
    },
    Operation {
        id: "ListVatPeriods",
        method: "GET",
        path: "/3.0/accounting/vat_periods",
        call: "vat_periods().list",
        summary: "Fetch a list of vat periods",
        scopes: &[],
    },
    Operation {
        id: "ShowVatPeriod",
        method: "GET",
        path: "/3.0/accounting/vat_periods/{vat_period_id}",
        call: "vat_periods().show",
        summary: "Fetch a vat period",
        scopes: &[],
    },
    Operation {
        id: "ListBankAccounts",
        method: "GET",
        path: "/3.0/banking/accounts",
        call: "bank_accounts().list",
        summary: "Fetch a list of bank accounts",
        scopes: &["bank_account_show"],
    },
    Operation {
        id: "ShowBankAccount",
        method: "GET",
        path: "/3.0/banking/accounts/{bank_account_id}",
        call: "bank_accounts().show",
        summary: "Fetch a single bank account",
        scopes: &["bank_account_show"],
    },
    Operation {
        id: "NewFetchAllPayments",
        method: "GET",
        path: "/4.0/banking/payments",
        call: "payments().list",
        summary: "Fetch a list of all payments",
        scopes: &["bank_payment_show"],
    },
    Operation {
        id: "NewCreatePayment",
        method: "POST",
        path: "/4.0/banking/payments",
        call: "payments().create",
        summary: "Create a payment",
        scopes: &["bank_payment_edit"],
    },
    Operation {
        id: "NewGetPayment",
        method: "GET",
        path: "/4.0/banking/payments/{payment_id}",
        call: "payments().show",
        summary: "Get a payment",
        scopes: &["bank_payment_show"],
    },
    Operation {
        id: "NewUpdatePayment",
        method: "PUT",
        path: "/4.0/banking/payments/{payment_id}",
        call: "payments().update",
        summary: "Update a payment",
        scopes: &["bank_payment_edit"],
    },
    Operation {
        id: "NewDeletePayment",
        method: "DELETE",
        path: "/4.0/banking/payments/{payment_id}",
        call: "payments().delete",
        summary: "Delete a payment",
        scopes: &["bank_payment_edit"],
    },
    Operation {
        id: "NewCancelPayment",
        method: "POST",
        path: "/4.0/banking/payments/{payment_id}/cancel",
        call: "payments().cancel",
        summary: "Cancel a payment",
        scopes: &["bank_payment_edit"],
    },
    Operation {
        id: "ListCurrencies",
        method: "GET",
        path: "/3.0/currencies",
        call: "currencies().list",
        summary: "Fetch a list of currencies",
        scopes: &[],
    },
    Operation {
        id: "CreateCurrency",
        method: "POST",
        path: "/3.0/currencies",
        call: "currencies().create",
        summary: "Create a currency",
        scopes: &[],
    },
    Operation {
        id: "ShowCurrency",
        method: "GET",
        path: "/3.0/currencies/{currency_id}",
        call: "currencies().show",
        summary: "Fetch a currency",
        scopes: &[],
    },
    Operation {
        id: "UpdateCurrency",
        method: "PATCH",
        path: "/3.0/currencies/{currency_id}",
        call: "currencies().update",
        summary: "Update a currency",
        scopes: &[],
    },
    Operation {
        id: "DeleteCurrency",
        method: "DELETE",
        path: "/3.0/currencies/{currency_id}",
        call: "currencies().delete",
        summary: "Delete a currency",
        scopes: &[],
    },
    Operation {
        id: "ListExchangeRatesForCurrency",
        method: "GET",
        path: "/3.0/currencies/{currency_id}/exchange_rates",
        call: "currencies().list_exchange_rates",
        summary: "Fetch exchange rates for currencies",
        scopes: &[],
    },
    Operation {
        id: "ListCurrenciesCodes",
        method: "GET",
        path: "/3.0/currencies/codes",
        call: "currencies().list_codes",
        summary: "Fetch all possible currency codes",
        scopes: &[],
    },
    Operation {
        id: "v3ListDocumentTemplate",
        method: "GET",
        path: "/3.0/document_templates",
        call: "document_templates().list",
        summary: "List document templates",
        scopes: &[],
    },
    Operation {
        id: "v3ReadFiles",
        method: "GET",
        path: "/3.0/files",
        call: "files().list",
        summary: "Fetch a list of files",
        scopes: &["file"],
    },
    Operation {
        id: "v3CreateFile",
        method: "POST",
        path: "/3.0/files",
        call: "files().create",
        summary: "Create new file",
        scopes: &["file"],
    },
    Operation {
        id: "v3SearchFile",
        method: "POST",
        path: "/3.0/files/search",
        call: "files().search",
        summary: "Search files",
        scopes: &["file"],
    },
    Operation {
        id: "v3ReadFile",
        method: "GET",
        path: "/3.0/files/{file_id}",
        call: "files().show",
        summary: "Get single file",
        scopes: &["file"],
    },
    Operation {
        id: "v3UpdateFile",
        method: "PATCH",
        path: "/3.0/files/{file_id}",
        call: "files().update",
        summary: "Update existing file",
        scopes: &["file"],
    },
    Operation {
        id: "v3DeleteFile",
        method: "DELETE",
        path: "/3.0/files/{file_id}",
        call: "files().delete",
        summary: "Delete a existing file",
        scopes: &["file"],
    },
    Operation {
        id: "v3DownloadFile",
        method: "GET",
        path: "/3.0/files/{file_id}/download",
        call: "files().download",
        summary: "Download file",
        scopes: &["file"],
    },
    Operation {
        id: "v3PreviewFile",
        method: "GET",
        path: "/3.0/files/{file_id}/preview",
        call: "files().preview",
        summary: "Get file preview",
        scopes: &["file"],
    },
    Operation {
        id: "v3ShowFile",
        method: "GET",
        path: "/3.0/files/{file_id}/usage",
        call: "files().show_usage",
        summary: "Show file usage",
        scopes: &["file"],
    },
    Operation {
        id: "Permissions",
        method: "GET",
        path: "/3.0/permissions",
        call: "permissions().show",
        summary: "Get access information of logged in user",
        scopes: &["general"],
    },
    Operation {
        id: "ListTaxes",
        method: "GET",
        path: "/3.0/taxes",
        call: "taxes().list",
        summary: "Fetch a list of taxes",
        scopes: &[],
    },
    Operation {
        id: "ShowTax",
        method: "GET",
        path: "/3.0/taxes/{tax_id}",
        call: "taxes().show",
        summary: "Fetch a tax",
        scopes: &[],
    },
    Operation {
        id: "DeleteTax",
        method: "DELETE",
        path: "/3.0/taxes/{tax_id}",
        call: "taxes().delete",
        summary: "Delete a tax",
        scopes: &[],
    },
    Operation {
        id: "v3ListUsers",
        method: "GET",
        path: "/3.0/users",
        call: "user_management().list",
        summary: "Fetch a list of users",
        scopes: &["general"],
    },
    Operation {
        id: "v3ShowUser",
        method: "GET",
        path: "/3.0/users/{user_id}",
        call: "user_management().show",
        summary: "Fetch a user",
        scopes: &["general"],
    },
    Operation {
        id: "v3ShowMe",
        method: "GET",
        path: "/3.0/users/me",
        call: "user_management().show_me",
        summary: "Fetch the authenticated user",
        scopes: &["general"],
    },
    Operation {
        id: "v3ListFictionalUsers",
        method: "GET",
        path: "/3.0/fictional_users",
        call: "user_management().list_fictional",
        summary: "Fetch a list of fictional users",
        scopes: &["general"],
    },
    Operation {
        id: "v3CreateFictionalUser",
        method: "POST",
        path: "/3.0/fictional_users",
        call: "user_management().create_fictional",
        summary: "Create a fictional user",
        scopes: &["general"],
    },
    Operation {
        id: "v3ShowFictionalUser",
        method: "GET",
        path: "/3.0/fictional_users/{fictional_user_id}",
        call: "user_management().show_fictional",
        summary: "Fetch a fictional User",
        scopes: &["general"],
    },
    Operation {
        id: "v3UpdateFictionalUser",
        method: "PATCH",
        path: "/3.0/fictional_users/{fictional_user_id}",
        call: "user_management().update_fictional",
        summary: "Update a fictional User",
        scopes: &["general"],
    },
    Operation {
        id: "v3DeleteFictionalUser",
        method: "DELETE",
        path: "/3.0/fictional_users/{fictional_user_id}",
        call: "user_management().delete_fictional",
        summary: "Delete a fictional user",
        scopes: &["general"],
    },
    Operation {
        id: "v3PurchaseOrderList",
        method: "GET",
        path: "/3.0/purchase_orders",
        call: "purchase_orders().list",
        summary: "Fetch a list of purchase orders",
        scopes: &["kb_article_order_show"],
    },
    Operation {
        id: "v3PurchaseOrderCreate",
        method: "POST",
        path: "/3.0/purchase_orders",
        call: "purchase_orders().create",
        summary: "Create a purchase order",
        scopes: &["kb_article_order_edit"],
    },
    Operation {
        id: "v3PurchaseOrderShow",
        method: "GET",
        path: "/3.0/purchase_orders/{purchase_order_id}",
        call: "purchase_orders().show",
        summary: "Fetch a single purchase order",
        scopes: &["kb_article_order_show"],
    },
    Operation {
        id: "v3PurchaseOrderUpdate",
        method: "PUT",
        path: "/3.0/purchase_orders/{purchase_order_id}",
        call: "purchase_orders().update",
        summary: "Update a single purchase order",
        scopes: &["kb_article_order_edit"],
    },
    Operation {
        id: "v3PurchaseOrderDelete",
        method: "DELETE",
        path: "/3.0/purchase_orders/{purchase_order_id}",
        call: "purchase_orders().delete",
        summary: "Delete a purchase order",
        scopes: &["kb_article_order_edit"],
    },
    Operation {
        id: "ApiBillsList_GET",
        method: "GET",
        path: "/4.0/purchase/bills",
        call: "bills().list",
        summary: "Get Bills",
        scopes: &["contact_show", "openid"],
    },
    Operation {
        id: "ApiBills_POST",
        method: "POST",
        path: "/4.0/purchase/bills",
        call: "bills().create",
        summary: "Create new Bill",
        scopes: &["contact_show", "openid"],
    },
    Operation {
        id: "ApiBills_GET",
        method: "GET",
        path: "/4.0/purchase/bills/{id}",
        call: "bills().show",
        summary: "Get Bill",
        scopes: &["contact_show", "openid"],
    },
    Operation {
        id: "ApiBills_PUT",
        method: "PUT",
        path: "/4.0/purchase/bills/{id}",
        call: "bills().update",
        summary: "Update Bill",
        scopes: &["contact_show", "openid"],
    },
    Operation {
        id: "ApiBills_DELETE",
        method: "DELETE",
        path: "/4.0/purchase/bills/{id}",
        call: "bills().delete",
        summary: "Delete Bill",
        scopes: &["contact_show", "openid"],
    },
    Operation {
        id: "ApiBillBookings_PUT",
        method: "PUT",
        path: "/4.0/purchase/bills/{id}/bookings/{status}",
        call: "bills().update_booking_status",
        summary: "Update Bill status",
        scopes: &["contact_show", "openid"],
    },
    Operation {
        id: "ApiBillActions_POST",
        method: "POST",
        path: "/4.0/purchase/bills/{id}/actions",
        call: "bills().run_action",
        summary: "Execute Bill action",
        scopes: &["contact_show", "openid"],
    },
    Operation {
        id: "ApiPurchaseDocumentNumbers_GET",
        method: "GET",
        path: "/4.0/purchase/documentnumbers/bills",
        call: "bills().validate_document_number",
        summary: "Validate whether document number is available or not",
        scopes: &["contact_show", "openid"],
    },
    Operation {
        id: "ApiOutgoingPaymentList_GET",
        method: "GET",
        path: "/4.0/purchase/outgoing-payments",
        call: "outgoing_payment().list",
        summary: "Retrieve Outgoing Payments",
        scopes: &["contact_show", "openid"],
    },
    Operation {
        id: "ApiOutgoingPayment_POST",
        method: "POST",
        path: "/4.0/purchase/outgoing-payments",
        call: "outgoing_payment().create",
        summary: "Create new Outgoing Payment",
        scopes: &["contact_show", "openid"],
    },
    Operation {
        id: "ApiOutgoingPayment_PUT",
        method: "PUT",
        path: "/4.0/purchase/outgoing-payments",
        call: "outgoing_payment().update",
        summary: "Edit Outgoing Payment",
        scopes: &["bank_payment_edit", "contact_show", "openid"],
    },
    Operation {
        id: "ApiOutgoingPayment_GET",
        method: "GET",
        path: "/4.0/purchase/outgoing-payments/{id}",
        call: "outgoing_payment().show",
        summary: "Get Outgoing Payment",
        scopes: &["contact_show", "openid"],
    },
    Operation {
        id: "ApiOutgoingPayment_DELETE",
        method: "DELETE",
        path: "/4.0/purchase/outgoing-payments/{id}",
        call: "outgoing_payment().delete",
        summary: "Delete Outgoing Payment",
        scopes: &["contact_show", "kb_bill_show", "openid"],
    },
    Operation {
        id: "ApiExpensesList_GET",
        method: "GET",
        path: "/4.0/expenses",
        call: "expenses().list",
        summary: "Get Expenses",
        scopes: &["contact_show", "openid"],
    },
    Operation {
        id: "ApiExpenses_POST",
        method: "POST",
        path: "/4.0/expenses",
        call: "expenses().create",
        summary: "Create new Expense",
        scopes: &["contact_show", "openid"],
    },
    Operation {
        id: "ApiExpenses_GET",
        method: "GET",
        path: "/4.0/expenses/{id}",
        call: "expenses().show",
        summary: "Get Expense",
        scopes: &["contact_show", "openid"],
    },
    Operation {
        id: "ApiExpenses_PUT",
        method: "PUT",
        path: "/4.0/expenses/{id}",
        call: "expenses().update",
        summary: "Update Expense",
        scopes: &["contact_show", "openid"],
    },
    Operation {
        id: "ApiExpenses_DELETE",
        method: "DELETE",
        path: "/4.0/expenses/{id}",
        call: "expenses().delete",
        summary: "Delete Expense",
        scopes: &["contact_show", "openid"],
    },
    Operation {
        id: "ApiExpenseBookings_PUT",
        method: "PUT",
        path: "/4.0/expenses/{id}/bookings/{status}",
        call: "expenses().update_booking_status",
        summary: "Update Expense status",
        scopes: &["contact_show", "openid"],
    },
    Operation {
        id: "ApiExpenseActions_POST",
        method: "POST",
        path: "/4.0/expenses/{id}/actions",
        call: "expenses().run_action",
        summary: "Execute Expense action",
        scopes: &["contact_show", "openid"],
    },
    Operation {
        id: "ApiExpenseDocumentNumbers_GET",
        method: "GET",
        path: "/4.0/expenses/documentnumbers",
        call: "expenses().validate_document_number",
        summary: "Validate whether document number is available or not",
        scopes: &["contact_show", "openid"],
    },
    Operation {
        id: "getEmployees",
        method: "GET",
        path: "/4.0/payroll/employees",
        call: "employees().list",
        summary: "Retrieves all active employees",
        scopes: &["payroll_employee_show"],
    },
    Operation {
        id: "createEmployee",
        method: "POST",
        path: "/4.0/payroll/employees",
        call: "employees().create",
        summary: "Create employee",
        scopes: &["payroll_employee_edit"],
    },
    Operation {
        id: "getEmployeeOnDate",
        method: "GET",
        path: "/4.0/payroll/employees/{employeeId}",
        call: "employees().show",
        summary: "Retrieve a single employee on a specific date",
        scopes: &["payroll_employee_show"],
    },
    Operation {
        id: "updateEmployee",
        method: "PATCH",
        path: "/4.0/payroll/employees/{employeeId}",
        call: "employees().update",
        summary: "Update employee",
        scopes: &["payroll_employee_edit"],
    },
    Operation {
        id: "getEmployeeAbsenceInYear",
        method: "GET",
        path: "/4.0/payroll/employees/{employeeId}/absences",
        call: "absences().list",
        summary: "Retrieving absences of employee for given year",
        scopes: &["payroll_absence_show"],
    },
    Operation {
        id: "createAbsenceForEmployee",
        method: "POST",
        path: "/4.0/payroll/employees/{employeeId}/absences",
        call: "absences().create",
        summary: "Create absence for employee",
        scopes: &["payroll_absence_edit"],
    },
    Operation {
        id: "getAbsence",
        method: "GET",
        path: "/4.0/payroll/employees/{employeeId}/absences/{absenceId}",
        call: "absences().show",
        summary: "Retrieving absence for employee with given absence id",
        scopes: &["payroll_absence_show"],
    },
    Operation {
        id: "updateAbsence",
        method: "PUT",
        path: "/4.0/payroll/employees/{employeeId}/absences/{absenceId}",
        call: "absences().update",
        summary: "Updating existing absence",
        scopes: &["payroll_absence_edit"],
    },
    Operation {
        id: "deleteAbsence",
        method: "DELETE",
        path: "/4.0/payroll/employees/{employeeId}/absences/{absenceId}",
        call: "absences().delete",
        summary: "Deleting employee absence with given id",
        scopes: &["payroll_absence_edit"],
    },
    Operation {
        id: "getPdfForEmployeeInMonth",
        method: "GET",
        path: "/4.0/payroll/employees/{employeeId}/paystub-pdf/{year}/{month}",
        call: "documents().download_salary_certificate",
        summary: "Retrieving pdf for employee for given month",
        scopes: &["payroll_paystub_show"],
    },
    Operation {
        id: "downloadPaystubPdf",
        method: "GET",
        path: "/4.0/payroll/employees/{employeeId}/paystub-pdf-download/{year}/{month}",
        call: "documents().download_paystub",
        summary: "Download paystub pdf for employee for given month",
        scopes: &["payroll_paystub_show"],
    },
];
