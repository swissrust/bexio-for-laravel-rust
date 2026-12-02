//! One call for every operation, answered as bexio's description says bexio answers.
//!
//! Written by `tools/generate.py`. Don't edit it by hand.

#![allow(clippy::needless_borrows_for_generic_args)]

use bexio::{Bexio, BexioServiceProvider, Search, Upload};
use laravel::http::client;
use laravel::testing::prelude::*;

fn create() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            (
                "APP_KEY",
                "base64:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=",
            ),
            ("BEXIO_TOKEN", "token"),
        ])
        .with_providers(|providers| {
            providers.add(BexioServiceProvider);
        })
        .create()
}

/// Answers every request with `answer`, and checks afterwards that the right one was sent.
fn answering(answer: &str) -> client::HttpFake {
    client::fake().with(
        "*",
        client::response()
            .header("content-type", "application/json")
            .body(answer.to_owned()),
    )
}

fn sent(http: &client::HttpFake, method: &str, path: &str) {
    http.assert_sent(|request| {
        request.method().as_str() == method
            && request.url().split('?').next().unwrap_or_default()
                == format!("https://api.bexio.com{path}")
            && request.has_header("authorization", "Bearer token")
    });
}

#[allow(unused_imports)]
use Search as _;
#[allow(unused_imports)]
use Upload as _;

#[laravel::test(app = create)]
async fn absences(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering(
        "{\"data\": [{\"reason\": \"Injury\", \"start_date\": \"2024-01-31\", \"end_date\": \"2024-01-31\", \"half_day\": true, \"continued_pay\": 1.5, \"disability\": 1.5, \"paid_hours\": 1.5, \"id\": \"sample\"}]}",
    );
    bexio
        .absences()
        .list("sample", &Default::default())
        .await
        .expect("getEmployeeAbsenceInYear");
    sent(&http, "GET", "/4.0/payroll/employees/sample/absences");
    drop(http);

    let http = answering(
        "{\"reason\": \"Injury\", \"start_date\": \"2024-01-31\", \"end_date\": \"2024-01-31\", \"half_day\": true, \"continued_pay\": 1.5, \"disability\": 1.5, \"paid_hours\": 1.5, \"id\": \"sample\"}",
    );
    bexio
        .absences()
        .create("sample", &Default::default())
        .await
        .expect("createAbsenceForEmployee");
    sent(&http, "POST", "/4.0/payroll/employees/sample/absences");
    drop(http);

    let http = answering(
        "{\"reason\": \"Injury\", \"start_date\": \"2024-01-31\", \"end_date\": \"2024-01-31\", \"half_day\": true, \"continued_pay\": 1.5, \"disability\": 1.5, \"paid_hours\": 1.5, \"id\": \"sample\"}",
    );
    bexio
        .absences()
        .show("sample", "sample")
        .await
        .expect("getAbsence");
    sent(
        &http,
        "GET",
        "/4.0/payroll/employees/sample/absences/sample",
    );
    drop(http);

    let http = answering("null");
    bexio
        .absences()
        .update("sample", "sample", &Default::default())
        .await
        .expect("updateAbsence");
    sent(
        &http,
        "PUT",
        "/4.0/payroll/employees/sample/absences/sample",
    );
    drop(http);

    let http = answering("null");
    bexio
        .absences()
        .delete("sample", "sample")
        .await
        .expect("deleteAbsence");
    sent(
        &http,
        "DELETE",
        "/4.0/payroll/employees/sample/absences/sample",
    );
    drop(http);
}

#[laravel::test(app = create)]
async fn account_groups(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering(
        "[{\"id\": 1, \"uuid\": \"5fe93c8a-b05f-4004-91f5-9177ffd011fd\", \"account_no\": \"1\", \"name\": \"Assets\", \"parent_fibu_account_group_id\": 3, \"is_active\": true, \"is_locked\": false}]",
    );
    bexio
        .account_groups()
        .list(&Default::default())
        .await
        .expect("v2ListAccountGroups");
    sent(&http, "GET", "/2.0/account_groups");
    drop(http);
}

#[laravel::test(app = create)]
async fn accounts(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering(
        "[{\"id\": 1, \"uuid\": \"c7da5b70-2d27-467e-abd9-9c3ac0f83c7d\", \"account_no\": \"3201\", \"name\": \"Gross proceeds credit sales\", \"account_type\": 1, \"tax_id\": 40, \"fibu_account_group_id\": 65, \"is_active\": true, \"is_locked\": false}]",
    );
    bexio
        .accounts()
        .list(&Default::default())
        .await
        .expect("v2ListAccounts");
    sent(&http, "GET", "/2.0/accounts");
    drop(http);

    let http = answering(
        "[{\"id\": 1, \"uuid\": \"c7da5b70-2d27-467e-abd9-9c3ac0f83c7d\", \"account_no\": \"3201\", \"name\": \"Gross proceeds credit sales\", \"account_type\": 1, \"tax_id\": 40, \"fibu_account_group_id\": 65, \"is_active\": true, \"is_locked\": false}]",
    );
    bexio
        .accounts()
        .search(&Search::new().like("name", "sample"), &Default::default())
        .await
        .expect("v2SearchAccounts");
    sent(&http, "POST", "/2.0/accounts/search");
    drop(http);
}

#[laravel::test(app = create)]
async fn additional_addresses(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering(
        "[{\"id\": 1, \"name\": \"My new address\", \"name_addition\": \"Name addition\", \"address\": \"Walter Street 22\", \"street_name\": \"Walter Street\", \"house_number\": \"22\", \"address_addition\": \"Building C\", \"postcode\": \"9000\", \"city\": \"St. Gallen\", \"country_id\": 1, \"subject\": \"Additional address\", \"description\": \"This is an internal description\"}]",
    );
    bexio
        .additional_addresses()
        .list(1, &Default::default())
        .await
        .expect("v2ListAdditionalAddresses");
    sent(&http, "GET", "/2.0/contact/1/additional_address");
    drop(http);

    let http = answering(
        "{\"id\": 1, \"name\": \"My new address\", \"name_addition\": \"Name addition\", \"address\": \"Walter Street 22\", \"street_name\": \"Walter Street\", \"house_number\": \"22\", \"address_addition\": \"Building C\", \"postcode\": \"9000\", \"city\": \"St. Gallen\", \"country_id\": 1, \"subject\": \"Additional address\", \"description\": \"This is an internal description\"}",
    );
    bexio
        .additional_addresses()
        .create(1, &Default::default())
        .await
        .expect("v2CreateAdditionalAddress");
    sent(&http, "POST", "/2.0/contact/1/additional_address");
    drop(http);

    let http = answering(
        "[{\"id\": 1, \"name\": \"My new address\", \"name_addition\": \"Name addition\", \"address\": \"Walter Street 22\", \"street_name\": \"Walter Street\", \"house_number\": \"22\", \"address_addition\": \"Building C\", \"postcode\": \"9000\", \"city\": \"St. Gallen\", \"country_id\": 1, \"subject\": \"Additional address\", \"description\": \"This is an internal description\"}]",
    );
    bexio
        .additional_addresses()
        .search(
            1,
            &Search::new().like("name", "sample"),
            &Default::default(),
        )
        .await
        .expect("v2SearchAdditionalAddresses");
    sent(&http, "POST", "/2.0/contact/1/additional_address/search");
    drop(http);

    let http = answering(
        "{\"id\": 1, \"name\": \"My new address\", \"name_addition\": \"Name addition\", \"address\": \"Walter Street 22\", \"street_name\": \"Walter Street\", \"house_number\": \"22\", \"address_addition\": \"Building C\", \"postcode\": \"9000\", \"city\": \"St. Gallen\", \"country_id\": 1, \"subject\": \"Additional address\", \"description\": \"This is an internal description\"}",
    );
    bexio
        .additional_addresses()
        .show(1, 1)
        .await
        .expect("v2ShowAdditionalAddress");
    sent(&http, "GET", "/2.0/contact/1/additional_address/1");
    drop(http);

    let http = answering(
        "{\"id\": 1, \"name\": \"My new address\", \"name_addition\": \"Name addition\", \"address\": \"Walter Street 22\", \"street_name\": \"Walter Street\", \"house_number\": \"22\", \"address_addition\": \"Building C\", \"postcode\": \"9000\", \"city\": \"St. Gallen\", \"country_id\": 1, \"subject\": \"Additional address\", \"description\": \"This is an internal description\"}",
    );
    bexio
        .additional_addresses()
        .edit(1, 1, &Default::default())
        .await
        .expect("v2EditAdditionalAddress");
    sent(&http, "POST", "/2.0/contact/1/additional_address/1");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio
        .additional_addresses()
        .delete(1, 1)
        .await
        .expect("v2DeleteAdditionalAddress");
    sent(&http, "DELETE", "/2.0/contact/1/additional_address/1");
    drop(http);
}

#[laravel::test(app = create)]
async fn bank_accounts(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering(
        "[{\"id\": 1, \"uuid\": \"sample\", \"name\": \"sample\", \"owner\": \"sample\", \"owner_address\": \"sample\", \"owner_house_number\": \"sample\", \"owner_zip\": \"sample\", \"owner_city\": \"sample\", \"owner_country_code\": \"sample\", \"bc_nr\": \"sample\", \"bank_name\": \"sample\", \"bank_nr\": \"sample\", \"bank_account_nr\": \"sample\", \"iban_nr\": \"sample\", \"currency_id\": 1, \"account_id\": 1, \"remarks\": \"sample\", \"qr_invoice_iban\": \"sample\", \"invoice_mode\": \"none\", \"is_esr\": true, \"esr_besr_id\": \"sample\", \"esr_post_account_nr\": \"sample\", \"esr_payment_for_text\": \"sample\", \"esr_in_favour_of_text\": \"sample\", \"type\": \"sample\"}]",
    );
    bexio
        .bank_accounts()
        .list(&Default::default())
        .await
        .expect("ListBankAccounts");
    sent(&http, "GET", "/3.0/banking/accounts");
    drop(http);

    let http = answering(
        "{\"id\": 1, \"uuid\": \"sample\", \"name\": \"sample\", \"owner\": \"sample\", \"owner_address\": \"sample\", \"owner_house_number\": \"sample\", \"owner_zip\": \"sample\", \"owner_city\": \"sample\", \"owner_country_code\": \"sample\", \"bc_nr\": \"sample\", \"bank_name\": \"sample\", \"bank_nr\": \"sample\", \"bank_account_nr\": \"sample\", \"iban_nr\": \"sample\", \"currency_id\": 1, \"account_id\": 1, \"remarks\": \"sample\", \"qr_invoice_iban\": \"sample\", \"invoice_mode\": \"none\", \"is_esr\": true, \"esr_besr_id\": \"sample\", \"esr_post_account_nr\": \"sample\", \"esr_payment_for_text\": \"sample\", \"esr_in_favour_of_text\": \"sample\", \"type\": \"sample\"}",
    );
    bexio
        .bank_accounts()
        .show(1)
        .await
        .expect("ShowBankAccount");
    sent(&http, "GET", "/3.0/banking/accounts/1");
    drop(http);
}

#[laravel::test(app = create)]
async fn bills(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering(
        "{\"data\": [{\"id\": \"sample\", \"document_no\": \"sample\", \"title\": \"sample\", \"status\": \"DRAFT\", \"firstname_suffix\": \"sample\", \"lastname_company\": \"sample\", \"vendor\": \"sample\", \"created_at\": \"sample\", \"vendor_ref\": \"sample\", \"pending_amount\": 1.5, \"currency_code\": \"sample\", \"net\": 1.5, \"gross\": 1.5, \"bill_date\": \"sample\", \"due_date\": \"sample\", \"overdue\": true, \"booking_account_ids\": [1], \"attachment_ids\": [\"sample\"]}], \"paging\": {\"page\": 1, \"page_size\": 1, \"page_count\": 1, \"item_count\": 1}}",
    );
    bexio
        .bills()
        .list(&Default::default())
        .await
        .expect("ApiBillsList_GET");
    sent(&http, "GET", "/4.0/purchase/bills");
    drop(http);

    let http = answering(
        "{\"id\": \"sample\", \"document_no\": \"sample\", \"title\": \"sample\", \"status\": \"DRAFT\", \"firstname_suffix\": \"sample\", \"lastname_company\": \"sample\", \"created_at\": \"sample\", \"supplier_id\": 1, \"vendor_ref\": \"sample\", \"pending_amount\": 1.5, \"amount_man\": 1.5, \"amount_calc\": 1.5, \"manual_amount\": true, \"contact_partner_id\": 1, \"bill_date\": \"sample\", \"due_date\": \"sample\", \"currency_code\": \"sample\", \"exchange_rate\": 1.5, \"base_currency_code\": \"sample\", \"item_net\": true, \"split_into_line_items\": true, \"purchase_order_id\": 1, \"base_currency_amount\": 1.5, \"overdue\": true, \"qr_bill_information\": \"sample\", \"address\": {\"title\": \"sample\", \"salutation\": \"sample\", \"firstname_suffix\": \"sample\", \"lastname_company\": \"sample\", \"address_line\": \"sample\", \"postcode\": \"sample\", \"city\": \"sample\", \"country_code\": \"sample\", \"main_contact_id\": 1, \"contact_address_id\": 1, \"type\": \"PRIVATE\"}, \"line_items\": [{\"id\": \"sample\", \"position\": 1, \"title\": \"sample\", \"tax_id\": 1, \"tax_calc\": 1.5, \"amount\": 1.5, \"booking_account_id\": 1}], \"discounts\": [{\"id\": \"sample\", \"position\": 1, \"amount\": 1.5}], \"payment\": {\"type\": \"IBAN\", \"bank_account_id\": 1, \"fee\": \"BY_SENDER\", \"execution_date\": \"sample\", \"exchange_rate\": 1.5, \"amount\": 1.5, \"account_no\": \"sample\", \"iban\": \"sample\", \"name\": \"sample\", \"address\": \"sample\", \"street\": \"sample\", \"house_no\": \"sample\", \"postcode\": \"sample\", \"city\": \"sample\", \"country_code\": \"sample\", \"message\": \"sample\", \"booking_text\": \"sample\", \"salary_payment\": true, \"reference_no\": \"sample\", \"note\": \"sample\"}, \"attachment_ids\": [\"sample\"], \"average_exchange_rate_enabled\": true}",
    );
    bexio
        .bills()
        .create(&Default::default())
        .await
        .expect("ApiBills_POST");
    sent(&http, "POST", "/4.0/purchase/bills");
    drop(http);

    let http = answering(
        "{\"id\": \"sample\", \"document_no\": \"sample\", \"title\": \"sample\", \"status\": \"DRAFT\", \"firstname_suffix\": \"sample\", \"lastname_company\": \"sample\", \"created_at\": \"sample\", \"supplier_id\": 1, \"vendor_ref\": \"sample\", \"pending_amount\": 1.5, \"amount_man\": 1.5, \"amount_calc\": 1.5, \"manual_amount\": true, \"contact_partner_id\": 1, \"bill_date\": \"sample\", \"due_date\": \"sample\", \"currency_code\": \"sample\", \"exchange_rate\": 1.5, \"base_currency_code\": \"sample\", \"item_net\": true, \"split_into_line_items\": true, \"purchase_order_id\": 1, \"base_currency_amount\": 1.5, \"overdue\": true, \"qr_bill_information\": \"sample\", \"address\": {\"title\": \"sample\", \"salutation\": \"sample\", \"firstname_suffix\": \"sample\", \"lastname_company\": \"sample\", \"address_line\": \"sample\", \"postcode\": \"sample\", \"city\": \"sample\", \"country_code\": \"sample\", \"main_contact_id\": 1, \"contact_address_id\": 1, \"type\": \"PRIVATE\"}, \"line_items\": [{\"id\": \"sample\", \"position\": 1, \"title\": \"sample\", \"tax_id\": 1, \"tax_calc\": 1.5, \"amount\": 1.5, \"booking_account_id\": 1}], \"discounts\": [{\"id\": \"sample\", \"position\": 1, \"amount\": 1.5}], \"payment\": {\"type\": \"IBAN\", \"bank_account_id\": 1, \"fee\": \"BY_SENDER\", \"execution_date\": \"sample\", \"exchange_rate\": 1.5, \"amount\": 1.5, \"account_no\": \"sample\", \"iban\": \"sample\", \"name\": \"sample\", \"address\": \"sample\", \"street\": \"sample\", \"house_no\": \"sample\", \"postcode\": \"sample\", \"city\": \"sample\", \"country_code\": \"sample\", \"message\": \"sample\", \"booking_text\": \"sample\", \"salary_payment\": true, \"reference_no\": \"sample\", \"note\": \"sample\"}, \"attachment_ids\": [\"sample\"], \"average_exchange_rate_enabled\": true}",
    );
    bexio.bills().show("sample").await.expect("ApiBills_GET");
    sent(&http, "GET", "/4.0/purchase/bills/sample");
    drop(http);

    let http = answering(
        "{\"id\": \"sample\", \"document_no\": \"sample\", \"title\": \"sample\", \"status\": \"DRAFT\", \"firstname_suffix\": \"sample\", \"lastname_company\": \"sample\", \"created_at\": \"sample\", \"supplier_id\": 1, \"vendor_ref\": \"sample\", \"pending_amount\": 1.5, \"amount_man\": 1.5, \"amount_calc\": 1.5, \"manual_amount\": true, \"contact_partner_id\": 1, \"bill_date\": \"sample\", \"due_date\": \"sample\", \"currency_code\": \"sample\", \"exchange_rate\": 1.5, \"base_currency_code\": \"sample\", \"item_net\": true, \"split_into_line_items\": true, \"purchase_order_id\": 1, \"base_currency_amount\": 1.5, \"overdue\": true, \"qr_bill_information\": \"sample\", \"address\": {\"title\": \"sample\", \"salutation\": \"sample\", \"firstname_suffix\": \"sample\", \"lastname_company\": \"sample\", \"address_line\": \"sample\", \"postcode\": \"sample\", \"city\": \"sample\", \"country_code\": \"sample\", \"main_contact_id\": 1, \"contact_address_id\": 1, \"type\": \"PRIVATE\"}, \"line_items\": [{\"id\": \"sample\", \"position\": 1, \"title\": \"sample\", \"tax_id\": 1, \"tax_calc\": 1.5, \"amount\": 1.5, \"booking_account_id\": 1}], \"discounts\": [{\"id\": \"sample\", \"position\": 1, \"amount\": 1.5}], \"payment\": {\"type\": \"IBAN\", \"bank_account_id\": 1, \"fee\": \"BY_SENDER\", \"execution_date\": \"sample\", \"exchange_rate\": 1.5, \"amount\": 1.5, \"account_no\": \"sample\", \"iban\": \"sample\", \"name\": \"sample\", \"address\": \"sample\", \"street\": \"sample\", \"house_no\": \"sample\", \"postcode\": \"sample\", \"city\": \"sample\", \"country_code\": \"sample\", \"message\": \"sample\", \"booking_text\": \"sample\", \"salary_payment\": true, \"reference_no\": \"sample\", \"note\": \"sample\"}, \"attachment_ids\": [\"sample\"], \"average_exchange_rate_enabled\": true}",
    );
    bexio
        .bills()
        .update("sample", &Default::default())
        .await
        .expect("ApiBills_PUT");
    sent(&http, "PUT", "/4.0/purchase/bills/sample");
    drop(http);

    let http = answering("null");
    bexio
        .bills()
        .delete("sample")
        .await
        .expect("ApiBills_DELETE");
    sent(&http, "DELETE", "/4.0/purchase/bills/sample");
    drop(http);

    let http = answering(
        "{\"id\": \"sample\", \"document_no\": \"sample\", \"title\": \"sample\", \"status\": \"DRAFT\", \"firstname_suffix\": \"sample\", \"lastname_company\": \"sample\", \"created_at\": \"sample\", \"supplier_id\": 1, \"vendor_ref\": \"sample\", \"pending_amount\": 1.5, \"amount_man\": 1.5, \"amount_calc\": 1.5, \"manual_amount\": true, \"contact_partner_id\": 1, \"bill_date\": \"sample\", \"due_date\": \"sample\", \"currency_code\": \"sample\", \"exchange_rate\": 1.5, \"base_currency_code\": \"sample\", \"item_net\": true, \"split_into_line_items\": true, \"purchase_order_id\": 1, \"base_currency_amount\": 1.5, \"overdue\": true, \"qr_bill_information\": \"sample\", \"address\": {\"title\": \"sample\", \"salutation\": \"sample\", \"firstname_suffix\": \"sample\", \"lastname_company\": \"sample\", \"address_line\": \"sample\", \"postcode\": \"sample\", \"city\": \"sample\", \"country_code\": \"sample\", \"main_contact_id\": 1, \"contact_address_id\": 1, \"type\": \"PRIVATE\"}, \"line_items\": [{\"id\": \"sample\", \"position\": 1, \"title\": \"sample\", \"tax_id\": 1, \"tax_calc\": 1.5, \"amount\": 1.5, \"booking_account_id\": 1}], \"discounts\": [{\"id\": \"sample\", \"position\": 1, \"amount\": 1.5}], \"payment\": {\"type\": \"IBAN\", \"bank_account_id\": 1, \"fee\": \"BY_SENDER\", \"execution_date\": \"sample\", \"exchange_rate\": 1.5, \"amount\": 1.5, \"account_no\": \"sample\", \"iban\": \"sample\", \"name\": \"sample\", \"address\": \"sample\", \"street\": \"sample\", \"house_no\": \"sample\", \"postcode\": \"sample\", \"city\": \"sample\", \"country_code\": \"sample\", \"message\": \"sample\", \"booking_text\": \"sample\", \"salary_payment\": true, \"reference_no\": \"sample\", \"note\": \"sample\"}, \"attachment_ids\": [\"sample\"], \"average_exchange_rate_enabled\": true}",
    );
    bexio
        .bills()
        .update_booking_status("sample", "DRAFT")
        .await
        .expect("ApiBillBookings_PUT");
    sent(&http, "PUT", "/4.0/purchase/bills/sample/bookings/DRAFT");
    drop(http);

    let http = answering(
        "{\"id\": \"sample\", \"document_no\": \"sample\", \"title\": \"sample\", \"status\": \"DRAFT\", \"firstname_suffix\": \"sample\", \"lastname_company\": \"sample\", \"created_at\": \"sample\", \"supplier_id\": 1, \"vendor_ref\": \"sample\", \"pending_amount\": 1.5, \"amount_man\": 1.5, \"amount_calc\": 1.5, \"manual_amount\": true, \"contact_partner_id\": 1, \"bill_date\": \"sample\", \"due_date\": \"sample\", \"currency_code\": \"sample\", \"exchange_rate\": 1.5, \"base_currency_code\": \"sample\", \"item_net\": true, \"split_into_line_items\": true, \"purchase_order_id\": 1, \"base_currency_amount\": 1.5, \"overdue\": true, \"qr_bill_information\": \"sample\", \"address\": {\"title\": \"sample\", \"salutation\": \"sample\", \"firstname_suffix\": \"sample\", \"lastname_company\": \"sample\", \"address_line\": \"sample\", \"postcode\": \"sample\", \"city\": \"sample\", \"country_code\": \"sample\", \"main_contact_id\": 1, \"contact_address_id\": 1, \"type\": \"PRIVATE\"}, \"line_items\": [{\"id\": \"sample\", \"position\": 1, \"title\": \"sample\", \"tax_id\": 1, \"tax_calc\": 1.5, \"amount\": 1.5, \"booking_account_id\": 1}], \"discounts\": [{\"id\": \"sample\", \"position\": 1, \"amount\": 1.5}], \"payment\": {\"type\": \"IBAN\", \"bank_account_id\": 1, \"fee\": \"BY_SENDER\", \"execution_date\": \"sample\", \"exchange_rate\": 1.5, \"amount\": 1.5, \"account_no\": \"sample\", \"iban\": \"sample\", \"name\": \"sample\", \"address\": \"sample\", \"street\": \"sample\", \"house_no\": \"sample\", \"postcode\": \"sample\", \"city\": \"sample\", \"country_code\": \"sample\", \"message\": \"sample\", \"booking_text\": \"sample\", \"salary_payment\": true, \"reference_no\": \"sample\", \"note\": \"sample\"}, \"attachment_ids\": [\"sample\"], \"average_exchange_rate_enabled\": true}",
    );
    bexio
        .bills()
        .run_action("sample", &Default::default())
        .await
        .expect("ApiBillActions_POST");
    sent(&http, "POST", "/4.0/purchase/bills/sample/actions");
    drop(http);

    let http = answering("{\"valid\": true, \"next_available_no\": \"sample\"}");
    bexio
        .bills()
        .validate_document_number(&Default::default())
        .await
        .expect("ApiPurchaseDocumentNumbers_GET");
    sent(&http, "GET", "/4.0/purchase/documentnumbers/bills");
    drop(http);
}

#[laravel::test(app = create)]
async fn business_activities(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering(
        "[{\"id\": 1, \"name\": \"Project Management\", \"default_is_billable\": false, \"default_price_per_hour\": null, \"account_id\": null}]",
    );
    bexio
        .business_activities()
        .list(&Default::default())
        .await
        .expect("v2ListBusinessActivities");
    sent(&http, "GET", "/2.0/client_service");
    drop(http);

    let http = answering(
        "{\"id\": 1, \"name\": \"Project Management\", \"default_is_billable\": false, \"default_price_per_hour\": null, \"account_id\": null}",
    );
    bexio
        .business_activities()
        .create(&Default::default())
        .await
        .expect("v2CreateBusinessActivity");
    sent(&http, "POST", "/2.0/client_service");
    drop(http);

    let http = answering(
        "[{\"id\": 1, \"name\": \"Project Management\", \"default_is_billable\": false, \"default_price_per_hour\": null, \"account_id\": null}]",
    );
    bexio
        .business_activities()
        .search(&Search::new().like("name", "sample"), &Default::default())
        .await
        .expect("v2SearchBusinessActivities");
    sent(&http, "POST", "/2.0/client_service/search");
    drop(http);
}

#[laravel::test(app = create)]
async fn business_years(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering(
        "[{\"id\": 1, \"start\": \"2018-01-01\", \"end\": \"2018-12-31\", \"status\": \"open\", \"closed_at\": \"2019-04-28\"}]",
    );
    bexio
        .business_years()
        .list(&Default::default())
        .await
        .expect("ListBusinessYears");
    sent(&http, "GET", "/3.0/accounting/business_years");
    drop(http);

    let http = answering(
        "{\"id\": 1, \"start\": \"2018-01-01\", \"end\": \"2018-12-31\", \"status\": \"open\", \"closed_at\": \"2019-04-28\"}",
    );
    bexio
        .business_years()
        .show(1)
        .await
        .expect("ShowBusinessYear");
    sent(&http, "GET", "/3.0/accounting/business_years/1");
    drop(http);
}

#[laravel::test(app = create)]
async fn calendar_years(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering(
        "[{\"id\": 1, \"start\": \"2018-01-01\", \"end\": \"2018-12-31\", \"is_vat_subject\": true, \"is_annual_reporting\": false, \"created_at\": \"2017-04-28T19:58:58+00:00\", \"updated_at\": \"2018-04-30T19:58:58+00:00\", \"vat_accounting_method\": \"effective\", \"vat_accounting_type\": \"agreed\"}]",
    );
    bexio
        .calendar_years()
        .list(&Default::default())
        .await
        .expect("ListCalendarYears");
    sent(&http, "GET", "/3.0/accounting/calendar_years");
    drop(http);

    let http = answering(
        "[{\"id\": 1, \"start\": \"2018-01-01\", \"end\": \"2018-12-31\", \"is_vat_subject\": true, \"is_annual_reporting\": false, \"created_at\": \"2017-04-28T19:58:58+00:00\", \"updated_at\": \"2018-04-30T19:58:58+00:00\", \"vat_accounting_method\": \"effective\", \"vat_accounting_type\": \"agreed\"}]",
    );
    bexio
        .calendar_years()
        .create(&Default::default())
        .await
        .expect("CreateCalendarYear");
    sent(&http, "POST", "/3.0/accounting/calendar_years");
    drop(http);

    let http = answering(
        "[{\"id\": 1, \"start\": \"2018-01-01\", \"end\": \"2018-12-31\", \"is_vat_subject\": true, \"is_annual_reporting\": false, \"created_at\": \"2017-04-28T19:58:58+00:00\", \"updated_at\": \"2018-04-30T19:58:58+00:00\", \"vat_accounting_method\": \"effective\", \"vat_accounting_type\": \"agreed\"}]",
    );
    bexio
        .calendar_years()
        .search(&Search::new().like("name", "sample"), &Default::default())
        .await
        .expect("SearchCalendarYears");
    sent(&http, "POST", "/3.0/accounting/calendar_years/search");
    drop(http);

    let http = answering(
        "{\"id\": 1, \"start\": \"2018-01-01\", \"end\": \"2018-12-31\", \"is_vat_subject\": true, \"is_annual_reporting\": false, \"created_at\": \"2017-04-28T19:58:58+00:00\", \"updated_at\": \"2018-04-30T19:58:58+00:00\", \"vat_accounting_method\": \"effective\", \"vat_accounting_type\": \"agreed\"}",
    );
    bexio
        .calendar_years()
        .show(1)
        .await
        .expect("ShowCalendarYear");
    sent(&http, "GET", "/3.0/accounting/calendar_years/1");
    drop(http);
}

#[laravel::test(app = create)]
async fn comments(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering(
        "[{\"id\": 4, \"text\": \"Sample comment\", \"user_id\": 1, \"user_email\": null, \"user_name\": \"Peter Smith\", \"date\": \"2019-07-18 15:41:53\", \"is_public\": false, \"image\": \"R0lGODlhAQABAIAAAAUEBAAAACwAAAAAAQABAAACAkQBADs=\", \"image_path\": \"https://my.bexio.com/img/profile_picture/j2cbWl-yp3zT9oOh9jHTAA/Ds8buEV0HXZsvuBm3df8SQ.png?type=thumb\"}]",
    );
    bexio
        .comments()
        .list("kb_offer", 1, &Default::default())
        .await
        .expect("v2ListComments");
    sent(&http, "GET", "/2.0/kb_offer/1/comment");
    drop(http);

    let http = answering(
        "{\"id\": 4, \"text\": \"Sample comment\", \"user_id\": 1, \"user_email\": null, \"user_name\": \"Peter Smith\", \"date\": \"2019-07-18 15:41:53\", \"is_public\": false, \"image\": \"R0lGODlhAQABAIAAAAUEBAAAACwAAAAAAQABAAACAkQBADs=\", \"image_path\": \"https://my.bexio.com/img/profile_picture/j2cbWl-yp3zT9oOh9jHTAA/Ds8buEV0HXZsvuBm3df8SQ.png?type=thumb\"}",
    );
    bexio
        .comments()
        .create("kb_offer", 1, &Default::default())
        .await
        .expect("v2CreateComment");
    sent(&http, "POST", "/2.0/kb_offer/1/comment");
    drop(http);

    let http = answering(
        "{\"id\": 4, \"text\": \"Sample comment\", \"user_id\": 1, \"user_email\": null, \"user_name\": \"Peter Smith\", \"date\": \"2019-07-18 15:41:53\", \"is_public\": false, \"image\": \"R0lGODlhAQABAIAAAAUEBAAAACwAAAAAAQABAAACAkQBADs=\", \"image_path\": \"https://my.bexio.com/img/profile_picture/j2cbWl-yp3zT9oOh9jHTAA/Ds8buEV0HXZsvuBm3df8SQ.png?type=thumb\"}",
    );
    bexio
        .comments()
        .show("kb_offer", 1, 1)
        .await
        .expect("v2ShowComment");
    sent(&http, "GET", "/2.0/kb_offer/1/comment/1");
    drop(http);
}

#[laravel::test(app = create)]
async fn communication_types(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering("[{\"id\": 1, \"name\": \"Mobile Phone\"}]");
    bexio
        .communication_types()
        .list(&Default::default())
        .await
        .expect("v2ListCommunicationTypes");
    sent(&http, "GET", "/2.0/communication_kind");
    drop(http);

    let http = answering("[{\"id\": 1, \"name\": \"Mobile Phone\"}]");
    bexio
        .communication_types()
        .search(&Search::new().like("name", "sample"), &Default::default())
        .await
        .expect("v2SearchCommunicationTypes");
    sent(&http, "POST", "/2.0/communication_kind/search");
    drop(http);
}

#[laravel::test(app = create)]
async fn company_profile(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering(
        "[{\"id\": 1, \"name\": \"bexio AG\", \"address\": \"Alte Jonastrasse 24\", \"address_nr\": \"\", \"postcode\": 8640, \"city\": \"Rapperswil\", \"country_id\": 1, \"legal_form\": \"association\", \"country_name\": \"Switzerland\", \"mail\": \"info@bexio.com\", \"phone_fixed\": \"+41 (0)71 552 00 60\", \"phone_mobile\": \"+41 (0)79 123 45 67\", \"fax\": \"\", \"url\": \"https://www.bexio.com\", \"skype_name\": \"\", \"facebook_name\": \"\", \"twitter_name\": \"\", \"description\": \"\", \"ust_id_nr\": \"CHE-322.646.985\", \"mwst_nr\": \"CHE-322.646.985 MWST\", \"trade_register_nr\": \"\", \"has_own_logo\": true, \"is_public_profile\": false, \"is_logo_public\": false, \"is_address_public\": false, \"is_phone_public\": false, \"is_mobile_public\": false, \"is_fax_public\": false, \"is_mail_public\": false, \"is_url_public\": false, \"is_skype_public\": false, \"logo_base64\": \"R0lGODlhAQABAIAAAAUEBAAAACwAAAAAAQABAAACAkQBADs=\"}]",
    );
    bexio
        .company_profile()
        .list()
        .await
        .expect("v2ListCompanyProfile");
    sent(&http, "GET", "/2.0/company_profile");
    drop(http);

    let http = answering(
        "{\"id\": 1, \"name\": \"bexio AG\", \"address\": \"Alte Jonastrasse 24\", \"address_nr\": \"\", \"postcode\": 8640, \"city\": \"Rapperswil\", \"country_id\": 1, \"legal_form\": \"association\", \"country_name\": \"Switzerland\", \"mail\": \"info@bexio.com\", \"phone_fixed\": \"+41 (0)71 552 00 60\", \"phone_mobile\": \"+41 (0)79 123 45 67\", \"fax\": \"\", \"url\": \"https://www.bexio.com\", \"skype_name\": \"\", \"facebook_name\": \"\", \"twitter_name\": \"\", \"description\": \"\", \"ust_id_nr\": \"CHE-322.646.985\", \"mwst_nr\": \"CHE-322.646.985 MWST\", \"trade_register_nr\": \"\", \"has_own_logo\": true, \"is_public_profile\": false, \"is_logo_public\": false, \"is_address_public\": false, \"is_phone_public\": false, \"is_mobile_public\": false, \"is_fax_public\": false, \"is_mail_public\": false, \"is_url_public\": false, \"is_skype_public\": false, \"logo_base64\": \"R0lGODlhAQABAIAAAAUEBAAAACwAAAAAAQABAAACAkQBADs=\"}",
    );
    bexio
        .company_profile()
        .show(1)
        .await
        .expect("v2ShowCompanyProfile");
    sent(&http, "GET", "/2.0/company_profile/1");
    drop(http);
}

#[laravel::test(app = create)]
async fn contact_groups(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering("[{\"id\": 1, \"name\": \"Suppliers\"}]");
    bexio
        .contact_groups()
        .list(&Default::default())
        .await
        .expect("v2ListContactGroups");
    sent(&http, "GET", "/2.0/contact_group");
    drop(http);

    let http = answering("{\"id\": 1, \"name\": \"Suppliers\"}");
    bexio
        .contact_groups()
        .create(&Default::default())
        .await
        .expect("v2CreateContactGroup");
    sent(&http, "POST", "/2.0/contact_group");
    drop(http);

    let http = answering("[{\"id\": 1, \"name\": \"Suppliers\"}]");
    bexio
        .contact_groups()
        .search(&Search::new().like("name", "sample"), &Default::default())
        .await
        .expect("v2SearchContactGroups");
    sent(&http, "POST", "/2.0/contact_group/search");
    drop(http);

    let http = answering("{\"id\": 1, \"name\": \"Suppliers\"}");
    bexio
        .contact_groups()
        .show(1)
        .await
        .expect("v2ShowContactGroup");
    sent(&http, "GET", "/2.0/contact_group/1");
    drop(http);

    let http = answering("{\"id\": 1, \"name\": \"Suppliers\"}");
    bexio
        .contact_groups()
        .edit(1, &Default::default())
        .await
        .expect("v2EditContactGroup");
    sent(&http, "POST", "/2.0/contact_group/1");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio
        .contact_groups()
        .delete(1)
        .await
        .expect("v2DeleteContactGroup");
    sent(&http, "DELETE", "/2.0/contact_group/1");
    drop(http);
}

#[laravel::test(app = create)]
async fn contact_relations(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering(
        "[{\"id\": 1, \"contact_id\": 2, \"contact_sub_id\": 3, \"description\": \"\", \"updated_at\": \"2019-04-08 13:17:32\"}]",
    );
    bexio
        .contact_relations()
        .list(&Default::default())
        .await
        .expect("v2ListContactRelations");
    sent(&http, "GET", "/2.0/contact_relation");
    drop(http);

    let http = answering(
        "{\"id\": 4, \"nr\": null, \"contact_type_id\": 1, \"name_1\": \"Example Company\", \"name_2\": null, \"salutation_id\": 2, \"salutation_form\": null, \"title_id\": null, \"titel_id\": null, \"birthday\": null, \"address\": \"Smith Street 22\", \"street_name\": \"Smith Street\", \"house_number\": \"77\", \"address_addition\": \"Building C\", \"postcode\": \"8004\", \"city\": \"Zurich\", \"country_id\": 1, \"mail\": \"contact@example.org\", \"mail_second\": \"\", \"phone_fixed\": \"\", \"phone_fixed_second\": \"\", \"phone_mobile\": \"\", \"fax\": \"\", \"url\": \"\", \"skype_name\": \"\", \"remarks\": \"\", \"language_id\": null, \"is_lead\": false, \"contact_group_ids\": \"1,2\", \"contact_branch_ids\": null, \"user_id\": 1, \"owner_id\": 1, \"updated_at\": \"2019-04-08 13:17:32\", \"profile_image\": \"R0lGODlhAQABAIAAAAUEBAAAACwAAAAAAQABAAACAkQBADs=\"}",
    );
    bexio
        .contact_relations()
        .create(&Default::default())
        .await
        .expect("v2CreateContactRelation");
    sent(&http, "POST", "/2.0/contact_relation");
    drop(http);

    let http = answering(
        "[{\"id\": 1, \"contact_id\": 2, \"contact_sub_id\": 3, \"description\": \"\", \"updated_at\": \"2019-04-08 13:17:32\"}]",
    );
    bexio
        .contact_relations()
        .search(&Search::new().like("name", "sample"), &Default::default())
        .await
        .expect("v2SearchContactRelations");
    sent(&http, "POST", "/2.0/contact_relation/search");
    drop(http);

    let http = answering(
        "{\"id\": 1, \"contact_id\": 2, \"contact_sub_id\": 3, \"description\": \"\", \"updated_at\": \"2019-04-08 13:17:32\"}",
    );
    bexio
        .contact_relations()
        .show(1)
        .await
        .expect("v2ShowContactRelation");
    sent(&http, "GET", "/2.0/contact_relation/1");
    drop(http);

    let http = answering(
        "{\"id\": 1, \"contact_id\": 2, \"contact_sub_id\": 3, \"description\": \"\", \"updated_at\": \"2019-04-08 13:17:32\"}",
    );
    bexio
        .contact_relations()
        .edit(1, &Default::default())
        .await
        .expect("v2EditContactRelation");
    sent(&http, "POST", "/2.0/contact_relation/1");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio
        .contact_relations()
        .delete(1)
        .await
        .expect("v2DeleteContactRelation");
    sent(&http, "DELETE", "/2.0/contact_relation/1");
    drop(http);
}

#[laravel::test(app = create)]
async fn contact_sectors(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering("[{\"id\": 1, \"name\": \"Photography\"}]");
    bexio
        .contact_sectors()
        .list(&Default::default())
        .await
        .expect("v2ListContactSectors");
    sent(&http, "GET", "/2.0/contact_branch");
    drop(http);

    let http = answering("[{\"id\": 1, \"name\": \"Photography\"}]");
    bexio
        .contact_sectors()
        .search(&Search::new().like("name", "sample"), &Default::default())
        .await
        .expect("v2SearchContactSectors");
    sent(&http, "POST", "/2.0/contact_branch/search");
    drop(http);
}

#[laravel::test(app = create)]
async fn contacts(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering(
        "[{\"id\": 4, \"nr\": null, \"contact_type_id\": 1, \"name_1\": \"Example Company\", \"name_2\": null, \"salutation_id\": 2, \"salutation_form\": null, \"title_id\": null, \"titel_id\": null, \"birthday\": null, \"address\": \"Smith Street 22\", \"street_name\": \"Smith Street\", \"house_number\": \"77\", \"address_addition\": \"Building C\", \"postcode\": \"8004\", \"city\": \"Zurich\", \"country_id\": 1, \"mail\": \"contact@example.org\", \"mail_second\": \"\", \"phone_fixed\": \"\", \"phone_fixed_second\": \"\", \"phone_mobile\": \"\", \"fax\": \"\", \"url\": \"\", \"skype_name\": \"\", \"remarks\": \"\", \"language_id\": null, \"is_lead\": false, \"contact_group_ids\": \"1,2\", \"contact_branch_ids\": null, \"user_id\": 1, \"owner_id\": 1, \"updated_at\": \"2019-04-08 13:17:32\"}]",
    );
    bexio
        .contacts()
        .list(&Default::default())
        .await
        .expect("v2ListContacts");
    sent(&http, "GET", "/2.0/contact");
    drop(http);

    let http = answering(
        "{\"id\": 4, \"nr\": null, \"contact_type_id\": 1, \"name_1\": \"Example Company\", \"name_2\": null, \"salutation_id\": 2, \"salutation_form\": null, \"title_id\": null, \"titel_id\": null, \"birthday\": null, \"address\": \"Smith Street 22\", \"street_name\": \"Smith Street\", \"house_number\": \"77\", \"address_addition\": \"Building C\", \"postcode\": \"8004\", \"city\": \"Zurich\", \"country_id\": 1, \"mail\": \"contact@example.org\", \"mail_second\": \"\", \"phone_fixed\": \"\", \"phone_fixed_second\": \"\", \"phone_mobile\": \"\", \"fax\": \"\", \"url\": \"\", \"skype_name\": \"\", \"remarks\": \"\", \"language_id\": null, \"is_lead\": false, \"contact_group_ids\": \"1,2\", \"contact_branch_ids\": null, \"user_id\": 1, \"owner_id\": 1, \"updated_at\": \"2019-04-08 13:17:32\", \"profile_image\": \"R0lGODlhAQABAIAAAAUEBAAAACwAAAAAAQABAAACAkQBADs=\"}",
    );
    bexio
        .contacts()
        .create(&Default::default())
        .await
        .expect("v2CreateContact");
    sent(&http, "POST", "/2.0/contact");
    drop(http);

    let http = answering(
        "[{\"id\": 4, \"nr\": null, \"contact_type_id\": 1, \"name_1\": \"Example Company\", \"name_2\": null, \"salutation_id\": 2, \"salutation_form\": null, \"title_id\": null, \"titel_id\": null, \"birthday\": null, \"address\": \"Smith Street 22\", \"street_name\": \"Smith Street\", \"house_number\": \"77\", \"address_addition\": \"Building C\", \"postcode\": \"8004\", \"city\": \"Zurich\", \"country_id\": 1, \"mail\": \"contact@example.org\", \"mail_second\": \"\", \"phone_fixed\": \"\", \"phone_fixed_second\": \"\", \"phone_mobile\": \"\", \"fax\": \"\", \"url\": \"\", \"skype_name\": \"\", \"remarks\": \"\", \"language_id\": null, \"is_lead\": false, \"contact_group_ids\": \"1,2\", \"contact_branch_ids\": null, \"user_id\": 1, \"owner_id\": 1, \"updated_at\": \"2019-04-08 13:17:32\"}]",
    );
    bexio
        .contacts()
        .search(&Search::new().like("name", "sample"), &Default::default())
        .await
        .expect("v2SearchContact");
    sent(&http, "POST", "/2.0/contact/search");
    drop(http);

    let http = answering(
        "{\"id\": 4, \"nr\": null, \"contact_type_id\": 1, \"name_1\": \"Example Company\", \"name_2\": null, \"salutation_id\": 2, \"salutation_form\": null, \"title_id\": null, \"titel_id\": null, \"birthday\": null, \"address\": \"Smith Street 22\", \"street_name\": \"Smith Street\", \"house_number\": \"77\", \"address_addition\": \"Building C\", \"postcode\": \"8004\", \"city\": \"Zurich\", \"country_id\": 1, \"mail\": \"contact@example.org\", \"mail_second\": \"\", \"phone_fixed\": \"\", \"phone_fixed_second\": \"\", \"phone_mobile\": \"\", \"fax\": \"\", \"url\": \"\", \"skype_name\": \"\", \"remarks\": \"\", \"language_id\": null, \"is_lead\": false, \"contact_group_ids\": \"1,2\", \"contact_branch_ids\": null, \"user_id\": 1, \"owner_id\": 1, \"updated_at\": \"2019-04-08 13:17:32\", \"profile_image\": \"R0lGODlhAQABAIAAAAUEBAAAACwAAAAAAQABAAACAkQBADs=\"}",
    );
    bexio
        .contacts()
        .show(1, &Default::default())
        .await
        .expect("v2ShowContact");
    sent(&http, "GET", "/2.0/contact/1");
    drop(http);

    let http = answering(
        "{\"id\": 4, \"nr\": null, \"contact_type_id\": 1, \"name_1\": \"Example Company\", \"name_2\": null, \"salutation_id\": 2, \"salutation_form\": null, \"title_id\": null, \"titel_id\": null, \"birthday\": null, \"address\": \"Smith Street 22\", \"street_name\": \"Smith Street\", \"house_number\": \"77\", \"address_addition\": \"Building C\", \"postcode\": \"8004\", \"city\": \"Zurich\", \"country_id\": 1, \"mail\": \"contact@example.org\", \"mail_second\": \"\", \"phone_fixed\": \"\", \"phone_fixed_second\": \"\", \"phone_mobile\": \"\", \"fax\": \"\", \"url\": \"\", \"skype_name\": \"\", \"remarks\": \"\", \"language_id\": null, \"is_lead\": false, \"contact_group_ids\": \"1,2\", \"contact_branch_ids\": null, \"user_id\": 1, \"owner_id\": 1, \"updated_at\": \"2019-04-08 13:17:32\", \"profile_image\": \"R0lGODlhAQABAIAAAAUEBAAAACwAAAAAAQABAAACAkQBADs=\"}",
    );
    bexio
        .contacts()
        .edit(1, &Default::default())
        .await
        .expect("v2EditContact");
    sent(&http, "POST", "/2.0/contact/1");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio.contacts().delete(1).await.expect("v2DeleteContact");
    sent(&http, "DELETE", "/2.0/contact/1");
    drop(http);

    let http = answering(
        "[{\"id\": 4, \"nr\": null, \"contact_type_id\": 1, \"name_1\": \"Example Company\", \"name_2\": null, \"salutation_id\": 2, \"salutation_form\": null, \"title_id\": null, \"titel_id\": null, \"birthday\": null, \"address\": \"Smith Street 22\", \"street_name\": \"Smith Street\", \"house_number\": \"77\", \"address_addition\": \"Building C\", \"postcode\": \"8004\", \"city\": \"Zurich\", \"country_id\": 1, \"mail\": \"contact@example.org\", \"mail_second\": \"\", \"phone_fixed\": \"\", \"phone_fixed_second\": \"\", \"phone_mobile\": \"\", \"fax\": \"\", \"url\": \"\", \"skype_name\": \"\", \"remarks\": \"\", \"language_id\": null, \"is_lead\": false, \"contact_group_ids\": \"1,2\", \"contact_branch_ids\": null, \"user_id\": 1, \"owner_id\": 1, \"updated_at\": \"2019-04-08 13:17:32\"}]",
    );
    bexio
        .contacts()
        .bulk_create(&[])
        .await
        .expect("v2BulkCreateContacts");
    sent(&http, "POST", "/2.0/contact/_bulk_create");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio.contacts().restore(1).await.expect("v2RestoreContact");
    sent(&http, "PATCH", "/2.0/contact/1/restore");
    drop(http);
}

#[laravel::test(app = create)]
async fn countries(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering(
        "[{\"id\": 1, \"name\": \"Kiribati\", \"name_short\": \"KI\", \"iso3166_alpha2\": \"KI\"}]",
    );
    bexio
        .countries()
        .list(&Default::default())
        .await
        .expect("v2ListCountries");
    sent(&http, "GET", "/2.0/country");
    drop(http);

    let http = answering(
        "{\"id\": 1, \"name\": \"Kiribati\", \"name_short\": \"KI\", \"iso3166_alpha2\": \"KI\"}",
    );
    bexio
        .countries()
        .create(&Default::default())
        .await
        .expect("v2CreateCountry");
    sent(&http, "POST", "/2.0/country");
    drop(http);

    let http = answering(
        "[{\"id\": 1, \"name\": \"Kiribati\", \"name_short\": \"KI\", \"iso3166_alpha2\": \"KI\"}]",
    );
    bexio
        .countries()
        .search(&Search::new().like("name", "sample"), &Default::default())
        .await
        .expect("v2SearchCountries");
    sent(&http, "POST", "/2.0/country/search");
    drop(http);

    let http = answering(
        "{\"id\": 1, \"name\": \"Kiribati\", \"name_short\": \"KI\", \"iso3166_alpha2\": \"KI\"}",
    );
    bexio.countries().show(1).await.expect("v2ShowCountry");
    sent(&http, "GET", "/2.0/country/1");
    drop(http);

    let http = answering(
        "{\"id\": 1, \"name\": \"Kiribati\", \"name_short\": \"KI\", \"iso3166_alpha2\": \"KI\"}",
    );
    bexio
        .countries()
        .edit(1, &Default::default())
        .await
        .expect("v2EditCountry");
    sent(&http, "POST", "/2.0/country/1");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio.countries().delete(1).await.expect("DeleteCountry");
    sent(&http, "DELETE", "/2.0/country/1");
    drop(http);
}

#[laravel::test(app = create)]
async fn currencies(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering(
        "[{\"id\": 1, \"name\": \"CHF\", \"round_factor\": 0.05, \"exchange_rate\": 0.9849, \"exchange_rate_id\": 2, \"ratio\": 1, \"exchange_rate_to_ratio\": 0.9849, \"source\": \"monthly_average\", \"source_reason\": \"monthly_average_provided\", \"exchange_rate_date\": \"2024-05-01\"}]",
    );
    bexio
        .currencies()
        .list(&Default::default())
        .await
        .expect("ListCurrencies");
    sent(&http, "GET", "/3.0/currencies");
    drop(http);

    let http = answering("{\"id\": 1, \"name\": \"CHF\", \"round_factor\": 0.05}");
    bexio
        .currencies()
        .create(&Default::default())
        .await
        .expect("CreateCurrency");
    sent(&http, "POST", "/3.0/currencies");
    drop(http);

    let http = answering("{\"id\": 1, \"name\": \"CHF\", \"round_factor\": 0.05}");
    bexio.currencies().show(1).await.expect("ShowCurrency");
    sent(&http, "GET", "/3.0/currencies/1");
    drop(http);

    let http = answering("{\"id\": 1, \"name\": \"CHF\", \"round_factor\": 0.05}");
    bexio
        .currencies()
        .update(1, &serde_json::json!({}))
        .await
        .expect("UpdateCurrency");
    sent(&http, "PATCH", "/3.0/currencies/1");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio.currencies().delete(1).await.expect("DeleteCurrency");
    sent(&http, "DELETE", "/3.0/currencies/1");
    drop(http);

    let http = answering(
        "[{\"factor_nr\": 1.2, \"exchange_currency\": {\"id\": 1, \"name\": \"CHF\", \"round_factor\": 0.05}, \"ratio\": 1, \"exchange_rate_to_ratio\": 0.9849, \"source\": \"monthly_average\", \"source_reason\": \"monthly_average_provided\", \"exchange_rate_date\": \"2024-05-01\"}]",
    );
    bexio
        .currencies()
        .list_exchange_rates(1, &Default::default())
        .await
        .expect("ListExchangeRatesForCurrency");
    sent(&http, "GET", "/3.0/currencies/1/exchange_rates");
    drop(http);

    let http = answering("[[{}]]");
    bexio
        .currencies()
        .list_codes()
        .await
        .expect("ListCurrenciesCodes");
    sent(&http, "GET", "/3.0/currencies/codes");
    drop(http);
}

#[laravel::test(app = create)]
async fn default_positions(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering(
        "[{\"id\": 1, \"amount\": \"5.000000\", \"amount_reserved\": \"5.000000\", \"amount_open\": \"5.000000\", \"amount_completed\": \"5.000000\", \"unit_id\": 1, \"account_id\": 1, \"unit_name\": \"kg\", \"tax_id\": 4, \"tax_value\": \"7.70\", \"text\": \"Apples\", \"unit_price\": \"3.560000\", \"discount_in_percent\": \"0.000000\", \"position_total\": \"17.800000\", \"pos\": 1, \"internal_pos\": 1, \"is_optional\": false, \"type\": \"KbPositionCustom\", \"parent_id\": null}]",
    );
    bexio
        .default_positions()
        .list("kb_offer", 1, &Default::default())
        .await
        .expect("v2ListDefaultPositions");
    sent(&http, "GET", "/2.0/kb_offer/1/kb_position_custom");
    drop(http);

    let http = answering(
        "{\"id\": 1, \"amount\": \"5.000000\", \"amount_reserved\": \"5.000000\", \"amount_open\": \"5.000000\", \"amount_completed\": \"5.000000\", \"unit_id\": 1, \"account_id\": 1, \"unit_name\": \"kg\", \"tax_id\": 4, \"tax_value\": \"7.70\", \"text\": \"Apples\", \"unit_price\": \"3.560000\", \"discount_in_percent\": \"0.000000\", \"position_total\": \"17.800000\", \"pos\": 1, \"internal_pos\": 1, \"is_optional\": {}, \"type\": \"KbPositionCustom\", \"parent_id\": null}",
    );
    bexio
        .default_positions()
        .create("kb_offer", 1, &Default::default())
        .await
        .expect("v2CreateDefaultPosition");
    sent(&http, "POST", "/2.0/kb_offer/1/kb_position_custom");
    drop(http);

    let http = answering(
        "{\"id\": 1, \"amount\": \"5.000000\", \"amount_reserved\": \"5.000000\", \"amount_open\": \"5.000000\", \"amount_completed\": \"5.000000\", \"unit_id\": 1, \"account_id\": 1, \"unit_name\": \"kg\", \"tax_id\": 4, \"tax_value\": \"7.70\", \"text\": \"Apples\", \"unit_price\": \"3.560000\", \"discount_in_percent\": \"0.000000\", \"position_total\": \"17.800000\", \"pos\": 1, \"internal_pos\": 1, \"is_optional\": false, \"type\": \"KbPositionCustom\", \"parent_id\": null}",
    );
    bexio
        .default_positions()
        .show("kb_offer", 1, 1)
        .await
        .expect("v2ShowDefaultPosition");
    sent(&http, "GET", "/2.0/kb_offer/1/kb_position_custom/1");
    drop(http);

    let http = answering(
        "{\"id\": 1, \"amount\": \"5.000000\", \"amount_reserved\": \"5.000000\", \"amount_open\": \"5.000000\", \"amount_completed\": \"5.000000\", \"unit_id\": 1, \"account_id\": 1, \"unit_name\": \"kg\", \"tax_id\": 4, \"tax_value\": \"7.70\", \"text\": \"Apples\", \"unit_price\": \"3.560000\", \"discount_in_percent\": \"0.000000\", \"position_total\": \"17.800000\", \"pos\": 1, \"internal_pos\": 1, \"is_optional\": {}, \"type\": \"KbPositionCustom\", \"parent_id\": null}",
    );
    bexio
        .default_positions()
        .edit("kb_offer", 1, 1, &Default::default())
        .await
        .expect("v2EditDefaultPosition");
    sent(&http, "POST", "/2.0/kb_offer/1/kb_position_custom/1");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio
        .default_positions()
        .delete("kb_offer", 1, 1)
        .await
        .expect("v2DeleteDefaultPosition");
    sent(&http, "DELETE", "/2.0/kb_offer/1/kb_position_custom/1");
    drop(http);
}

#[laravel::test(app = create)]
async fn deliveries(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering(
        "[{\"id\": 4, \"document_nr\": \"LS-00001\", \"title\": null, \"contact_id\": 14, \"contact_sub_id\": null, \"user_id\": 1, \"logopaper_id\": 1, \"language_id\": 1, \"bank_account_id\": 1, \"currency_id\": 1, \"header\": \"Thank you very much for your inquiry.:\", \"footer\": \"We hope that our delivery meets your expectations and will be happy to answer your questions.\", \"total_gross\": \"17.800000\", \"total_net\": \"17.800000\", \"total_taxes\": \"1.3706\", \"total\": \"19.150000\", \"total_rounding_difference\": -0.02, \"mwst_type\": 0, \"mwst_is_net\": true, \"is_valid_from\": \"2019-06-24\", \"contact_address\": \"Muster AG\\nMusterstrasse 15\\n8640 Rapperswil\", \"delivery_address_type\": 0, \"delivery_address\": \"Muster AG\\nMusterstrasse 15\\n8640 Rapperswil\", \"kb_item_status_id\": 10, \"api_reference\": null, \"viewed_by_client_at\": null, \"updated_at\": \"2019-04-08 13:17:32\", \"taxs\": [{\"percentage\": \"7.70\", \"value\": \"1.3706\"}]}]",
    );
    bexio
        .deliveries()
        .list(&Default::default())
        .await
        .expect("v2ListDeliveries");
    sent(&http, "GET", "/2.0/kb_delivery");
    drop(http);

    let http = answering(
        "{\"id\": 4, \"document_nr\": \"LS-00001\", \"title\": null, \"contact_id\": 14, \"contact_sub_id\": null, \"user_id\": 1, \"logopaper_id\": 1, \"language_id\": 1, \"bank_account_id\": 1, \"currency_id\": 1, \"header\": \"Thank you very much for your inquiry.:\", \"footer\": \"We hope that our delivery meets your expectations and will be happy to answer your questions.\", \"total_gross\": \"17.800000\", \"total_net\": \"17.800000\", \"total_taxes\": \"1.3706\", \"total\": \"19.150000\", \"total_rounding_difference\": -0.02, \"mwst_type\": 0, \"mwst_is_net\": true, \"is_valid_from\": \"2019-06-24\", \"contact_address\": \"Muster AG\\nMusterstrasse 15\\n8640 Rapperswil\", \"delivery_address_type\": 0, \"delivery_address\": \"Muster AG\\nMusterstrasse 15\\n8640 Rapperswil\", \"kb_item_status_id\": 10, \"api_reference\": null, \"viewed_by_client_at\": null, \"updated_at\": \"2019-04-08 13:17:32\", \"taxs\": [{\"percentage\": \"7.70\", \"value\": \"1.3706\"}], \"positions\": [{}]}",
    );
    bexio.deliveries().show(1).await.expect("v2ShowDelivery");
    sent(&http, "GET", "/2.0/kb_delivery/1");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio.deliveries().issue(1).await.expect("v2IssueDelivery");
    sent(&http, "POST", "/2.0/kb_delivery/1/issue");
    drop(http);
}

#[laravel::test(app = create)]
async fn discount_positions(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering(
        "[{\"id\": 1, \"text\": \"Partner discount\", \"is_percentual\": true, \"value\": \"10.000000\", \"discount_total\": \"1.780000\", \"type\": \"KbPositionDiscount\"}]",
    );
    bexio
        .discount_positions()
        .list("kb_offer", 1, &Default::default())
        .await
        .expect("v2ListDiscountPositions");
    sent(&http, "GET", "/2.0/kb_offer/1/kb_position_discount");
    drop(http);

    let http = answering(
        "{\"id\": 1, \"text\": \"Partner discount\", \"is_percentual\": true, \"value\": \"10.000000\", \"discount_total\": \"1.780000\", \"type\": \"KbPositionDiscount\"}",
    );
    bexio
        .discount_positions()
        .create("kb_offer", 1, &Default::default())
        .await
        .expect("v2CreateDiscountPosition");
    sent(&http, "POST", "/2.0/kb_offer/1/kb_position_discount");
    drop(http);

    let http = answering(
        "{\"id\": 1, \"text\": \"Partner discount\", \"is_percentual\": true, \"value\": \"10.000000\", \"discount_total\": \"1.780000\", \"type\": \"KbPositionDiscount\"}",
    );
    bexio
        .discount_positions()
        .show("kb_offer", 1, 1)
        .await
        .expect("v2ShowDiscountPosition");
    sent(&http, "GET", "/2.0/kb_offer/1/kb_position_discount/1");
    drop(http);

    let http = answering(
        "{\"id\": 1, \"text\": \"Partner discount\", \"is_percentual\": true, \"value\": \"10.000000\", \"discount_total\": \"1.780000\", \"type\": \"KbPositionDiscount\"}",
    );
    bexio
        .discount_positions()
        .edit("kb_offer", 1, 1, &Default::default())
        .await
        .expect("v2EditDiscountPosition");
    sent(&http, "POST", "/2.0/kb_offer/1/kb_position_discount/1");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio
        .discount_positions()
        .delete("kb_offer", 1, 1)
        .await
        .expect("v2DeleteDiscountPosition");
    sent(&http, "DELETE", "/2.0/kb_offer/1/kb_position_discount/1");
    drop(http);
}

#[laravel::test(app = create)]
async fn document_settings(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering(
        "[{\"id\": 1, \"text\": \"Quote\", \"kb_item_class\": \"KbOffer\", \"enumeration_format\": \"AN-%nummer%\", \"use_automatic_enumeration\": true, \"use_yearly_enumeration\": false, \"next_nr\": 1, \"nr_min_length\": 5, \"default_time_period_in_days\": 14, \"default_logopaper_id\": 1, \"default_language_id\": 1, \"default_client_bank_account_new_id\": 1, \"default_currency_id\": 1, \"default_mwst_type\": 0, \"default_mwst_is_net\": true, \"default_nb_decimals_amount\": 2, \"default_nb_decimals_price\": 2, \"default_show_position_taxes\": false, \"default_title\": \"Angebot\", \"default_show_esr_on_same_page\": false, \"default_payment_type_id\": 1, \"kb_terms_of_payment_template_id\": 1, \"default_show_total\": true}]",
    );
    bexio
        .document_settings()
        .list(&Default::default())
        .await
        .expect("v2ListDocumentSettings");
    sent(&http, "GET", "/2.0/kb_item_setting");
    drop(http);
}

#[laravel::test(app = create)]
async fn document_templates(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering(
        "[{\"template_slug\": \"5f118cbc200a0c76ef1f34b2\", \"name\": \"Standard template\", \"is_default\": true, \"default_for_document_types\": [\"type_offer\"]}]",
    );
    bexio
        .document_templates()
        .list()
        .await
        .expect("v3ListDocumentTemplate");
    sent(&http, "GET", "/3.0/document_templates");
    drop(http);
}

#[laravel::test(app = create)]
async fn documents(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering("{\"location\": \"sample\"}");
    bexio
        .documents()
        .download_salary_certificate("sample", 1, 1)
        .await
        .expect("getPdfForEmployeeInMonth");
    sent(
        &http,
        "GET",
        "/4.0/payroll/employees/sample/paystub-pdf/1/1",
    );
    drop(http);

    let http = answering("%PDF-sample");
    bexio
        .documents()
        .download_paystub("sample", 1, 1)
        .await
        .expect("downloadPaystubPdf");
    sent(
        &http,
        "GET",
        "/4.0/payroll/employees/sample/paystub-pdf-download/1/1",
    );
    drop(http);
}

#[laravel::test(app = create)]
async fn employees(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering(
        "{\"data\": [{\"id\": \"sample\", \"first_name\": \"sample\", \"last_name\": \"sample\", \"date_of_birth\": \"2024-01-31\", \"ahv_number\": \"sample\", \"gender\": \"male\", \"nationality\": \"CH\", \"stay_permit_category\": \"sample\", \"language\": \"de\", \"marital_status\": \"unknown\", \"email\": \"sample\", \"phone_number\": \"sample\", \"hours_per_week\": 1.5, \"employment_level\": 1.5, \"annual_vacation_days_total\": 1, \"address\": {\"complementary_line\": \"sample\", \"street\": \"sample\", \"street_name\": \"sample\", \"house_number\": \"sample\", \"postbox\": \"sample\", \"locality\": \"sample\", \"zip_code\": \"sample\", \"city\": \"sample\", \"country\": \"CH\", \"canton\": \"sample\", \"municipality_id\": \"sample\"}, \"personal_number\": \"sample\", \"iban\": \"sample\"}]}",
    );
    bexio.employees().list().await.expect("getEmployees");
    sent(&http, "GET", "/4.0/payroll/employees");
    drop(http);

    let http = answering(
        "{\"id\": \"sample\", \"first_name\": \"sample\", \"last_name\": \"sample\", \"date_of_birth\": \"2024-01-31\", \"ahv_number\": \"sample\", \"gender\": \"male\", \"nationality\": \"CH\", \"stay_permit_category\": \"sample\", \"language\": \"de\", \"marital_status\": \"unknown\", \"email\": \"sample\", \"phone_number\": \"sample\", \"hours_per_week\": 1.5, \"employment_level\": 1.5, \"annual_vacation_days_total\": 1, \"address\": {\"complementary_line\": \"sample\", \"street\": \"sample\", \"street_name\": \"sample\", \"house_number\": \"sample\", \"postbox\": \"sample\", \"locality\": \"sample\", \"zip_code\": \"sample\", \"city\": \"sample\", \"country\": \"CH\", \"canton\": \"sample\", \"municipality_id\": \"sample\"}, \"personal_number\": \"sample\", \"iban\": \"sample\", \"annual_vacation_days_used\": 1, \"annual_vacation_days_left\": 1, \"effective_working_hours_per_week\": 1}",
    );
    bexio
        .employees()
        .create(&Default::default())
        .await
        .expect("createEmployee");
    sent(&http, "POST", "/4.0/payroll/employees");
    drop(http);

    let http = answering(
        "{\"id\": \"sample\", \"first_name\": \"sample\", \"last_name\": \"sample\", \"date_of_birth\": \"2024-01-31\", \"ahv_number\": \"sample\", \"gender\": \"male\", \"nationality\": \"CH\", \"stay_permit_category\": \"sample\", \"language\": \"de\", \"marital_status\": \"unknown\", \"email\": \"sample\", \"phone_number\": \"sample\", \"hours_per_week\": 1.5, \"employment_level\": 1.5, \"annual_vacation_days_total\": 1, \"address\": {\"complementary_line\": \"sample\", \"street\": \"sample\", \"street_name\": \"sample\", \"house_number\": \"sample\", \"postbox\": \"sample\", \"locality\": \"sample\", \"zip_code\": \"sample\", \"city\": \"sample\", \"country\": \"CH\", \"canton\": \"sample\", \"municipality_id\": \"sample\"}, \"personal_number\": \"sample\", \"iban\": \"sample\", \"annual_vacation_days_used\": 1, \"annual_vacation_days_left\": 1, \"effective_working_hours_per_week\": 1}",
    );
    bexio
        .employees()
        .show("sample", &Default::default())
        .await
        .expect("getEmployeeOnDate");
    sent(&http, "GET", "/4.0/payroll/employees/sample");
    drop(http);

    let http = answering("null");
    bexio
        .employees()
        .update("sample", &Default::default())
        .await
        .expect("updateEmployee");
    sent(&http, "PATCH", "/4.0/payroll/employees/sample");
    drop(http);
}

#[laravel::test(app = create)]
async fn expenses(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering(
        "{\"data\": [{\"id\": \"sample\", \"document_no\": \"sample\", \"title\": \"sample\", \"status\": \"DRAFT\", \"firstname_suffix\": \"sample\", \"lastname_company\": \"sample\", \"vendor\": \"sample\", \"created_at\": \"sample\", \"paid_on\": \"sample\", \"booking_account_id\": 1, \"currency_code\": \"sample\", \"net\": 1.5, \"gross\": 1.5, \"project_id\": \"sample\", \"chargeable_contact_id\": 1, \"transaction_id\": \"sample\", \"invoice_id\": \"sample\", \"attachment_ids\": [\"sample\"]}], \"paging\": {\"page\": 1, \"page_size\": 1, \"page_count\": 1, \"item_count\": 1}}",
    );
    bexio
        .expenses()
        .list(&Default::default())
        .await
        .expect("ApiExpensesList_GET");
    sent(&http, "GET", "/4.0/expenses");
    drop(http);

    let http = answering(
        "{\"id\": \"sample\", \"document_no\": \"sample\", \"title\": \"sample\", \"status\": \"DRAFT\", \"firstname_suffix\": \"sample\", \"lastname_company\": \"sample\", \"created_at\": \"sample\", \"supplier_id\": 1, \"paid_on\": \"sample\", \"bank_account_id\": 1, \"booking_account_id\": 1, \"currency_code\": \"sample\", \"base_currency_code\": \"sample\", \"exchange_rate\": 1.5, \"amount\": 1.5, \"tax_man\": 1.5, \"tax_calc\": 1.5, \"tax_id\": 1, \"base_currency_amount\": 1.5, \"transaction_id\": \"sample\", \"invoice_id\": \"sample\", \"project_id\": \"sample\", \"address\": {\"title\": \"sample\", \"salutation\": \"sample\", \"firstname_suffix\": \"sample\", \"lastname_company\": \"sample\", \"address_line\": \"sample\", \"postcode\": \"sample\", \"city\": \"sample\", \"country_code\": \"sample\", \"main_contact_id\": 1, \"contact_address_id\": 1, \"type\": \"PRIVATE\"}, \"attachment_ids\": [\"sample\"]}",
    );
    bexio
        .expenses()
        .create(&Default::default())
        .await
        .expect("ApiExpenses_POST");
    sent(&http, "POST", "/4.0/expenses");
    drop(http);

    let http = answering(
        "{\"id\": \"sample\", \"document_no\": \"sample\", \"title\": \"sample\", \"status\": \"DRAFT\", \"firstname_suffix\": \"sample\", \"lastname_company\": \"sample\", \"created_at\": \"sample\", \"supplier_id\": 1, \"paid_on\": \"sample\", \"bank_account_id\": 1, \"booking_account_id\": 1, \"currency_code\": \"sample\", \"base_currency_code\": \"sample\", \"exchange_rate\": 1.5, \"amount\": 1.5, \"tax_man\": 1.5, \"tax_calc\": 1.5, \"tax_id\": 1, \"base_currency_amount\": 1.5, \"transaction_id\": \"sample\", \"invoice_id\": \"sample\", \"project_id\": \"sample\", \"address\": {\"title\": \"sample\", \"salutation\": \"sample\", \"firstname_suffix\": \"sample\", \"lastname_company\": \"sample\", \"address_line\": \"sample\", \"postcode\": \"sample\", \"city\": \"sample\", \"country_code\": \"sample\", \"main_contact_id\": 1, \"contact_address_id\": 1, \"type\": \"PRIVATE\"}, \"attachment_ids\": [\"sample\"]}",
    );
    bexio
        .expenses()
        .show("sample")
        .await
        .expect("ApiExpenses_GET");
    sent(&http, "GET", "/4.0/expenses/sample");
    drop(http);

    let http = answering(
        "{\"id\": \"sample\", \"document_no\": \"sample\", \"title\": \"sample\", \"status\": \"DRAFT\", \"firstname_suffix\": \"sample\", \"lastname_company\": \"sample\", \"created_at\": \"sample\", \"supplier_id\": 1, \"paid_on\": \"sample\", \"bank_account_id\": 1, \"booking_account_id\": 1, \"currency_code\": \"sample\", \"base_currency_code\": \"sample\", \"exchange_rate\": 1.5, \"amount\": 1.5, \"tax_man\": 1.5, \"tax_calc\": 1.5, \"tax_id\": 1, \"base_currency_amount\": 1.5, \"transaction_id\": \"sample\", \"invoice_id\": \"sample\", \"project_id\": \"sample\", \"address\": {\"title\": \"sample\", \"salutation\": \"sample\", \"firstname_suffix\": \"sample\", \"lastname_company\": \"sample\", \"address_line\": \"sample\", \"postcode\": \"sample\", \"city\": \"sample\", \"country_code\": \"sample\", \"main_contact_id\": 1, \"contact_address_id\": 1, \"type\": \"PRIVATE\"}, \"attachment_ids\": [\"sample\"]}",
    );
    bexio
        .expenses()
        .update("sample", &Default::default())
        .await
        .expect("ApiExpenses_PUT");
    sent(&http, "PUT", "/4.0/expenses/sample");
    drop(http);

    let http = answering("null");
    bexio
        .expenses()
        .delete("sample")
        .await
        .expect("ApiExpenses_DELETE");
    sent(&http, "DELETE", "/4.0/expenses/sample");
    drop(http);

    let http = answering(
        "{\"id\": \"sample\", \"document_no\": \"sample\", \"title\": \"sample\", \"status\": \"DRAFT\", \"firstname_suffix\": \"sample\", \"lastname_company\": \"sample\", \"created_at\": \"sample\", \"supplier_id\": 1, \"paid_on\": \"sample\", \"bank_account_id\": 1, \"booking_account_id\": 1, \"currency_code\": \"sample\", \"base_currency_code\": \"sample\", \"exchange_rate\": 1.5, \"amount\": 1.5, \"tax_man\": 1.5, \"tax_calc\": 1.5, \"tax_id\": 1, \"base_currency_amount\": 1.5, \"transaction_id\": \"sample\", \"invoice_id\": \"sample\", \"project_id\": \"sample\", \"address\": {\"title\": \"sample\", \"salutation\": \"sample\", \"firstname_suffix\": \"sample\", \"lastname_company\": \"sample\", \"address_line\": \"sample\", \"postcode\": \"sample\", \"city\": \"sample\", \"country_code\": \"sample\", \"main_contact_id\": 1, \"contact_address_id\": 1, \"type\": \"PRIVATE\"}, \"attachment_ids\": [\"sample\"]}",
    );
    bexio
        .expenses()
        .update_booking_status("sample", "DRAFT")
        .await
        .expect("ApiExpenseBookings_PUT");
    sent(&http, "PUT", "/4.0/expenses/sample/bookings/DRAFT");
    drop(http);

    let http = answering(
        "{\"id\": \"sample\", \"document_no\": \"sample\", \"title\": \"sample\", \"status\": \"DRAFT\", \"firstname_suffix\": \"sample\", \"lastname_company\": \"sample\", \"created_at\": \"sample\", \"supplier_id\": 1, \"paid_on\": \"sample\", \"bank_account_id\": 1, \"booking_account_id\": 1, \"currency_code\": \"sample\", \"base_currency_code\": \"sample\", \"exchange_rate\": 1.5, \"amount\": 1.5, \"tax_man\": 1.5, \"tax_calc\": 1.5, \"tax_id\": 1, \"base_currency_amount\": 1.5, \"transaction_id\": \"sample\", \"invoice_id\": \"sample\", \"project_id\": \"sample\", \"address\": {\"title\": \"sample\", \"salutation\": \"sample\", \"firstname_suffix\": \"sample\", \"lastname_company\": \"sample\", \"address_line\": \"sample\", \"postcode\": \"sample\", \"city\": \"sample\", \"country_code\": \"sample\", \"main_contact_id\": 1, \"contact_address_id\": 1, \"type\": \"PRIVATE\"}, \"attachment_ids\": [\"sample\"]}",
    );
    bexio
        .expenses()
        .run_action("sample", &Default::default())
        .await
        .expect("ApiExpenseActions_POST");
    sent(&http, "POST", "/4.0/expenses/sample/actions");
    drop(http);

    let http = answering("{\"valid\": true, \"next_available_no\": \"sample\"}");
    bexio
        .expenses()
        .validate_document_number(&Default::default())
        .await
        .expect("ApiExpenseDocumentNumbers_GET");
    sent(&http, "GET", "/4.0/expenses/documentnumbers");
    drop(http);
}

#[laravel::test(app = create)]
async fn files(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering(
        "[{\"id\": 1, \"uuid\": \"474cc93a-2d6f-47e9-bd3f-a5b5a1941314\", \"name\": \"screenshot\", \"size_in_bytes\": 218476, \"extension\": \"png\", \"mime_type\": \"image/png\", \"uploader_email\": \"contact@example.org\", \"user_id\": 1, \"is_archived\": false, \"source_id\": 2, \"source_type\": \"web\", \"is_referenced\": false, \"created_at\": \"2018-06-09T08:52:10+00:00\"}]",
    );
    bexio
        .files()
        .list(&Default::default())
        .await
        .expect("v3ReadFiles");
    sent(&http, "GET", "/3.0/files");
    drop(http);

    let http = answering(
        "[{\"id\": 1, \"uuid\": \"474cc93a-2d6f-47e9-bd3f-a5b5a1941314\", \"name\": \"screenshot\", \"size_in_bytes\": 218476, \"extension\": \"png\", \"mime_type\": \"image/png\", \"uploader_email\": \"contact@example.org\", \"user_id\": 1, \"is_archived\": false, \"source_id\": 2, \"source_type\": \"web\", \"is_referenced\": false, \"created_at\": \"2018-06-09T08:52:10+00:00\"}]",
    );
    bexio
        .files()
        .create(&Upload::new("sample.pdf", b"sample".to_vec()))
        .await
        .expect("v3CreateFile");
    sent(&http, "POST", "/3.0/files");
    drop(http);

    let http = answering(
        "[{\"id\": 1, \"uuid\": \"474cc93a-2d6f-47e9-bd3f-a5b5a1941314\", \"name\": \"screenshot\", \"size_in_bytes\": 218476, \"extension\": \"png\", \"mime_type\": \"image/png\", \"uploader_email\": \"contact@example.org\", \"user_id\": 1, \"is_archived\": false, \"source_id\": 2, \"source_type\": \"web\", \"is_referenced\": false, \"created_at\": \"2018-06-09T08:52:10+00:00\"}]",
    );
    bexio
        .files()
        .search(&Search::new().like("name", "sample"), &Default::default())
        .await
        .expect("v3SearchFile");
    sent(&http, "POST", "/3.0/files/search");
    drop(http);

    let http = answering(
        "{\"id\": 1, \"uuid\": \"474cc93a-2d6f-47e9-bd3f-a5b5a1941314\", \"name\": \"screenshot\", \"size_in_bytes\": 218476, \"extension\": \"png\", \"mime_type\": \"image/png\", \"uploader_email\": \"contact@example.org\", \"user_id\": 1, \"is_archived\": false, \"source_id\": 2, \"source_type\": \"web\", \"is_referenced\": false, \"created_at\": \"2018-06-09T08:52:10+00:00\"}",
    );
    bexio.files().show(1).await.expect("v3ReadFile");
    sent(&http, "GET", "/3.0/files/1");
    drop(http);

    let http = answering(
        "{\"id\": 1, \"uuid\": \"474cc93a-2d6f-47e9-bd3f-a5b5a1941314\", \"name\": \"screenshot\", \"size_in_bytes\": 218476, \"extension\": \"png\", \"mime_type\": \"image/png\", \"uploader_email\": \"contact@example.org\", \"user_id\": 1, \"is_archived\": false, \"source_id\": 2, \"source_type\": \"web\", \"is_referenced\": false, \"created_at\": \"2018-06-09T08:52:10+00:00\"}",
    );
    bexio
        .files()
        .update(1, &Default::default())
        .await
        .expect("v3UpdateFile");
    sent(&http, "PATCH", "/3.0/files/1");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio.files().delete(1).await.expect("v3DeleteFile");
    sent(&http, "DELETE", "/3.0/files/1");
    drop(http);

    let http = answering("%PDF-sample");
    bexio.files().download(1).await.expect("v3DownloadFile");
    sent(&http, "GET", "/3.0/files/1/download");
    drop(http);

    let http = answering("%PDF-sample");
    bexio.files().preview(1).await.expect("v3PreviewFile");
    sent(&http, "GET", "/3.0/files/1/preview");
    drop(http);

    let http = answering(
        "{\"id\": 1, \"ref_class\": \"KbInvoice\", \"title\": \"RE-00001\", \"document_nr\": \"RE-00001\"}",
    );
    bexio.files().show_usage(1).await.expect("v3ShowFile");
    sent(&http, "GET", "/3.0/files/1/usage");
    drop(http);
}

#[laravel::test(app = create)]
async fn invoices(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering(
        "[{\"id\": 4, \"document_nr\": \"RE-00001\", \"title\": null, \"contact_id\": 14, \"contact_sub_id\": null, \"user_id\": 1, \"project_id\": null, \"pr_project_id\": null, \"logopaper_id\": 1, \"language_id\": 1, \"bank_account_id\": 1, \"currency_id\": 1, \"payment_type_id\": 1, \"header\": \"Thank you very much for your inquiry. We would be pleased to make you the following offer:\", \"footer\": \"We hope that our offer meets your expectations and will be happy to answer your questions.\", \"total_gross\": \"17.800000\", \"total_net\": \"17.800000\", \"total_taxes\": \"1.3706\", \"total_received_payments\": \"0.000000\", \"total_credit_vouchers\": \"0.000000\", \"total_remaining_payments\": \"19.150000\", \"total\": \"19.150000\", \"total_rounding_difference\": -0.02, \"mwst_type\": 0, \"mwst_is_net\": true, \"show_position_taxes\": false, \"is_valid_from\": \"2019-06-24\", \"is_valid_to\": \"2019-07-24\", \"contact_address\": \"Muster AG\\nMusterstrasse 15\\n8640 Rapperswil\", \"contact_address_manual\": \"bexio AG\\nAlte Jonastrasse 24\\n8640 Rapperswil-Jona\", \"kb_item_status_id\": 3, \"reference\": null, \"api_reference\": null, \"viewed_by_client_at\": null, \"updated_at\": \"2019-04-08 13:17:32\", \"esr_id\": 1, \"qr_invoice_id\": 1, \"template_slug\": \"581a8010821e01426b8b456b\", \"taxs\": [{\"percentage\": \"7.70\", \"value\": \"1.3706\"}], \"network_link\": \"\"}]",
    );
    bexio
        .invoices()
        .list(&Default::default())
        .await
        .expect("v2ListInvoices");
    sent(&http, "GET", "/2.0/kb_invoice");
    drop(http);

    let http = answering(
        "{\"id\": 4, \"document_nr\": \"RE-00001\", \"title\": null, \"contact_id\": 14, \"contact_sub_id\": null, \"user_id\": 1, \"project_id\": null, \"pr_project_id\": null, \"logopaper_id\": 1, \"language_id\": 1, \"bank_account_id\": 1, \"currency_id\": 1, \"payment_type_id\": 1, \"header\": \"Thank you very much for your inquiry. We would be pleased to make you the following offer:\", \"footer\": \"We hope that our offer meets your expectations and will be happy to answer your questions.\", \"total_gross\": \"17.800000\", \"total_net\": \"17.800000\", \"total_taxes\": \"1.3706\", \"total_received_payments\": \"0.000000\", \"total_credit_vouchers\": \"0.000000\", \"total_remaining_payments\": \"19.150000\", \"total\": \"19.150000\", \"total_rounding_difference\": -0.02, \"mwst_type\": 0, \"mwst_is_net\": true, \"show_position_taxes\": false, \"is_valid_from\": \"2019-06-24\", \"is_valid_to\": \"2019-07-24\", \"contact_address\": \"Muster AG\\nMusterstrasse 15\\n8640 Rapperswil\", \"contact_address_manual\": \"bexio AG\\nAlte Jonastrasse 24\\n8640 Rapperswil-Jona\", \"kb_item_status_id\": 3, \"reference\": null, \"api_reference\": null, \"viewed_by_client_at\": null, \"updated_at\": \"2019-04-08 13:17:32\", \"esr_id\": 1, \"qr_invoice_id\": 1, \"template_slug\": \"581a8010821e01426b8b456b\", \"taxs\": [{\"percentage\": \"7.70\", \"value\": \"1.3706\"}], \"network_link\": \"\", \"positions\": [{}]}",
    );
    bexio
        .invoices()
        .create(&Default::default())
        .await
        .expect("v2CreateInvoice");
    sent(&http, "POST", "/2.0/kb_invoice");
    drop(http);

    let http = answering(
        "[{\"id\": 4, \"document_nr\": \"RE-00001\", \"title\": null, \"contact_id\": 14, \"contact_sub_id\": null, \"user_id\": 1, \"project_id\": null, \"pr_project_id\": null, \"logopaper_id\": 1, \"language_id\": 1, \"bank_account_id\": 1, \"currency_id\": 1, \"payment_type_id\": 1, \"header\": \"Thank you very much for your inquiry. We would be pleased to make you the following offer:\", \"footer\": \"We hope that our offer meets your expectations and will be happy to answer your questions.\", \"total_gross\": \"17.800000\", \"total_net\": \"17.800000\", \"total_taxes\": \"1.3706\", \"total_received_payments\": \"0.000000\", \"total_credit_vouchers\": \"0.000000\", \"total_remaining_payments\": \"19.150000\", \"total\": \"19.150000\", \"total_rounding_difference\": -0.02, \"mwst_type\": 0, \"mwst_is_net\": true, \"show_position_taxes\": false, \"is_valid_from\": \"2019-06-24\", \"is_valid_to\": \"2019-07-24\", \"contact_address\": \"Muster AG\\nMusterstrasse 15\\n8640 Rapperswil\", \"contact_address_manual\": \"bexio AG\\nAlte Jonastrasse 24\\n8640 Rapperswil-Jona\", \"kb_item_status_id\": 3, \"reference\": null, \"api_reference\": null, \"viewed_by_client_at\": null, \"updated_at\": \"2019-04-08 13:17:32\", \"esr_id\": 1, \"qr_invoice_id\": 1, \"template_slug\": \"581a8010821e01426b8b456b\", \"taxs\": [{\"percentage\": \"7.70\", \"value\": \"1.3706\"}], \"network_link\": \"\"}]",
    );
    bexio
        .invoices()
        .search(&Search::new().like("name", "sample"), &Default::default())
        .await
        .expect("v2SearchInvoices");
    sent(&http, "POST", "/2.0/kb_invoice/search");
    drop(http);

    let http = answering(
        "{\"id\": 4, \"document_nr\": \"RE-00001\", \"title\": null, \"contact_id\": 14, \"contact_sub_id\": null, \"user_id\": 1, \"project_id\": null, \"pr_project_id\": null, \"logopaper_id\": 1, \"language_id\": 1, \"bank_account_id\": 1, \"currency_id\": 1, \"payment_type_id\": 1, \"header\": \"Thank you very much for your inquiry. We would be pleased to make you the following offer:\", \"footer\": \"We hope that our offer meets your expectations and will be happy to answer your questions.\", \"total_gross\": \"17.800000\", \"total_net\": \"17.800000\", \"total_taxes\": \"1.3706\", \"total_received_payments\": \"0.000000\", \"total_credit_vouchers\": \"0.000000\", \"total_remaining_payments\": \"19.150000\", \"total\": \"19.150000\", \"total_rounding_difference\": -0.02, \"mwst_type\": 0, \"mwst_is_net\": true, \"show_position_taxes\": false, \"is_valid_from\": \"2019-06-24\", \"is_valid_to\": \"2019-07-24\", \"contact_address\": \"Muster AG\\nMusterstrasse 15\\n8640 Rapperswil\", \"contact_address_manual\": \"bexio AG\\nAlte Jonastrasse 24\\n8640 Rapperswil-Jona\", \"kb_item_status_id\": 3, \"reference\": null, \"api_reference\": null, \"viewed_by_client_at\": null, \"updated_at\": \"2019-04-08 13:17:32\", \"esr_id\": 1, \"qr_invoice_id\": 1, \"template_slug\": \"581a8010821e01426b8b456b\", \"taxs\": [{\"percentage\": \"7.70\", \"value\": \"1.3706\"}], \"network_link\": \"\", \"positions\": [{}]}",
    );
    bexio.invoices().show(1).await.expect("v2ShowInvoice");
    sent(&http, "GET", "/2.0/kb_invoice/1");
    drop(http);

    let http = answering(
        "{\"id\": 4, \"document_nr\": \"RE-00001\", \"title\": null, \"contact_id\": 14, \"contact_sub_id\": null, \"user_id\": 1, \"project_id\": null, \"pr_project_id\": null, \"logopaper_id\": 1, \"language_id\": 1, \"bank_account_id\": 1, \"currency_id\": 1, \"payment_type_id\": 1, \"header\": \"Thank you very much for your inquiry. We would be pleased to make you the following offer:\", \"footer\": \"We hope that our offer meets your expectations and will be happy to answer your questions.\", \"total_gross\": \"17.800000\", \"total_net\": \"17.800000\", \"total_taxes\": \"1.3706\", \"total_received_payments\": \"0.000000\", \"total_credit_vouchers\": \"0.000000\", \"total_remaining_payments\": \"19.150000\", \"total\": \"19.150000\", \"total_rounding_difference\": -0.02, \"mwst_type\": 0, \"mwst_is_net\": true, \"show_position_taxes\": false, \"is_valid_from\": \"2019-06-24\", \"is_valid_to\": \"2019-07-24\", \"contact_address\": \"Muster AG\\nMusterstrasse 15\\n8640 Rapperswil\", \"contact_address_manual\": \"bexio AG\\nAlte Jonastrasse 24\\n8640 Rapperswil-Jona\", \"kb_item_status_id\": 3, \"reference\": null, \"api_reference\": null, \"viewed_by_client_at\": null, \"updated_at\": \"2019-04-08 13:17:32\", \"esr_id\": 1, \"qr_invoice_id\": 1, \"template_slug\": \"581a8010821e01426b8b456b\", \"taxs\": [{\"percentage\": \"7.70\", \"value\": \"1.3706\"}], \"network_link\": \"\", \"positions\": [{}]}",
    );
    bexio
        .invoices()
        .edit(1, &Default::default())
        .await
        .expect("v2EditInvoice");
    sent(&http, "POST", "/2.0/kb_invoice/1");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio.invoices().delete(1).await.expect("DeleteInvoice");
    sent(&http, "DELETE", "/2.0/kb_invoice/1");
    drop(http);

    let http = answering(
        "{\"name\": \"document-00005.pdf\", \"size\": 9768, \"mime\": \"application/pdf\", \"content\": \"R0lGODlhAQABAIAAAAUEBAAAACwAAAAAAQABAAACAkQBADs=\"}",
    );
    bexio
        .invoices()
        .show_pdf(1, &Default::default())
        .await
        .expect("v2ShowInvoicePDF");
    sent(&http, "GET", "/2.0/kb_invoice/1/pdf");
    drop(http);

    let http = answering(
        "{\"id\": 4, \"document_nr\": \"RE-00001\", \"title\": null, \"contact_id\": 14, \"contact_sub_id\": null, \"user_id\": 1, \"project_id\": null, \"pr_project_id\": null, \"logopaper_id\": 1, \"language_id\": 1, \"bank_account_id\": 1, \"currency_id\": 1, \"payment_type_id\": 1, \"header\": \"Thank you very much for your inquiry. We would be pleased to make you the following offer:\", \"footer\": \"We hope that our offer meets your expectations and will be happy to answer your questions.\", \"total_gross\": \"17.800000\", \"total_net\": \"17.800000\", \"total_taxes\": \"1.3706\", \"total_received_payments\": \"0.000000\", \"total_credit_vouchers\": \"0.000000\", \"total_remaining_payments\": \"19.150000\", \"total\": \"19.150000\", \"total_rounding_difference\": -0.02, \"mwst_type\": 0, \"mwst_is_net\": true, \"show_position_taxes\": false, \"is_valid_from\": \"2019-06-24\", \"is_valid_to\": \"2019-07-24\", \"contact_address\": \"Muster AG\\nMusterstrasse 15\\n8640 Rapperswil\", \"contact_address_manual\": \"bexio AG\\nAlte Jonastrasse 24\\n8640 Rapperswil-Jona\", \"kb_item_status_id\": 3, \"reference\": null, \"api_reference\": null, \"viewed_by_client_at\": null, \"updated_at\": \"2019-04-08 13:17:32\", \"esr_id\": 1, \"qr_invoice_id\": 1, \"template_slug\": \"581a8010821e01426b8b456b\", \"taxs\": [{\"percentage\": \"7.70\", \"value\": \"1.3706\"}], \"network_link\": \"\", \"positions\": [{}]}",
    );
    bexio
        .invoices()
        .copy(1, &Default::default())
        .await
        .expect("v2CopyInvoice");
    sent(&http, "POST", "/2.0/kb_invoice/1/copy");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio.invoices().issue(1).await.expect("v2IssueInvoice");
    sent(&http, "POST", "/2.0/kb_invoice/1/issue");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio
        .invoices()
        .revert_issue(1)
        .await
        .expect("v2RevertIssueInvoice");
    sent(&http, "POST", "/2.0/kb_invoice/1/revert_issue");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio.invoices().cancel(1).await.expect("v2CancelInvoice");
    sent(&http, "POST", "/2.0/kb_invoice/1/cancel");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio
        .invoices()
        .mark_as_sent(1)
        .await
        .expect("v2RMarkAsSentInvoice");
    sent(&http, "POST", "/2.0/kb_invoice/1/mark_as_sent");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio
        .invoices()
        .send(1, &Default::default())
        .await
        .expect("v2SendInvoice");
    sent(&http, "POST", "/2.0/kb_invoice/1/send");
    drop(http);

    let http = answering(
        "[{\"id\": 4, \"date\": \"2019-06-29\", \"value\": \"10.0000\", \"bank_account_id\": 1, \"title\": \"Received Payment\", \"payment_service_id\": null, \"is_client_account_redemption\": false, \"is_cash_discount\": false, \"kb_invoice_id\": 1, \"kb_credit_voucher_id\": null, \"kb_bill_id\": null, \"kb_credit_voucher_text\": \"\"}]",
    );
    bexio
        .invoices()
        .list_payments(1, &Default::default())
        .await
        .expect("v2ListInvoicePayments");
    sent(&http, "GET", "/2.0/kb_invoice/1/payment");
    drop(http);

    let http = answering(
        "{\"id\": 4, \"date\": \"2019-06-29\", \"value\": \"10.0000\", \"bank_account_id\": 1, \"title\": \"Received Payment\", \"payment_service_id\": null, \"is_client_account_redemption\": false, \"is_cash_discount\": false, \"kb_invoice_id\": 1, \"kb_credit_voucher_id\": null, \"kb_bill_id\": null, \"kb_credit_voucher_text\": \"\"}",
    );
    bexio
        .invoices()
        .create_payment(1, &Default::default())
        .await
        .expect("v2CreateInvoicePayment");
    sent(&http, "POST", "/2.0/kb_invoice/1/payment");
    drop(http);

    let http = answering(
        "{\"id\": 4, \"date\": \"2019-06-29\", \"value\": \"10.0000\", \"bank_account_id\": 1, \"title\": \"Received Payment\", \"payment_service_id\": null, \"is_client_account_redemption\": false, \"is_cash_discount\": false, \"kb_invoice_id\": 1, \"kb_credit_voucher_id\": null, \"kb_bill_id\": null, \"kb_credit_voucher_text\": \"\"}",
    );
    bexio
        .invoices()
        .show_payment(1, 1)
        .await
        .expect("v2ShowInvoicePayment");
    sent(&http, "GET", "/2.0/kb_invoice/1/payment/1");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio
        .invoices()
        .delete_payment(1, 1)
        .await
        .expect("DeleteInvoicePayment");
    sent(&http, "DELETE", "/2.0/kb_invoice/1/payment/1");
    drop(http);

    let http = answering(
        "[{\"id\": 4, \"kb_invoice_id\": 1, \"title\": \"First reminder\", \"is_valid_from\": \"2019-06-24\", \"is_valid_to\": \"2019-07-24\", \"reminder_period_in_days\": 14, \"reminder_level\": 1, \"show_positions\": true, \"remaining_price\": \"17.8000\", \"received_total\": \"0.0000\", \"is_sent\": false, \"header\": null, \"footer\": null}]",
    );
    bexio
        .invoices()
        .list_reminders(1)
        .await
        .expect("v2ListInvoiceReminders");
    sent(&http, "GET", "/2.0/kb_invoice/1/kb_reminder");
    drop(http);

    let http = answering(
        "{\"id\": 4, \"kb_invoice_id\": 1, \"title\": \"First reminder\", \"is_valid_from\": \"2019-06-24\", \"is_valid_to\": \"2019-07-24\", \"reminder_period_in_days\": 14, \"reminder_level\": 1, \"show_positions\": true, \"remaining_price\": \"17.8000\", \"received_total\": \"0.0000\", \"is_sent\": false, \"header\": null, \"footer\": null}",
    );
    bexio
        .invoices()
        .create_reminder(1)
        .await
        .expect("v2CreateInvoiceReminder");
    sent(&http, "POST", "/2.0/kb_invoice/1/kb_reminder");
    drop(http);

    let http = answering(
        "[{\"id\": 4, \"kb_invoice_id\": 1, \"title\": \"First reminder\", \"is_valid_from\": \"2019-06-24\", \"is_valid_to\": \"2019-07-24\", \"reminder_period_in_days\": 14, \"reminder_level\": 1, \"show_positions\": true, \"remaining_price\": \"17.8000\", \"received_total\": \"0.0000\", \"is_sent\": false, \"header\": null, \"footer\": null}]",
    );
    bexio
        .invoices()
        .search_reminders(1, &Search::new().like("name", "sample"))
        .await
        .expect("v2SearchReminders");
    sent(&http, "POST", "/2.0/kb_invoice/1/kb_reminder/search");
    drop(http);

    let http = answering(
        "{\"id\": 4, \"kb_invoice_id\": 1, \"title\": \"First reminder\", \"is_valid_from\": \"2019-06-24\", \"is_valid_to\": \"2019-07-24\", \"reminder_period_in_days\": 14, \"reminder_level\": 1, \"show_positions\": true, \"remaining_price\": \"17.8000\", \"received_total\": \"0.0000\", \"is_sent\": false, \"header\": null, \"footer\": null}",
    );
    bexio
        .invoices()
        .show_reminder(1, 1)
        .await
        .expect("v2ShowInvoiceReminder");
    sent(&http, "GET", "/2.0/kb_invoice/1/kb_reminder/1");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio
        .invoices()
        .delete_reminder(1, 1)
        .await
        .expect("v2DeleteInvoiceReminder");
    sent(&http, "DELETE", "/2.0/kb_invoice/1/kb_reminder/1");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio
        .invoices()
        .mark_reminder_as_sent(1, 1)
        .await
        .expect("v2RMarkAsSentInvoiceReminder");
    sent(
        &http,
        "POST",
        "/2.0/kb_invoice/1/kb_reminder/1/mark_as_sent",
    );
    drop(http);

    let http = answering("{\"success\": true}");
    bexio
        .invoices()
        .mark_reminder_as_unsent(1, 1)
        .await
        .expect("v2RMarkAsUnsentInvoiceReminder");
    sent(
        &http,
        "POST",
        "/2.0/kb_invoice/1/kb_reminder/1/mark_as_unsent",
    );
    drop(http);

    let http = answering("{\"success\": true}");
    bexio
        .invoices()
        .send_reminder(1, 1, &Default::default())
        .await
        .expect("v2SendInvoiceReminder");
    sent(&http, "POST", "/2.0/kb_invoice/1/kb_reminder/1/send");
    drop(http);

    let http = answering(
        "{\"name\": \"document-00005.pdf\", \"size\": 9768, \"mime\": \"application/pdf\", \"content\": \"R0lGODlhAQABAIAAAAUEBAAAACwAAAAAAQABAAACAkQBADs=\"}",
    );
    bexio
        .invoices()
        .show_reminder_pdf(1, 1, &Default::default())
        .await
        .expect("v2ShowInvoiceReminderPDF");
    sent(&http, "GET", "/2.0/kb_invoice/1/kb_reminder/1/pdf");
    drop(http);
}

#[laravel::test(app = create)]
async fn item_positions(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering(
        "[{\"id\": 1, \"amount\": \"5.000000\", \"amount_reserved\": \"5.000000\", \"amount_open\": \"5.000000\", \"amount_completed\": \"5.000000\", \"unit_id\": 1, \"account_id\": 1, \"unit_name\": \"kg\", \"tax_id\": 4, \"tax_value\": \"7.70\", \"text\": \"Apples\", \"unit_price\": \"3.560000\", \"discount_in_percent\": \"0.000000\", \"position_total\": \"17.800000\", \"pos\": 1, \"internal_pos\": 1, \"is_optional\": false, \"article_id\": 3, \"type\": \"KbPositionArticle\", \"parent_id\": null}]",
    );
    bexio
        .item_positions()
        .list("kb_offer", 1, &Default::default())
        .await
        .expect("v2ListItemPositions");
    sent(&http, "GET", "/2.0/kb_offer/1/kb_position_article");
    drop(http);

    let http = answering(
        "{\"id\": 1, \"amount\": \"5.000000\", \"amount_reserved\": \"5.000000\", \"amount_open\": \"5.000000\", \"amount_completed\": \"5.000000\", \"unit_id\": 1, \"account_id\": 1, \"unit_name\": \"kg\", \"tax_id\": 4, \"tax_value\": \"7.70\", \"text\": \"Apples\", \"unit_price\": \"3.560000\", \"discount_in_percent\": \"0.000000\", \"position_total\": \"17.800000\", \"pos\": 1, \"internal_pos\": 1, \"is_optional\": false, \"article_id\": 3, \"type\": \"KbPositionArticle\", \"parent_id\": null}",
    );
    bexio
        .item_positions()
        .create("kb_offer", 1, &Default::default())
        .await
        .expect("v2CreateItemPosition");
    sent(&http, "POST", "/2.0/kb_offer/1/kb_position_article");
    drop(http);

    let http = answering(
        "{\"id\": 1, \"amount\": \"5.000000\", \"amount_reserved\": \"5.000000\", \"amount_open\": \"5.000000\", \"amount_completed\": \"5.000000\", \"unit_id\": 1, \"account_id\": 1, \"unit_name\": \"kg\", \"tax_id\": 4, \"tax_value\": \"7.70\", \"text\": \"Apples\", \"unit_price\": \"3.560000\", \"discount_in_percent\": \"0.000000\", \"position_total\": \"17.800000\", \"pos\": 1, \"internal_pos\": 1, \"is_optional\": false, \"article_id\": 3, \"type\": \"KbPositionArticle\", \"parent_id\": null}",
    );
    bexio
        .item_positions()
        .show("kb_offer", 1, 1)
        .await
        .expect("v2ShowItemPosition");
    sent(&http, "GET", "/2.0/kb_offer/1/kb_position_article/1");
    drop(http);

    let http = answering(
        "{\"id\": 1, \"amount\": \"5.000000\", \"amount_reserved\": \"5.000000\", \"amount_open\": \"5.000000\", \"amount_completed\": \"5.000000\", \"unit_id\": 1, \"account_id\": 1, \"unit_name\": \"kg\", \"tax_id\": 4, \"tax_value\": \"7.70\", \"text\": \"Apples\", \"unit_price\": \"3.560000\", \"discount_in_percent\": \"0.000000\", \"position_total\": \"17.800000\", \"pos\": 1, \"internal_pos\": 1, \"is_optional\": false, \"article_id\": 3, \"type\": \"KbPositionArticle\", \"parent_id\": null}",
    );
    bexio
        .item_positions()
        .edit("kb_offer", 1, 1, &Default::default())
        .await
        .expect("v2EditItemPosition");
    sent(&http, "POST", "/2.0/kb_offer/1/kb_position_article/1");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio
        .item_positions()
        .delete("kb_offer", 1, 1)
        .await
        .expect("v2DeleteItemPosition");
    sent(&http, "DELETE", "/2.0/kb_offer/1/kb_position_article/1");
    drop(http);
}

#[laravel::test(app = create)]
async fn items(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering(
        "[{\"id\": 4, \"user_id\": 1, \"article_type_id\": 1, \"contact_id\": 14, \"deliverer_code\": null, \"deliverer_name\": null, \"deliverer_description\": null, \"intern_code\": \"wh-2019\", \"intern_name\": \"Webhosting\", \"intern_description\": null, \"purchase_price\": null, \"sale_price\": null, \"purchase_total\": null, \"sale_total\": null, \"currency_id\": null, \"tax_income_id\": null, \"tax_id\": null, \"tax_expense_id\": null, \"unit_id\": null, \"is_stock\": false, \"stock_id\": null, \"stock_place_id\": null, \"stock_nr\": 0, \"stock_min_nr\": 0, \"stock_reserved_nr\": 0, \"stock_available_nr\": 0, \"stock_picked_nr\": 0, \"stock_disposed_nr\": 0, \"stock_ordered_nr\": 0, \"width\": null, \"height\": null, \"weight\": null, \"volume\": null, \"html_text\": null, \"remarks\": null, \"delivery_price\": null, \"article_group_id\": null, \"account_id\": null, \"expense_account_id\": null}]",
    );
    bexio
        .items()
        .list(&Default::default())
        .await
        .expect("v2ListItems");
    sent(&http, "GET", "/2.0/article");
    drop(http);

    let http = answering(
        "{\"id\": 4, \"user_id\": 1, \"article_type_id\": 1, \"contact_id\": 14, \"deliverer_code\": null, \"deliverer_name\": null, \"deliverer_description\": null, \"intern_code\": \"wh-2019\", \"intern_name\": \"Webhosting\", \"intern_description\": null, \"purchase_price\": null, \"sale_price\": null, \"purchase_total\": null, \"sale_total\": null, \"currency_id\": null, \"tax_income_id\": null, \"tax_id\": null, \"tax_expense_id\": null, \"unit_id\": null, \"is_stock\": false, \"stock_id\": null, \"stock_place_id\": null, \"stock_nr\": 0, \"stock_min_nr\": 0, \"stock_reserved_nr\": 0, \"stock_available_nr\": 0, \"stock_picked_nr\": 0, \"stock_disposed_nr\": 0, \"stock_ordered_nr\": 0, \"width\": null, \"height\": null, \"weight\": null, \"volume\": null, \"html_text\": null, \"remarks\": null, \"delivery_price\": null, \"article_group_id\": null, \"account_id\": null, \"expense_account_id\": null}",
    );
    bexio
        .items()
        .create(&Default::default())
        .await
        .expect("v2CreateItem");
    sent(&http, "POST", "/2.0/article");
    drop(http);

    let http = answering(
        "[{\"id\": 4, \"user_id\": 1, \"article_type_id\": 1, \"contact_id\": 14, \"deliverer_code\": null, \"deliverer_name\": null, \"deliverer_description\": null, \"intern_code\": \"wh-2019\", \"intern_name\": \"Webhosting\", \"intern_description\": null, \"purchase_price\": null, \"sale_price\": null, \"purchase_total\": null, \"sale_total\": null, \"currency_id\": null, \"tax_income_id\": null, \"tax_id\": null, \"tax_expense_id\": null, \"unit_id\": null, \"is_stock\": false, \"stock_id\": null, \"stock_place_id\": null, \"stock_nr\": 0, \"stock_min_nr\": 0, \"stock_reserved_nr\": 0, \"stock_available_nr\": 0, \"stock_picked_nr\": 0, \"stock_disposed_nr\": 0, \"stock_ordered_nr\": 0, \"width\": null, \"height\": null, \"weight\": null, \"volume\": null, \"html_text\": null, \"remarks\": null, \"delivery_price\": null, \"article_group_id\": null, \"account_id\": null, \"expense_account_id\": null}]",
    );
    bexio
        .items()
        .search(&Search::new().like("name", "sample"), &Default::default())
        .await
        .expect("v2SearchItems");
    sent(&http, "POST", "/2.0/article/search");
    drop(http);

    let http = answering(
        "{\"id\": 4, \"user_id\": 1, \"article_type_id\": 1, \"contact_id\": 14, \"deliverer_code\": null, \"deliverer_name\": null, \"deliverer_description\": null, \"intern_code\": \"wh-2019\", \"intern_name\": \"Webhosting\", \"intern_description\": null, \"purchase_price\": null, \"sale_price\": null, \"purchase_total\": null, \"sale_total\": null, \"currency_id\": null, \"tax_income_id\": null, \"tax_id\": null, \"tax_expense_id\": null, \"unit_id\": null, \"is_stock\": false, \"stock_id\": null, \"stock_place_id\": null, \"stock_nr\": 0, \"stock_min_nr\": 0, \"stock_reserved_nr\": 0, \"stock_available_nr\": 0, \"stock_picked_nr\": 0, \"stock_disposed_nr\": 0, \"stock_ordered_nr\": 0, \"width\": null, \"height\": null, \"weight\": null, \"volume\": null, \"html_text\": null, \"remarks\": null, \"delivery_price\": null, \"article_group_id\": null, \"account_id\": null, \"expense_account_id\": null}",
    );
    bexio.items().show(1).await.expect("v2ShowItem");
    sent(&http, "GET", "/2.0/article/1");
    drop(http);

    let http = answering(
        "{\"id\": 4, \"user_id\": 1, \"article_type_id\": 1, \"contact_id\": 14, \"deliverer_code\": null, \"deliverer_name\": null, \"deliverer_description\": null, \"intern_code\": \"wh-2019\", \"intern_name\": \"Webhosting\", \"intern_description\": null, \"purchase_price\": null, \"sale_price\": null, \"purchase_total\": null, \"sale_total\": null, \"currency_id\": null, \"tax_income_id\": null, \"tax_id\": null, \"tax_expense_id\": null, \"unit_id\": null, \"is_stock\": false, \"stock_id\": null, \"stock_place_id\": null, \"stock_nr\": 0, \"stock_min_nr\": 0, \"stock_reserved_nr\": 0, \"stock_available_nr\": 0, \"stock_picked_nr\": 0, \"stock_disposed_nr\": 0, \"stock_ordered_nr\": 0, \"width\": null, \"height\": null, \"weight\": null, \"volume\": null, \"html_text\": null, \"remarks\": null, \"delivery_price\": null, \"article_group_id\": null, \"account_id\": null, \"expense_account_id\": null}",
    );
    bexio
        .items()
        .edit(1, &Default::default())
        .await
        .expect("v2EditItem");
    sent(&http, "POST", "/2.0/article/1");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio.items().delete(1).await.expect("DeleteItem");
    sent(&http, "DELETE", "/2.0/article/1");
    drop(http);
}

#[laravel::test(app = create)]
async fn languages(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering(
        "[{\"id\": 1, \"name\": \"German\", \"decimal_point\": \".\", \"thousands_separator\": \"'\", \"date_format_id\": 1, \"date_format\": \"d.m.Y\", \"iso_639_1\": \"de\"}]",
    );
    bexio
        .languages()
        .list(&Default::default())
        .await
        .expect("v2ListLanguages");
    sent(&http, "GET", "/2.0/language");
    drop(http);

    let http = answering(
        "[{\"id\": 1, \"name\": \"German\", \"decimal_point\": \".\", \"thousands_separator\": \"'\", \"date_format_id\": 1, \"date_format\": \"d.m.Y\", \"iso_639_1\": \"de\"}]",
    );
    bexio
        .languages()
        .search(&Search::new().like("name", "sample"), &Default::default())
        .await
        .expect("v2SearchLanguages");
    sent(&http, "POST", "/2.0/language/search");
    drop(http);
}

#[laravel::test(app = create)]
async fn manual_entries(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering(
        "[{\"id\": 1, \"type\": \"manual_single_entry\", \"date\": \"2019-11-17\", \"reference_nr\": \"Booking BA-22\", \"created_by_user_id\": 1, \"edited_by_user_id\": 1, \"entries\": [{\"id\": 32, \"date\": \"2019-11-17\", \"debit_account_id\": 77, \"credit_account_id\": 139, \"tax_id\": 3, \"tax_account_id\": 77, \"description\": \"Payment for client Smith\", \"amount\": 328.25, \"currency_id\": 1, \"base_currency_id\": 1, \"currency_factor\": 1, \"base_currency_amount\": 328.25, \"created_by_user_id\": 1, \"edited_by_user_id\": 1}], \"is_locked\": false, \"locked_info\": \"closed_business_year\"}]",
    );
    bexio
        .manual_entries()
        .list(&Default::default())
        .await
        .expect("ListManualEntries");
    sent(&http, "GET", "/3.0/accounting/manual_entries");
    drop(http);

    let http = answering(
        "{\"id\": 1, \"type\": \"manual_single_entry\", \"date\": \"2019-11-17\", \"reference_nr\": \"Booking BA-22\", \"created_by_user_id\": 1, \"edited_by_user_id\": 1, \"entries\": [{\"id\": 32, \"date\": \"2019-11-17\", \"debit_account_id\": 77, \"credit_account_id\": 139, \"tax_id\": 3, \"tax_account_id\": 77, \"description\": \"Payment for client Smith\", \"amount\": 328.25, \"currency_id\": 1, \"base_currency_id\": 1, \"currency_factor\": 1, \"base_currency_amount\": 328.25, \"created_by_user_id\": 1, \"edited_by_user_id\": 1}], \"is_locked\": false, \"locked_info\": \"closed_business_year\"}",
    );
    bexio
        .manual_entries()
        .create(&Default::default())
        .await
        .expect("CreateManualEntry");
    sent(&http, "POST", "/3.0/accounting/manual_entries");
    drop(http);

    let http = answering(
        "{\"id\": 1, \"type\": \"manual_single_entry\", \"date\": \"2019-11-17\", \"reference_nr\": \"Booking BA-22\", \"created_by_user_id\": 1, \"edited_by_user_id\": 1, \"entries\": [{\"id\": 32, \"date\": \"2019-11-17\", \"debit_account_id\": 77, \"credit_account_id\": 139, \"tax_id\": 3, \"tax_account_id\": 77, \"description\": \"Payment for client Smith\", \"amount\": 328.25, \"currency_id\": 1, \"base_currency_id\": 1, \"currency_factor\": 1, \"base_currency_amount\": 328.25, \"created_by_user_id\": 1, \"edited_by_user_id\": 1}], \"is_locked\": false, \"locked_info\": \"closed_business_year\"}",
    );
    bexio
        .manual_entries()
        .update(1, &Default::default())
        .await
        .expect("UpdateManualEntry");
    sent(&http, "PUT", "/3.0/accounting/manual_entries/1");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio
        .manual_entries()
        .delete(1)
        .await
        .expect("DeleteManualEntry");
    sent(&http, "DELETE", "/3.0/accounting/manual_entries/1");
    drop(http);

    let http = answering("{\"next_ref_nr\": \"Booking BA-22\"}");
    bexio
        .manual_entries()
        .get_next_reference_number()
        .await
        .expect("GetNextReferenceNumber");
    sent(&http, "GET", "/3.0/accounting/manual_entries/next_ref_nr");
    drop(http);

    let http = answering(
        "[{\"id\": 1, \"uuid\": \"474cc93a-2d6f-47e9-bd3f-a5b5a1941314\", \"name\": \"screenshot\", \"size_in_bytes\": 218476, \"extension\": \"png\", \"mime_type\": \"image/png\", \"uploader_email\": \"contact@example.org\", \"user_id\": 1, \"is_archived\": false, \"source_id\": 2, \"source_type\": \"web\", \"is_referenced\": false, \"created_at\": \"2018-06-09T08:52:10+00:00\"}]",
    );
    bexio
        .manual_entries()
        .list_files(1, 1, &Default::default())
        .await
        .expect("ListManualEntryFiles");
    sent(
        &http,
        "GET",
        "/3.0/accounting/manual_entries/1/entries/1/files",
    );
    drop(http);

    let http = answering(
        "[{\"id\": 1, \"uuid\": \"474cc93a-2d6f-47e9-bd3f-a5b5a1941314\", \"name\": \"screenshot\", \"size_in_bytes\": 218476, \"extension\": \"png\", \"mime_type\": \"image/png\", \"uploader_email\": \"contact@example.org\", \"user_id\": 1, \"is_archived\": false, \"source_id\": 2, \"source_type\": \"web\", \"is_referenced\": false, \"created_at\": \"2018-06-09T08:52:10+00:00\"}]",
    );
    bexio
        .manual_entries()
        .upload_file(1, 1, &Upload::new("sample.pdf", b"sample".to_vec()))
        .await
        .expect("UploadManualEntryFile");
    sent(
        &http,
        "POST",
        "/3.0/accounting/manual_entries/1/entries/1/files",
    );
    drop(http);

    let http = answering(
        "{\"id\": 1, \"uuid\": \"474cc93a-2d6f-47e9-bd3f-a5b5a1941314\", \"name\": \"screenshot\", \"size_in_bytes\": 218476, \"extension\": \"png\", \"mime_type\": \"image/png\", \"uploader_email\": \"contact@example.org\", \"user_id\": 1, \"is_archived\": false, \"source_id\": 2, \"source_type\": \"web\", \"is_referenced\": false, \"created_at\": \"2018-06-09T08:52:10+00:00\", \"data\": \"iVBORw0KGgoAAAANSUhEUgAAAQAAAAEACAIAAADTED8xAAAACXBIWXMAAABIAAAASABGyWs+AAACu0lEQVR42u3TAQkAMBDEsHuYf80T0oRa6G07qdrbDbIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYC0DxplBfxP7XIvAAAAAElFTkSuQmCC\"}",
    );
    bexio
        .manual_entries()
        .show_file(1, 1, 1)
        .await
        .expect("ShowManualEntryFile");
    sent(
        &http,
        "GET",
        "/3.0/accounting/manual_entries/1/entries/1/files/1",
    );
    drop(http);

    let http = answering("{\"success\": true}");
    bexio
        .manual_entries()
        .delete_file(1, 1, 1)
        .await
        .expect("DeleteManualEntryFile");
    sent(
        &http,
        "DELETE",
        "/3.0/accounting/manual_entries/1/entries/1/files/1",
    );
    drop(http);

    let http = answering(
        "[{\"id\": 1, \"uuid\": \"474cc93a-2d6f-47e9-bd3f-a5b5a1941314\", \"name\": \"screenshot\", \"size_in_bytes\": 218476, \"extension\": \"png\", \"mime_type\": \"image/png\", \"uploader_email\": \"contact@example.org\", \"user_id\": 1, \"is_archived\": false, \"source_id\": 2, \"source_type\": \"web\", \"is_referenced\": false, \"created_at\": \"2018-06-09T08:52:10+00:00\"}]",
    );
    bexio
        .manual_entries()
        .list_compound_files(1, &Default::default())
        .await
        .expect("ListManualCompoundEntryFiles");
    sent(&http, "GET", "/3.0/accounting/manual_entries/1/files");
    drop(http);

    let http = answering(
        "[{\"id\": 1, \"uuid\": \"474cc93a-2d6f-47e9-bd3f-a5b5a1941314\", \"name\": \"screenshot\", \"size_in_bytes\": 218476, \"extension\": \"png\", \"mime_type\": \"image/png\", \"uploader_email\": \"contact@example.org\", \"user_id\": 1, \"is_archived\": false, \"source_id\": 2, \"source_type\": \"web\", \"is_referenced\": false, \"created_at\": \"2018-06-09T08:52:10+00:00\"}]",
    );
    bexio
        .manual_entries()
        .upload_compound_file(1, &Upload::new("sample.pdf", b"sample".to_vec()))
        .await
        .expect("UploadManualCompoundEntryFile");
    sent(&http, "POST", "/3.0/accounting/manual_entries/1/files");
    drop(http);

    let http = answering(
        "{\"id\": 1, \"uuid\": \"474cc93a-2d6f-47e9-bd3f-a5b5a1941314\", \"name\": \"screenshot\", \"size_in_bytes\": 218476, \"extension\": \"png\", \"mime_type\": \"image/png\", \"uploader_email\": \"contact@example.org\", \"user_id\": 1, \"is_archived\": false, \"source_id\": 2, \"source_type\": \"web\", \"is_referenced\": false, \"created_at\": \"2018-06-09T08:52:10+00:00\", \"data\": \"iVBORw0KGgoAAAANSUhEUgAAAQAAAAEACAIAAADTED8xAAAACXBIWXMAAABIAAAASABGyWs+AAACu0lEQVR42u3TAQkAMBDEsHuYf80T0oRa6G07qdrbDbIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYA0A5BmANIMQJoBSDMAaQYgzQCkGYC0DxplBfxP7XIvAAAAAElFTkSuQmCC\"}",
    );
    bexio
        .manual_entries()
        .show_compound_file(1, 1)
        .await
        .expect("ShowManualCompoundEntryFile");
    sent(&http, "GET", "/3.0/accounting/manual_entries/1/files/1");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio
        .manual_entries()
        .delete_compound_file(1, 1)
        .await
        .expect("DeleteManualCompoundEntryFile");
    sent(&http, "DELETE", "/3.0/accounting/manual_entries/1/files/1");
    drop(http);
}

#[laravel::test(app = create)]
async fn notes(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering(
        "[{\"id\": 4, \"user_id\": 1, \"event_start\": \"2019-01-16 14:20:00\", \"subject\": \"API conception\", \"info\": \"sample\", \"contact_id\": 14, \"project_id\": null, \"pr_project_id\": null, \"entry_id\": null, \"module_id\": null}]",
    );
    bexio
        .notes()
        .list(&Default::default())
        .await
        .expect("v2ListNotes");
    sent(&http, "GET", "/2.0/note");
    drop(http);

    let http = answering(
        "{\"id\": 4, \"user_id\": 1, \"event_start\": \"2019-01-16 14:20:00\", \"subject\": \"API conception\", \"info\": \"sample\", \"contact_id\": 14, \"project_id\": null, \"pr_project_id\": null, \"entry_id\": null, \"module_id\": null}",
    );
    bexio
        .notes()
        .create(&Default::default())
        .await
        .expect("v2CreateNote");
    sent(&http, "POST", "/2.0/note");
    drop(http);

    let http = answering(
        "[{\"id\": 4, \"user_id\": 1, \"event_start\": \"2019-01-16 14:20:00\", \"subject\": \"API conception\", \"info\": \"sample\", \"contact_id\": 14, \"project_id\": null, \"pr_project_id\": null, \"entry_id\": null, \"module_id\": null}]",
    );
    bexio
        .notes()
        .search(&Search::new().like("name", "sample"), &Default::default())
        .await
        .expect("v2SearchNotes");
    sent(&http, "POST", "/2.0/note/search");
    drop(http);

    let http = answering(
        "{\"id\": 4, \"user_id\": 1, \"event_start\": \"2019-01-16 14:20:00\", \"subject\": \"API conception\", \"info\": \"sample\", \"contact_id\": 14, \"project_id\": null, \"pr_project_id\": null, \"entry_id\": null, \"module_id\": null}",
    );
    bexio.notes().show(1).await.expect("v2ShowNote");
    sent(&http, "GET", "/2.0/note/1");
    drop(http);

    let http = answering(
        "{\"id\": 4, \"user_id\": 1, \"event_start\": \"2019-01-16 14:20:00\", \"subject\": \"API conception\", \"info\": \"sample\", \"contact_id\": 14, \"project_id\": null, \"pr_project_id\": null, \"entry_id\": null, \"module_id\": null}",
    );
    bexio
        .notes()
        .edit(1, &Default::default())
        .await
        .expect("v2EditNote");
    sent(&http, "POST", "/2.0/note/1");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio.notes().delete(1).await.expect("DeleteNote");
    sent(&http, "DELETE", "/2.0/note/1");
    drop(http);
}

#[laravel::test(app = create)]
async fn orders(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering(
        "[{\"id\": 4, \"document_nr\": \"AU-00001\", \"title\": null, \"contact_id\": 14, \"contact_sub_id\": null, \"user_id\": 1, \"project_id\": null, \"pr_project_id\": null, \"logopaper_id\": 1, \"language_id\": 1, \"bank_account_id\": 1, \"currency_id\": 1, \"payment_type_id\": 1, \"header\": \"Thank you very much for your inquiry. We would be pleased to make you the following offer:\", \"footer\": \"We hope that our offer meets your expectations and will be happy to answer your questions.\", \"total_gross\": \"17.800000\", \"total_net\": \"17.800000\", \"total_taxes\": \"1.3706\", \"total\": \"19.150000\", \"total_rounding_difference\": -0.02, \"mwst_type\": 0, \"mwst_is_net\": true, \"show_position_taxes\": false, \"is_valid_from\": \"2019-06-24\", \"contact_address\": \"Muster AG\\nMusterstrasse 15\\n8640 Rapperswil\", \"contact_address_manual\": \"UTA Immobilien AG\\nStadtturmstrasse 15\\n5400 Baden\", \"delivery_address_type\": 0, \"delivery_address\": \"Muster AG\\nMusterstrasse 15\\n8640 Rapperswil\", \"delivery_address_manual\": \"bexio AG\\nAlte Jonastrasse 24\\n8640 Rapperswil-Jona\", \"kb_item_status_id\": 5, \"is_recurring\": false, \"api_reference\": null, \"viewed_by_client_at\": null, \"updated_at\": \"2019-04-08 13:17:32\", \"template_slug\": \"581a8010821e01426b8b456b\", \"taxs\": [{\"percentage\": \"7.70\", \"value\": \"1.3706\"}], \"network_link\": \"\"}]",
    );
    bexio
        .orders()
        .list(&Default::default())
        .await
        .expect("v2ListOrders");
    sent(&http, "GET", "/2.0/kb_order");
    drop(http);

    let http = answering(
        "{\"id\": 4, \"document_nr\": \"AU-00001\", \"title\": null, \"contact_id\": 14, \"contact_sub_id\": null, \"user_id\": 1, \"project_id\": null, \"pr_project_id\": null, \"logopaper_id\": 1, \"language_id\": 1, \"bank_account_id\": 1, \"currency_id\": 1, \"payment_type_id\": 1, \"header\": \"Thank you very much for your inquiry. We would be pleased to make you the following offer:\", \"footer\": \"We hope that our offer meets your expectations and will be happy to answer your questions.\", \"total_gross\": \"17.800000\", \"total_net\": \"17.800000\", \"total_taxes\": \"1.3706\", \"total\": \"19.150000\", \"total_rounding_difference\": -0.02, \"mwst_type\": 0, \"mwst_is_net\": true, \"show_position_taxes\": false, \"is_valid_from\": \"2019-06-24\", \"contact_address\": \"Muster AG\\nMusterstrasse 15\\n8640 Rapperswil\", \"contact_address_manual\": \"UTA Immobilien AG\\nStadtturmstrasse 15\\n5400 Baden\", \"delivery_address_type\": 0, \"delivery_address\": \"Muster AG\\nMusterstrasse 15\\n8640 Rapperswil\", \"delivery_address_manual\": \"bexio AG\\nAlte Jonastrasse 24\\n8640 Rapperswil-Jona\", \"kb_item_status_id\": 5, \"is_recurring\": false, \"api_reference\": null, \"viewed_by_client_at\": null, \"updated_at\": \"2019-04-08 13:17:32\", \"template_slug\": \"581a8010821e01426b8b456b\", \"taxs\": [{\"percentage\": \"7.70\", \"value\": \"1.3706\"}], \"network_link\": \"\", \"positions\": [{}]}",
    );
    bexio
        .orders()
        .create(&Default::default())
        .await
        .expect("v2CreateOrder");
    sent(&http, "POST", "/2.0/kb_order");
    drop(http);

    let http = answering(
        "[{\"id\": 4, \"document_nr\": \"AU-00001\", \"title\": null, \"contact_id\": 14, \"contact_sub_id\": null, \"user_id\": 1, \"project_id\": null, \"pr_project_id\": null, \"logopaper_id\": 1, \"language_id\": 1, \"bank_account_id\": 1, \"currency_id\": 1, \"payment_type_id\": 1, \"header\": \"Thank you very much for your inquiry. We would be pleased to make you the following offer:\", \"footer\": \"We hope that our offer meets your expectations and will be happy to answer your questions.\", \"total_gross\": \"17.800000\", \"total_net\": \"17.800000\", \"total_taxes\": \"1.3706\", \"total\": \"19.150000\", \"total_rounding_difference\": -0.02, \"mwst_type\": 0, \"mwst_is_net\": true, \"show_position_taxes\": false, \"is_valid_from\": \"2019-06-24\", \"contact_address\": \"Muster AG\\nMusterstrasse 15\\n8640 Rapperswil\", \"contact_address_manual\": \"UTA Immobilien AG\\nStadtturmstrasse 15\\n5400 Baden\", \"delivery_address_type\": 0, \"delivery_address\": \"Muster AG\\nMusterstrasse 15\\n8640 Rapperswil\", \"delivery_address_manual\": \"bexio AG\\nAlte Jonastrasse 24\\n8640 Rapperswil-Jona\", \"kb_item_status_id\": 5, \"is_recurring\": false, \"api_reference\": null, \"viewed_by_client_at\": null, \"updated_at\": \"2019-04-08 13:17:32\", \"template_slug\": \"581a8010821e01426b8b456b\", \"taxs\": [{\"percentage\": \"7.70\", \"value\": \"1.3706\"}], \"network_link\": \"\"}]",
    );
    bexio
        .orders()
        .search(&Search::new().like("name", "sample"), &Default::default())
        .await
        .expect("v2SearchOrders");
    sent(&http, "POST", "/2.0/kb_order/search");
    drop(http);

    let http = answering(
        "{\"id\": 4, \"document_nr\": \"AU-00001\", \"title\": null, \"contact_id\": 14, \"contact_sub_id\": null, \"user_id\": 1, \"project_id\": null, \"pr_project_id\": null, \"logopaper_id\": 1, \"language_id\": 1, \"bank_account_id\": 1, \"currency_id\": 1, \"payment_type_id\": 1, \"header\": \"Thank you very much for your inquiry. We would be pleased to make you the following offer:\", \"footer\": \"We hope that our offer meets your expectations and will be happy to answer your questions.\", \"total_gross\": \"17.800000\", \"total_net\": \"17.800000\", \"total_taxes\": \"1.3706\", \"total\": \"19.150000\", \"total_rounding_difference\": -0.02, \"mwst_type\": 0, \"mwst_is_net\": true, \"show_position_taxes\": false, \"is_valid_from\": \"2019-06-24\", \"contact_address\": \"Muster AG\\nMusterstrasse 15\\n8640 Rapperswil\", \"contact_address_manual\": \"UTA Immobilien AG\\nStadtturmstrasse 15\\n5400 Baden\", \"delivery_address_type\": 0, \"delivery_address\": \"Muster AG\\nMusterstrasse 15\\n8640 Rapperswil\", \"delivery_address_manual\": \"bexio AG\\nAlte Jonastrasse 24\\n8640 Rapperswil-Jona\", \"kb_item_status_id\": 5, \"is_recurring\": false, \"api_reference\": null, \"viewed_by_client_at\": null, \"updated_at\": \"2019-04-08 13:17:32\", \"template_slug\": \"581a8010821e01426b8b456b\", \"taxs\": [{\"percentage\": \"7.70\", \"value\": \"1.3706\"}], \"network_link\": \"\", \"positions\": [{}]}",
    );
    bexio.orders().show(1).await.expect("v2ShowOrder");
    sent(&http, "GET", "/2.0/kb_order/1");
    drop(http);

    let http = answering(
        "{\"id\": 4, \"document_nr\": \"AU-00001\", \"title\": null, \"contact_id\": 14, \"contact_sub_id\": null, \"user_id\": 1, \"project_id\": null, \"pr_project_id\": null, \"logopaper_id\": 1, \"language_id\": 1, \"bank_account_id\": 1, \"currency_id\": 1, \"payment_type_id\": 1, \"header\": \"Thank you very much for your inquiry. We would be pleased to make you the following offer:\", \"footer\": \"We hope that our offer meets your expectations and will be happy to answer your questions.\", \"total_gross\": \"17.800000\", \"total_net\": \"17.800000\", \"total_taxes\": \"1.3706\", \"total\": \"19.150000\", \"total_rounding_difference\": -0.02, \"mwst_type\": 0, \"mwst_is_net\": true, \"show_position_taxes\": false, \"is_valid_from\": \"2019-06-24\", \"contact_address\": \"Muster AG\\nMusterstrasse 15\\n8640 Rapperswil\", \"contact_address_manual\": \"UTA Immobilien AG\\nStadtturmstrasse 15\\n5400 Baden\", \"delivery_address_type\": 0, \"delivery_address\": \"Muster AG\\nMusterstrasse 15\\n8640 Rapperswil\", \"delivery_address_manual\": \"bexio AG\\nAlte Jonastrasse 24\\n8640 Rapperswil-Jona\", \"kb_item_status_id\": 5, \"is_recurring\": false, \"api_reference\": null, \"viewed_by_client_at\": null, \"updated_at\": \"2019-04-08 13:17:32\", \"template_slug\": \"581a8010821e01426b8b456b\", \"taxs\": [{\"percentage\": \"7.70\", \"value\": \"1.3706\"}], \"network_link\": \"\", \"positions\": [{}]}",
    );
    bexio
        .orders()
        .edit(1, &Default::default())
        .await
        .expect("v2EditOrder");
    sent(&http, "POST", "/2.0/kb_order/1");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio.orders().delete(1).await.expect("DeleteOrder");
    sent(&http, "DELETE", "/2.0/kb_order/1");
    drop(http);

    let http = answering(
        "{\"id\": 4, \"document_nr\": \"LS-00001\", \"title\": null, \"contact_id\": 14, \"contact_sub_id\": null, \"user_id\": 1, \"logopaper_id\": 1, \"language_id\": 1, \"bank_account_id\": 1, \"currency_id\": 1, \"header\": \"Thank you very much for your inquiry.:\", \"footer\": \"We hope that our delivery meets your expectations and will be happy to answer your questions.\", \"total_gross\": \"17.800000\", \"total_net\": \"17.800000\", \"total_taxes\": \"1.3706\", \"total\": \"19.150000\", \"total_rounding_difference\": -0.02, \"mwst_type\": 0, \"mwst_is_net\": true, \"is_valid_from\": \"2019-06-24\", \"contact_address\": \"Muster AG\\nMusterstrasse 15\\n8640 Rapperswil\", \"delivery_address_type\": 0, \"delivery_address\": \"Muster AG\\nMusterstrasse 15\\n8640 Rapperswil\", \"kb_item_status_id\": 10, \"api_reference\": null, \"viewed_by_client_at\": null, \"updated_at\": \"2019-04-08 13:17:32\", \"taxs\": [{\"percentage\": \"7.70\", \"value\": \"1.3706\"}], \"positions\": [{}]}",
    );
    bexio
        .orders()
        .create_delivery(1, &Default::default())
        .await
        .expect("v2CreateDeliveryFromOrder");
    sent(&http, "POST", "/2.0/kb_order/1/delivery");
    drop(http);

    let http = answering(
        "{\"id\": 4, \"document_nr\": \"RE-00001\", \"title\": null, \"contact_id\": 14, \"contact_sub_id\": null, \"user_id\": 1, \"project_id\": null, \"pr_project_id\": null, \"logopaper_id\": 1, \"language_id\": 1, \"bank_account_id\": 1, \"currency_id\": 1, \"payment_type_id\": 1, \"header\": \"Thank you very much for your inquiry. We would be pleased to make you the following offer:\", \"footer\": \"We hope that our offer meets your expectations and will be happy to answer your questions.\", \"total_gross\": \"17.800000\", \"total_net\": \"17.800000\", \"total_taxes\": \"1.3706\", \"total_received_payments\": \"0.000000\", \"total_credit_vouchers\": \"0.000000\", \"total_remaining_payments\": \"19.150000\", \"total\": \"19.150000\", \"total_rounding_difference\": -0.02, \"mwst_type\": 0, \"mwst_is_net\": true, \"show_position_taxes\": false, \"is_valid_from\": \"2019-06-24\", \"is_valid_to\": \"2019-07-24\", \"contact_address\": \"Muster AG\\nMusterstrasse 15\\n8640 Rapperswil\", \"contact_address_manual\": \"bexio AG\\nAlte Jonastrasse 24\\n8640 Rapperswil-Jona\", \"kb_item_status_id\": 3, \"reference\": null, \"api_reference\": null, \"viewed_by_client_at\": null, \"updated_at\": \"2019-04-08 13:17:32\", \"esr_id\": 1, \"qr_invoice_id\": 1, \"template_slug\": \"581a8010821e01426b8b456b\", \"taxs\": [{\"percentage\": \"7.70\", \"value\": \"1.3706\"}], \"network_link\": \"\", \"positions\": [{}]}",
    );
    bexio
        .orders()
        .create_invoice(1, &Default::default())
        .await
        .expect("v2CreateInvoiceFromOrder");
    sent(&http, "POST", "/2.0/kb_order/1/invoice");
    drop(http);

    let http = answering(
        "{\"name\": \"document-00005.pdf\", \"size\": 9768, \"mime\": \"application/pdf\", \"content\": \"R0lGODlhAQABAIAAAAUEBAAAACwAAAAAAQABAAACAkQBADs=\"}",
    );
    bexio
        .orders()
        .show_pdf(1, &Default::default())
        .await
        .expect("v2ShowOrderPDF");
    sent(&http, "GET", "/2.0/kb_order/1/pdf");
    drop(http);

    let http =
        answering("{\"start\": \"2019-01-01\", \"end\": \"2019-12-31\", \"repetition\": {}}");
    bexio
        .orders()
        .show_repetition(1)
        .await
        .expect("v2ShowOrderRepetition");
    sent(&http, "GET", "/2.0/kb_order/1/repetition");
    drop(http);

    let http =
        answering("{\"start\": \"2019-01-01\", \"end\": \"2019-12-31\", \"repetition\": {}}");
    bexio
        .orders()
        .edit_repetition(1, &Default::default())
        .await
        .expect("v2EditOrderRepetition");
    sent(&http, "POST", "/2.0/kb_order/1/repetition");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio
        .orders()
        .delete_repetition(1)
        .await
        .expect("DeleteOrderRepetition");
    sent(&http, "DELETE", "/2.0/kb_order/1/repetition");
    drop(http);
}

#[laravel::test(app = create)]
async fn outgoing_payment(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering(
        "{\"data\": {\"id\": \"sample\", \"bill_id\": \"sample\", \"payment_type\": \"IBAN\", \"status\": \"PENDING\", \"execution_date\": \"sample\", \"amount\": 1.5, \"sender_bank_account_id\": 1, \"receiver_account_no\": \"sample\", \"receiver_iban\": \"sample\", \"banking_payment_id\": \"sample\", \"transaction_id\": \"sample\"}, \"paging\": {\"page\": 1, \"page_size\": 1, \"page_count\": 1, \"item_count\": 1}}",
    );
    bexio
        .outgoing_payment()
        .list(&Default::default())
        .await
        .expect("ApiOutgoingPaymentList_GET");
    sent(&http, "GET", "/4.0/purchase/outgoing-payments");
    drop(http);

    let http = answering(
        "{\"id\": \"sample\", \"status\": \"PENDING\", \"created_at\": \"sample\", \"bill_id\": \"sample\", \"payment_type\": \"IBAN\", \"execution_date\": \"sample\", \"amount\": 1.5, \"currency_code\": \"sample\", \"exchange_rate\": 1.5, \"note\": \"sample\", \"sender_bank_account_id\": 1, \"sender_iban\": \"sample\", \"sender_name\": \"sample\", \"sender_street\": \"sample\", \"sender_house_no\": \"sample\", \"sender_city\": \"sample\", \"sender_postcode\": \"sample\", \"sender_country_code\": \"sample\", \"sender_bc_no\": \"sample\", \"sender_bank_no\": \"sample\", \"sender_bank_name\": \"sample\", \"receiver_account_no\": \"sample\", \"receiver_iban\": \"sample\", \"receiver_name\": \"sample\", \"receiver_street\": \"sample\", \"receiver_house_no\": \"sample\", \"receiver_city\": \"sample\", \"receiver_postcode\": \"sample\", \"receiver_country_code\": \"sample\", \"receiver_bc_no\": \"sample\", \"receiver_bank_no\": \"sample\", \"receiver_bank_name\": \"sample\", \"fee_type\": \"BY_SENDER\", \"is_salary_payment\": true, \"reference_no\": \"sample\", \"message\": \"sample\", \"booking_text\": \"sample\", \"banking_payment_id\": \"sample\", \"banking_payment_entry_id\": \"sample\", \"transaction_id\": \"sample\"}",
    );
    bexio
        .outgoing_payment()
        .create(&Default::default())
        .await
        .expect("ApiOutgoingPayment_POST");
    sent(&http, "POST", "/4.0/purchase/outgoing-payments");
    drop(http);

    let http = answering(
        "{\"id\": \"sample\", \"status\": \"PENDING\", \"created_at\": \"sample\", \"bill_id\": \"sample\", \"payment_type\": \"IBAN\", \"execution_date\": \"sample\", \"amount\": 1.5, \"currency_code\": \"sample\", \"exchange_rate\": 1.5, \"note\": \"sample\", \"sender_bank_account_id\": 1, \"sender_iban\": \"sample\", \"sender_name\": \"sample\", \"sender_street\": \"sample\", \"sender_house_no\": \"sample\", \"sender_city\": \"sample\", \"sender_postcode\": \"sample\", \"sender_country_code\": \"sample\", \"sender_bc_no\": \"sample\", \"sender_bank_no\": \"sample\", \"sender_bank_name\": \"sample\", \"receiver_account_no\": \"sample\", \"receiver_iban\": \"sample\", \"receiver_name\": \"sample\", \"receiver_street\": \"sample\", \"receiver_house_no\": \"sample\", \"receiver_city\": \"sample\", \"receiver_postcode\": \"sample\", \"receiver_country_code\": \"sample\", \"receiver_bc_no\": \"sample\", \"receiver_bank_no\": \"sample\", \"receiver_bank_name\": \"sample\", \"fee_type\": \"BY_SENDER\", \"is_salary_payment\": true, \"reference_no\": \"sample\", \"message\": \"sample\", \"booking_text\": \"sample\", \"banking_payment_id\": \"sample\", \"banking_payment_entry_id\": \"sample\", \"transaction_id\": \"sample\"}",
    );
    bexio
        .outgoing_payment()
        .update(&Default::default())
        .await
        .expect("ApiOutgoingPayment_PUT");
    sent(&http, "PUT", "/4.0/purchase/outgoing-payments");
    drop(http);

    let http = answering(
        "{\"id\": \"sample\", \"status\": \"PENDING\", \"created_at\": \"sample\", \"bill_id\": \"sample\", \"payment_type\": \"IBAN\", \"execution_date\": \"sample\", \"amount\": 1.5, \"currency_code\": \"sample\", \"exchange_rate\": 1.5, \"note\": \"sample\", \"sender_bank_account_id\": 1, \"sender_iban\": \"sample\", \"sender_name\": \"sample\", \"sender_street\": \"sample\", \"sender_house_no\": \"sample\", \"sender_city\": \"sample\", \"sender_postcode\": \"sample\", \"sender_country_code\": \"sample\", \"sender_bc_no\": \"sample\", \"sender_bank_no\": \"sample\", \"sender_bank_name\": \"sample\", \"receiver_account_no\": \"sample\", \"receiver_iban\": \"sample\", \"receiver_name\": \"sample\", \"receiver_street\": \"sample\", \"receiver_house_no\": \"sample\", \"receiver_city\": \"sample\", \"receiver_postcode\": \"sample\", \"receiver_country_code\": \"sample\", \"receiver_bc_no\": \"sample\", \"receiver_bank_no\": \"sample\", \"receiver_bank_name\": \"sample\", \"fee_type\": \"BY_SENDER\", \"is_salary_payment\": true, \"reference_no\": \"sample\", \"message\": \"sample\", \"booking_text\": \"sample\", \"banking_payment_id\": \"sample\", \"banking_payment_entry_id\": \"sample\", \"transaction_id\": \"sample\"}",
    );
    bexio
        .outgoing_payment()
        .show("sample")
        .await
        .expect("ApiOutgoingPayment_GET");
    sent(&http, "GET", "/4.0/purchase/outgoing-payments/sample");
    drop(http);

    let http = answering("null");
    bexio
        .outgoing_payment()
        .delete("sample")
        .await
        .expect("ApiOutgoingPayment_DELETE");
    sent(&http, "DELETE", "/4.0/purchase/outgoing-payments/sample");
    drop(http);
}

#[laravel::test(app = create)]
async fn pagebreak_positions(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering(
        "[{\"id\": 1, \"internal_pos\": 1, \"is_optional\": false, \"pagebreak\": true, \"type\": \"KbPositionPagebreak\", \"parent_id\": null}]",
    );
    bexio
        .pagebreak_positions()
        .list("kb_offer", 1, &Default::default())
        .await
        .expect("v2ListPagebreakPositions");
    sent(&http, "GET", "/2.0/kb_offer/1/kb_position_pagebreak");
    drop(http);

    let http = answering(
        "{\"id\": 1, \"internal_pos\": 1, \"is_optional\": false, \"pagebreak\": true, \"type\": \"KbPositionPagebreak\", \"parent_id\": null}",
    );
    bexio
        .pagebreak_positions()
        .create("kb_offer", 1, &Default::default())
        .await
        .expect("v2CreatePagebreakPosition");
    sent(&http, "POST", "/2.0/kb_offer/1/kb_position_pagebreak");
    drop(http);

    let http = answering(
        "{\"id\": 1, \"internal_pos\": 1, \"is_optional\": false, \"pagebreak\": true, \"type\": \"KbPositionPagebreak\", \"parent_id\": null}",
    );
    bexio
        .pagebreak_positions()
        .show("kb_offer", 1, 1)
        .await
        .expect("v2ShowPagebreakPosition");
    sent(&http, "GET", "/2.0/kb_offer/1/kb_position_pagebreak/1");
    drop(http);

    let http = answering(
        "{\"id\": 1, \"internal_pos\": 1, \"is_optional\": false, \"pagebreak\": true, \"type\": \"KbPositionPagebreak\", \"parent_id\": null}",
    );
    bexio
        .pagebreak_positions()
        .edit("kb_offer", 1, 1, &Default::default())
        .await
        .expect("v2EditPagebreakPosition");
    sent(&http, "POST", "/2.0/kb_offer/1/kb_position_pagebreak/1");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio
        .pagebreak_positions()
        .delete("kb_offer", 1, 1)
        .await
        .expect("v2DeletePagebreakPosition");
    sent(&http, "DELETE", "/2.0/kb_offer/1/kb_position_pagebreak/1");
    drop(http);
}

#[laravel::test(app = create)]
async fn payment_types(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering("[{\"id\": 1, \"name\": \"Cash\"}]");
    bexio
        .payment_types()
        .list(&Default::default())
        .await
        .expect("v2ListPaymentTypes");
    sent(&http, "GET", "/2.0/payment_type");
    drop(http);

    let http = answering("[{\"id\": 1, \"name\": \"Cash\"}]");
    bexio
        .payment_types()
        .search(&Search::new().like("name", "sample"), &Default::default())
        .await
        .expect("v2SearchPaymentTypes");
    sent(&http, "POST", "/2.0/payment_type/search");
    drop(http);
}

#[laravel::test(app = create)]
async fn payments(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering(
        "{\"id\": 1, \"uuid\": \"sample\", \"sender\": {\"id\": 1, \"uuid\": \"sample\", \"iban\": \"sample\"}, \"recipient\": {\"name\": \"John Doe / John Doe Company Name\", \"iban\": \"CH3000784295116252003\", \"address\": {\"street_name\": \"Föhrenstrasse\", \"house_number\": \"34\", \"zip\": \"5003\", \"city\": \"Zürich\", \"country_code\": \"sample\"}}, \"amount\": \"10.5858\", \"currency\": \"CHF\", \"execution_date\": \"2022-02-01\", \"allowance\": \"fee_paid_by_payer\", \"is_salary\": true, \"instruction_id\": \"sample\", \"purchase_reference\": {\"bill_id\": \"sample\", \"bill_payment_id\": \"sample\"}, \"document_no\": \"0000044\", \"qr_reference_number\": \"RF95000000000000000000011 / CH4431999123000889012\", \"additional_information\": \"sample\", \"status\": \"open\", \"type\": \"iban\", \"due_date\": \"2022-02-01\", \"created_at\": \"sample\", \"is_editing_restricted\": true}",
    );
    bexio
        .payments()
        .list(&Default::default())
        .await
        .expect("NewFetchAllPayments");
    sent(&http, "GET", "/4.0/banking/payments");
    drop(http);

    let http = answering(
        "{\"id\": 1, \"uuid\": \"sample\", \"sender\": {\"id\": 1, \"uuid\": \"sample\", \"iban\": \"sample\"}, \"recipient\": {\"name\": \"John Doe / John Doe Company Name\", \"iban\": \"CH3000784295116252003\", \"address\": {\"street_name\": \"Föhrenstrasse\", \"house_number\": \"34\", \"zip\": \"5003\", \"city\": \"Zürich\", \"country_code\": \"sample\"}}, \"amount\": \"10.5858\", \"currency\": \"CHF\", \"execution_date\": \"2022-02-01\", \"allowance\": \"fee_paid_by_payer\", \"is_salary\": true, \"instruction_id\": \"sample\", \"purchase_reference\": {\"bill_id\": \"sample\", \"bill_payment_id\": \"sample\"}, \"document_no\": \"0000044\", \"qr_reference_number\": \"RF95000000000000000000011 / CH4431999123000889012\", \"additional_information\": \"sample\", \"status\": \"open\", \"type\": \"iban\", \"due_date\": \"2022-02-01\", \"created_at\": \"sample\", \"is_editing_restricted\": true}",
    );
    bexio
        .payments()
        .create(&Default::default())
        .await
        .expect("NewCreatePayment");
    sent(&http, "POST", "/4.0/banking/payments");
    drop(http);

    let http = answering(
        "{\"id\": 1, \"uuid\": \"sample\", \"sender\": {\"id\": 1, \"uuid\": \"sample\", \"iban\": \"sample\"}, \"recipient\": {\"name\": \"John Doe / John Doe Company Name\", \"iban\": \"CH3000784295116252003\", \"address\": {\"street_name\": \"Föhrenstrasse\", \"house_number\": \"34\", \"zip\": \"5003\", \"city\": \"Zürich\", \"country_code\": \"sample\"}}, \"amount\": \"10.5858\", \"currency\": \"CHF\", \"execution_date\": \"2022-02-01\", \"allowance\": \"fee_paid_by_payer\", \"is_salary\": true, \"instruction_id\": \"sample\", \"purchase_reference\": {\"bill_id\": \"sample\", \"bill_payment_id\": \"sample\"}, \"document_no\": \"0000044\", \"qr_reference_number\": \"RF95000000000000000000011 / CH4431999123000889012\", \"additional_information\": \"sample\", \"status\": \"open\", \"type\": \"iban\", \"due_date\": \"2022-02-01\", \"created_at\": \"sample\", \"is_editing_restricted\": true}",
    );
    bexio
        .payments()
        .show("sample")
        .await
        .expect("NewGetPayment");
    sent(&http, "GET", "/4.0/banking/payments/sample");
    drop(http);

    let http = answering(
        "{\"id\": 1, \"uuid\": \"sample\", \"sender\": {\"id\": 1, \"uuid\": \"sample\", \"iban\": \"sample\"}, \"recipient\": {\"name\": \"John Doe / John Doe Company Name\", \"iban\": \"CH3000784295116252003\", \"address\": {\"street_name\": \"Föhrenstrasse\", \"house_number\": \"34\", \"zip\": \"5003\", \"city\": \"Zürich\", \"country_code\": \"sample\"}}, \"amount\": \"10.5858\", \"currency\": \"CHF\", \"execution_date\": \"2022-02-01\", \"allowance\": \"fee_paid_by_payer\", \"is_salary\": true, \"instruction_id\": \"sample\", \"purchase_reference\": {\"bill_id\": \"sample\", \"bill_payment_id\": \"sample\"}, \"document_no\": \"0000044\", \"qr_reference_number\": \"RF95000000000000000000011 / CH4431999123000889012\", \"additional_information\": \"sample\", \"status\": \"open\", \"type\": \"iban\", \"due_date\": \"2022-02-01\", \"created_at\": \"sample\", \"is_editing_restricted\": true}",
    );
    bexio
        .payments()
        .update("sample", &serde_json::json!({}))
        .await
        .expect("NewUpdatePayment");
    sent(&http, "PUT", "/4.0/banking/payments/sample");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio
        .payments()
        .delete("sample")
        .await
        .expect("NewDeletePayment");
    sent(&http, "DELETE", "/4.0/banking/payments/sample");
    drop(http);

    let http = answering(
        "{\"id\": 1, \"uuid\": \"sample\", \"sender\": {\"id\": 1, \"uuid\": \"sample\", \"iban\": \"sample\"}, \"recipient\": {\"name\": \"John Doe / John Doe Company Name\", \"iban\": \"CH3000784295116252003\", \"address\": {\"street_name\": \"Föhrenstrasse\", \"house_number\": \"34\", \"zip\": \"5003\", \"city\": \"Zürich\", \"country_code\": \"sample\"}}, \"amount\": \"10.5858\", \"currency\": \"CHF\", \"execution_date\": \"2022-02-01\", \"allowance\": \"fee_paid_by_payer\", \"is_salary\": true, \"instruction_id\": \"sample\", \"purchase_reference\": {\"bill_id\": \"sample\", \"bill_payment_id\": \"sample\"}, \"document_no\": \"0000044\", \"qr_reference_number\": \"RF95000000000000000000011 / CH4431999123000889012\", \"additional_information\": \"sample\", \"status\": \"open\", \"type\": \"iban\", \"due_date\": \"2022-02-01\", \"created_at\": \"sample\", \"is_editing_restricted\": true}",
    );
    bexio
        .payments()
        .cancel("sample")
        .await
        .expect("NewCancelPayment");
    sent(&http, "POST", "/4.0/banking/payments/sample/cancel");
    drop(http);
}

#[laravel::test(app = create)]
async fn permissions(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering(
        "{\"components\": [{}], \"permissions\": {\"property\": {\"attribute1\": \"enabled\", \"attribute2\": \"all\", \"attribute3\": \"all\"}}}",
    );
    bexio.permissions().show().await.expect("Permissions");
    sent(&http, "GET", "/3.0/permissions");
    drop(http);
}

#[laravel::test(app = create)]
async fn projects(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering(
        "[{\"id\": 2, \"uuid\": \"046b6c7f-0b8a-43b9-b35d-6489e6daee91\", \"nr\": \"000002\", \"document_nr\": \"project name\", \"name\": \"Villa Kunterbunt\", \"start_date\": \"2019-07-12 00:00:00\", \"end_date\": null, \"comment\": \"\", \"pr_state_id\": 2, \"pr_project_type_id\": 2, \"contact_id\": 2, \"contact_sub_id\": null, \"pr_invoice_type_id\": 3, \"pr_invoice_type_amount\": \"230.00\", \"pr_budget_type_id\": 1, \"pr_budget_type_amount\": \"200.00\", \"user_id\": 1}]",
    );
    bexio
        .projects()
        .list(&Default::default())
        .await
        .expect("v2ListProjects");
    sent(&http, "GET", "/2.0/pr_project");
    drop(http);

    let http = answering(
        "{\"id\": 2, \"uuid\": \"046b6c7f-0b8a-43b9-b35d-6489e6daee91\", \"nr\": \"000002\", \"document_nr\": \"project name\", \"name\": \"Villa Kunterbunt\", \"start_date\": \"2019-07-12 00:00:00\", \"end_date\": null, \"comment\": \"\", \"pr_state_id\": 2, \"pr_project_type_id\": 2, \"contact_id\": 2, \"contact_sub_id\": null, \"pr_invoice_type_id\": 3, \"pr_invoice_type_amount\": \"230.00\", \"pr_budget_type_id\": 1, \"pr_budget_type_amount\": \"200.00\", \"user_id\": 1}",
    );
    bexio
        .projects()
        .create(&Default::default())
        .await
        .expect("v2CreateProject");
    sent(&http, "POST", "/2.0/pr_project");
    drop(http);

    let http = answering(
        "[{\"id\": 2, \"uuid\": \"046b6c7f-0b8a-43b9-b35d-6489e6daee91\", \"nr\": \"000002\", \"document_nr\": \"project name\", \"name\": \"Villa Kunterbunt\", \"start_date\": \"2019-07-12 00:00:00\", \"end_date\": null, \"comment\": \"\", \"pr_state_id\": 2, \"pr_project_type_id\": 2, \"contact_id\": 2, \"contact_sub_id\": null, \"pr_invoice_type_id\": 3, \"pr_invoice_type_amount\": \"230.00\", \"pr_budget_type_id\": 1, \"pr_budget_type_amount\": \"200.00\", \"user_id\": 1}]",
    );
    bexio
        .projects()
        .search(&Search::new().like("name", "sample"), &Default::default())
        .await
        .expect("v2SearchProjects");
    sent(&http, "POST", "/2.0/pr_project/search");
    drop(http);

    let http = answering(
        "{\"id\": 2, \"uuid\": \"046b6c7f-0b8a-43b9-b35d-6489e6daee91\", \"nr\": \"000002\", \"document_nr\": \"project name\", \"name\": \"Villa Kunterbunt\", \"start_date\": \"2019-07-12 00:00:00\", \"end_date\": null, \"comment\": \"\", \"pr_state_id\": 2, \"pr_project_type_id\": 2, \"contact_id\": 2, \"contact_sub_id\": null, \"pr_invoice_type_id\": 3, \"pr_invoice_type_amount\": \"230.00\", \"pr_budget_type_id\": 1, \"pr_budget_type_amount\": \"200.00\", \"user_id\": 1}",
    );
    bexio.projects().show(1).await.expect("v2ShowProject");
    sent(&http, "GET", "/2.0/pr_project/1");
    drop(http);

    let http = answering(
        "{\"id\": 2, \"uuid\": \"046b6c7f-0b8a-43b9-b35d-6489e6daee91\", \"nr\": \"000002\", \"document_nr\": \"project name\", \"name\": \"Villa Kunterbunt\", \"start_date\": \"2019-07-12 00:00:00\", \"end_date\": null, \"comment\": \"\", \"pr_state_id\": 2, \"pr_project_type_id\": 2, \"contact_id\": 2, \"contact_sub_id\": null, \"pr_invoice_type_id\": 3, \"pr_invoice_type_amount\": \"230.00\", \"pr_budget_type_id\": 1, \"pr_budget_type_amount\": \"200.00\", \"user_id\": 1}",
    );
    bexio
        .projects()
        .edit(1, &Default::default())
        .await
        .expect("v2EditProject");
    sent(&http, "POST", "/2.0/pr_project/1");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio.projects().delete(1).await.expect("DeleteProject");
    sent(&http, "DELETE", "/2.0/pr_project/1");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio.projects().archive(1).await.expect("v2ArchiveProject");
    sent(&http, "POST", "/2.0/pr_project/1/archive");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio
        .projects()
        .unarchive(1)
        .await
        .expect("v2UnarchiveProject");
    sent(&http, "POST", "/2.0/pr_project/1/reactivate");
    drop(http);

    let http = answering("[{\"id\": 1, \"name\": \"Active\"}]");
    bexio
        .projects()
        .list_status()
        .await
        .expect("v2ListProjectStatus");
    sent(&http, "GET", "/2.0/pr_project_state");
    drop(http);

    let http = answering("[{\"id\": 1, \"name\": \"Internal Project\"}]");
    bexio
        .projects()
        .list_type(&Default::default())
        .await
        .expect("v2ListProjectType");
    sent(&http, "GET", "/2.0/pr_project_type");
    drop(http);

    let http = answering(
        "[{\"id\": 4, \"name\": \"project documentation\", \"end_date\": \"2018-05-18\", \"comment\": \"Finish project documentation.\", \"pr_parent_milestone_id\": 3}]",
    );
    bexio
        .projects()
        .list_milestones(1, &Default::default())
        .await
        .expect("ListMilestones");
    sent(&http, "GET", "/3.0/projects/1/milestones");
    drop(http);

    let http = answering(
        "{\"id\": 4, \"name\": \"project documentation\", \"end_date\": \"2018-05-18\", \"comment\": \"Finish project documentation.\", \"pr_parent_milestone_id\": 3}",
    );
    bexio
        .projects()
        .create_milestone(1, &Default::default())
        .await
        .expect("CreateMilestone");
    sent(&http, "POST", "/3.0/projects/1/milestones");
    drop(http);

    let http = answering(
        "{\"id\": 4, \"name\": \"project documentation\", \"end_date\": \"2018-05-18\", \"comment\": \"Finish project documentation.\", \"pr_parent_milestone_id\": 3}",
    );
    bexio
        .projects()
        .show_milestone(1, 1)
        .await
        .expect("ShowMilestone");
    sent(&http, "GET", "/3.0/projects/1/milestones/1");
    drop(http);

    let http = answering(
        "{\"id\": 4, \"name\": \"project documentation\", \"end_date\": \"2018-05-18\", \"comment\": \"Finish project documentation.\", \"pr_parent_milestone_id\": 3}",
    );
    bexio
        .projects()
        .edit_milestone(1, 1, &Default::default())
        .await
        .expect("EditMilestone");
    sent(&http, "POST", "/3.0/projects/1/milestones/1");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio
        .projects()
        .delete_milestone(1, 1)
        .await
        .expect("DeleteMilestone");
    sent(&http, "DELETE", "/3.0/projects/1/milestones/1");
    drop(http);

    let http = answering(
        "[{\"id\": 4, \"name\": \"Documentation\", \"spent_time_in_hours\": 0.5, \"estimated_time_in_hours\": 1.75, \"comment\": \"Crete project documentation\", \"pr_milestone_id\": 3}]",
    );
    bexio
        .projects()
        .list_work_packages(1, &Default::default())
        .await
        .expect("ListWorkPackages");
    sent(&http, "GET", "/3.0/projects/1/packages");
    drop(http);

    let http = answering(
        "{\"id\": 4, \"name\": \"Documentation\", \"spent_time_in_hours\": 0.5, \"estimated_time_in_hours\": 1.75, \"comment\": \"Crete project documentation\", \"pr_milestone_id\": 3}",
    );
    bexio
        .projects()
        .create_work_package(1, &Default::default())
        .await
        .expect("CreateWorkPackage");
    sent(&http, "POST", "/3.0/projects/1/packages");
    drop(http);

    let http = answering(
        "{\"id\": 4, \"name\": \"Documentation\", \"spent_time_in_hours\": 0.5, \"estimated_time_in_hours\": 1.75, \"comment\": \"Crete project documentation\", \"pr_milestone_id\": 3}",
    );
    bexio
        .projects()
        .show_work_package(1, 1)
        .await
        .expect("ShowWorkPackage");
    sent(&http, "GET", "/3.0/projects/1/packages/1");
    drop(http);

    let http = answering(
        "{\"id\": 4, \"name\": \"Documentation\", \"spent_time_in_hours\": 0.5, \"estimated_time_in_hours\": 1.75, \"comment\": \"Crete project documentation\", \"pr_milestone_id\": 3}",
    );
    bexio
        .projects()
        .edit_work_package(1, 1, &Default::default())
        .await
        .expect("EditWorkPackage");
    sent(&http, "PATCH", "/3.0/projects/1/packages/1");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio
        .projects()
        .delete_work_package(1, 1)
        .await
        .expect("DeleteWorkPackage");
    sent(&http, "DELETE", "/3.0/projects/1/packages/1");
    drop(http);
}

#[laravel::test(app = create)]
async fn purchase_orders(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering(
        "[{\"id\": 1, \"document_nr\": \"RE-00001\", \"kb_payment_template_id\": 1, \"payment_type_id\": 1, \"title\": \"purchase order example title\", \"contact_id\": 14, \"contact_sub_id\": 1, \"template_slug\": \"581a8010821e01426b8b456b\", \"user_id\": 1, \"project_id\": 1, \"logopaper_id\": 1, \"language\": {\"id\": 1, \"name\": \"Deutsch\", \"decimalpoint\": \".\", \"thousandsseparator\": \"'\", \"iso_639_1\": \"de\", \"date_format\": \"d.m.Y\"}, \"language_id\": 1, \"bank_account_id\": 1, \"currency\": {\"id\": 1, \"name\": \"CHF\", \"round_factor\": 0.05}, \"currency_id\": 1, \"header\": \"We would like to order the following products:\", \"footer\": \"Many thanks for the fast processing of our order.\", \"total_rounding_difference\": -0.02, \"mwst_type\": \"included\", \"mwst_is_net\": true, \"is_compact_view\": false, \"show_position_taxes\": false, \"salesman_user_id\": 1, \"is_valid_from\": \"2019-06-24\", \"is_valid_to\": \"2019-07-24\", \"delivery_address_type\": \"contact_address\", \"contact_address_manual\": \"bexio AG\\\\nReinluftweg 1\\\\nCH - 9630 Wattwil\", \"delivery_address_manual\": \"bexio AG\\\\nReinluftweg 1\\\\nCH - 9630 Wattwil\", \"nb_decimals_amount\": 2, \"nb_decimals_price\": 2, \"kb_item_status_id\": 22, \"terms_of_payment_text\": \"Payable within 30 days\", \"reference\": \"Based on Quote Q-3860\", \"api_reference\": null, \"mail\": \"support@bexio.com\", \"viewed_by_client_at\": \"2020-07-24\", \"is_valid_until\": \"2019-07-24\", \"created_at\": \"2020-04-28T19:58:58+00:00\", \"updated_at\": \"2020-04-30T19:58:58+00:00\", \"custom_translations\": {}, \"date_format\": \"d.m.Y\"}]",
    );
    bexio
        .purchase_orders()
        .list(&Default::default())
        .await
        .expect("v3PurchaseOrderList");
    sent(&http, "GET", "/3.0/purchase_orders");
    drop(http);

    let http = answering(
        "{\"id\": 1, \"document_nr\": \"RE-00001\", \"kb_payment_template_id\": 1, \"payment_type_id\": 1, \"title\": \"purchase order example title\", \"contact_id\": 14, \"contact_sub_id\": 1, \"template_slug\": \"581a8010821e01426b8b456b\", \"user_id\": 1, \"project_id\": 1, \"logopaper_id\": 1, \"language\": {\"id\": 1, \"name\": \"Deutsch\", \"decimalpoint\": \".\", \"thousandsseparator\": \"'\", \"iso_639_1\": \"de\", \"date_format\": \"d.m.Y\"}, \"language_id\": 1, \"bank_account_id\": 1, \"currency\": {\"id\": 1, \"name\": \"CHF\", \"round_factor\": 0.05}, \"currency_id\": 1, \"header\": \"We would like to order the following products:\", \"footer\": \"Many thanks for the fast processing of our order.\", \"total_rounding_difference\": -0.02, \"mwst_type\": \"included\", \"mwst_is_net\": true, \"is_compact_view\": false, \"show_position_taxes\": false, \"salesman_user_id\": 1, \"is_valid_from\": \"2019-06-24\", \"is_valid_to\": \"2019-07-24\", \"delivery_address_type\": \"contact_address\", \"contact_address_manual\": \"bexio AG\\\\nReinluftweg 1\\\\nCH - 9630 Wattwil\", \"delivery_address_manual\": \"bexio AG\\\\nReinluftweg 1\\\\nCH - 9630 Wattwil\", \"nb_decimals_amount\": 2, \"nb_decimals_price\": 2, \"kb_item_status_id\": 22, \"terms_of_payment_text\": \"Payable within 30 days\", \"reference\": \"Based on Quote Q-3860\", \"api_reference\": null, \"mail\": \"support@bexio.com\", \"viewed_by_client_at\": \"2020-07-24\", \"is_valid_until\": \"2019-07-24\", \"created_at\": \"2020-04-28T19:58:58+00:00\", \"updated_at\": \"2020-04-30T19:58:58+00:00\", \"custom_translations\": {}, \"date_format\": \"d.m.Y\", \"positions\": {\"required\": [{}], \"optional\": [{}], \"discount\": [{\"type\": \"discount\", \"pos\": null, \"is_optional\": false, \"id\": 1, \"text\": \"Partner discount\", \"is_percentual\": true, \"value\": 10, \"discount_total\": 1.78}]}}",
    );
    bexio
        .purchase_orders()
        .create(&Default::default())
        .await
        .expect("v3PurchaseOrderCreate");
    sent(&http, "POST", "/3.0/purchase_orders");
    drop(http);

    let http = answering(
        "{\"id\": 1, \"document_nr\": \"RE-00001\", \"kb_payment_template_id\": 1, \"payment_type_id\": 1, \"title\": \"purchase order example title\", \"contact_id\": 14, \"contact_sub_id\": 1, \"template_slug\": \"581a8010821e01426b8b456b\", \"user_id\": 1, \"project_id\": 1, \"logopaper_id\": 1, \"language\": {\"id\": 1, \"name\": \"Deutsch\", \"decimalpoint\": \".\", \"thousandsseparator\": \"'\", \"iso_639_1\": \"de\", \"date_format\": \"d.m.Y\"}, \"language_id\": 1, \"bank_account_id\": 1, \"currency\": {\"id\": 1, \"name\": \"CHF\", \"round_factor\": 0.05}, \"currency_id\": 1, \"header\": \"We would like to order the following products:\", \"footer\": \"Many thanks for the fast processing of our order.\", \"total_rounding_difference\": -0.02, \"mwst_type\": \"included\", \"mwst_is_net\": true, \"is_compact_view\": false, \"show_position_taxes\": false, \"salesman_user_id\": 1, \"is_valid_from\": \"2019-06-24\", \"is_valid_to\": \"2019-07-24\", \"delivery_address_type\": \"contact_address\", \"contact_address_manual\": \"bexio AG\\\\nReinluftweg 1\\\\nCH - 9630 Wattwil\", \"delivery_address_manual\": \"bexio AG\\\\nReinluftweg 1\\\\nCH - 9630 Wattwil\", \"nb_decimals_amount\": 2, \"nb_decimals_price\": 2, \"kb_item_status_id\": 22, \"terms_of_payment_text\": \"Payable within 30 days\", \"reference\": \"Based on Quote Q-3860\", \"api_reference\": null, \"mail\": \"support@bexio.com\", \"viewed_by_client_at\": \"2020-07-24\", \"is_valid_until\": \"2019-07-24\", \"created_at\": \"2020-04-28T19:58:58+00:00\", \"updated_at\": \"2020-04-30T19:58:58+00:00\", \"custom_translations\": {}, \"date_format\": \"d.m.Y\"}",
    );
    bexio
        .purchase_orders()
        .show(1)
        .await
        .expect("v3PurchaseOrderShow");
    sent(&http, "GET", "/3.0/purchase_orders/1");
    drop(http);

    let http = answering(
        "{\"id\": 1, \"document_nr\": \"RE-00001\", \"kb_payment_template_id\": 1, \"payment_type_id\": 1, \"title\": \"purchase order example title\", \"contact_id\": 14, \"contact_sub_id\": 1, \"template_slug\": \"581a8010821e01426b8b456b\", \"user_id\": 1, \"project_id\": 1, \"logopaper_id\": 1, \"language\": {\"id\": 1, \"name\": \"Deutsch\", \"decimalpoint\": \".\", \"thousandsseparator\": \"'\", \"iso_639_1\": \"de\", \"date_format\": \"d.m.Y\"}, \"language_id\": 1, \"bank_account_id\": 1, \"currency\": {\"id\": 1, \"name\": \"CHF\", \"round_factor\": 0.05}, \"currency_id\": 1, \"header\": \"We would like to order the following products:\", \"footer\": \"Many thanks for the fast processing of our order.\", \"total_rounding_difference\": -0.02, \"mwst_type\": \"included\", \"mwst_is_net\": true, \"is_compact_view\": false, \"show_position_taxes\": false, \"salesman_user_id\": 1, \"is_valid_from\": \"2019-06-24\", \"is_valid_to\": \"2019-07-24\", \"delivery_address_type\": \"contact_address\", \"contact_address_manual\": \"bexio AG\\\\nReinluftweg 1\\\\nCH - 9630 Wattwil\", \"delivery_address_manual\": \"bexio AG\\\\nReinluftweg 1\\\\nCH - 9630 Wattwil\", \"nb_decimals_amount\": 2, \"nb_decimals_price\": 2, \"kb_item_status_id\": 22, \"terms_of_payment_text\": \"Payable within 30 days\", \"reference\": \"Based on Quote Q-3860\", \"api_reference\": null, \"mail\": \"support@bexio.com\", \"viewed_by_client_at\": \"2020-07-24\", \"is_valid_until\": \"2019-07-24\", \"created_at\": \"2020-04-28T19:58:58+00:00\", \"updated_at\": \"2020-04-30T19:58:58+00:00\", \"custom_translations\": {}, \"date_format\": \"d.m.Y\", \"positions\": {\"required\": [{}], \"optional\": [{}], \"discount\": [{\"type\": \"discount\", \"pos\": null, \"is_optional\": false, \"id\": 1, \"text\": \"Partner discount\", \"is_percentual\": true, \"value\": 10, \"discount_total\": 1.78}]}}",
    );
    bexio
        .purchase_orders()
        .update(1, &Default::default())
        .await
        .expect("v3PurchaseOrderUpdate");
    sent(&http, "PUT", "/3.0/purchase_orders/1");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio
        .purchase_orders()
        .delete(1)
        .await
        .expect("v3PurchaseOrderDelete");
    sent(&http, "DELETE", "/3.0/purchase_orders/1");
    drop(http);
}

#[laravel::test(app = create)]
async fn quotes(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering(
        "[{\"id\": 4, \"document_nr\": \"AN-00001\", \"title\": null, \"contact_id\": 14, \"contact_sub_id\": null, \"user_id\": 1, \"project_id\": null, \"pr_project_id\": null, \"logopaper_id\": 1, \"language_id\": 1, \"bank_account_id\": 1, \"currency_id\": 1, \"payment_type_id\": 1, \"header\": \"Thank you very much for your inquiry. We would be pleased to make you the following offer:\", \"footer\": \"We hope that our offer meets your expectations and will be happy to answer your questions.\", \"total_gross\": \"17.800000\", \"total_net\": \"17.800000\", \"total_taxes\": \"1.3706\", \"total\": \"19.150000\", \"total_rounding_difference\": -0.02, \"mwst_type\": 0, \"mwst_is_net\": true, \"show_position_taxes\": false, \"is_valid_from\": \"2019-06-24\", \"is_valid_until\": \"2019-07-24\", \"contact_address\": \"Muster AG\\nMusterstrasse 15\\n8640 Rapperswil\", \"contact_address_manual\": \"UTA Immobilien AG\\nStadtturmstrasse 15\\n5400 Baden\", \"delivery_address_type\": 0, \"delivery_address\": \"Muster AG\\nMusterstrasse 15\\n8640 Rapperswil\", \"delivery_address_manual\": \"bexio AG\\nAlte Jonastrasse 24\\n8640 Rapperswil-Jona\", \"kb_item_status_id\": 3, \"api_reference\": null, \"viewed_by_client_at\": null, \"kb_terms_of_payment_template_id\": null, \"show_total\": true, \"updated_at\": \"2019-04-08 13:17:32\", \"template_slug\": \"581a8010821e01426b8b456b\", \"taxs\": [{\"percentage\": \"7.70\", \"value\": \"1.3706\"}], \"network_link\": \"\"}]",
    );
    bexio
        .quotes()
        .list(&Default::default())
        .await
        .expect("v2ListQuotes");
    sent(&http, "GET", "/2.0/kb_offer");
    drop(http);

    let http = answering(
        "{\"id\": 4, \"document_nr\": \"AN-00001\", \"title\": null, \"contact_id\": 14, \"contact_sub_id\": null, \"user_id\": 1, \"project_id\": null, \"pr_project_id\": null, \"logopaper_id\": 1, \"language_id\": 1, \"bank_account_id\": 1, \"currency_id\": 1, \"payment_type_id\": 1, \"header\": \"Thank you very much for your inquiry. We would be pleased to make you the following offer:\", \"footer\": \"We hope that our offer meets your expectations and will be happy to answer your questions.\", \"total_gross\": \"17.800000\", \"total_net\": \"17.800000\", \"total_taxes\": \"1.3706\", \"total\": \"19.150000\", \"total_rounding_difference\": -0.02, \"mwst_type\": 0, \"mwst_is_net\": true, \"show_position_taxes\": false, \"is_valid_from\": \"2019-06-24\", \"is_valid_until\": \"2019-07-24\", \"contact_address\": \"Muster AG\\nMusterstrasse 15\\n8640 Rapperswil\", \"contact_address_manual\": \"UTA Immobilien AG\\nStadtturmstrasse 15\\n5400 Baden\", \"delivery_address_type\": 0, \"delivery_address\": \"Muster AG\\nMusterstrasse 15\\n8640 Rapperswil\", \"delivery_address_manual\": \"bexio AG\\nAlte Jonastrasse 24\\n8640 Rapperswil-Jona\", \"kb_item_status_id\": 3, \"api_reference\": null, \"viewed_by_client_at\": null, \"kb_terms_of_payment_template_id\": null, \"show_total\": true, \"updated_at\": \"2019-04-08 13:17:32\", \"template_slug\": \"581a8010821e01426b8b456b\", \"taxs\": [{\"percentage\": \"7.70\", \"value\": \"1.3706\"}], \"network_link\": \"\", \"positions\": [{}]}",
    );
    bexio
        .quotes()
        .create(&Default::default())
        .await
        .expect("v2CreateQuote");
    sent(&http, "POST", "/2.0/kb_offer");
    drop(http);

    let http = answering(
        "[{\"id\": 4, \"document_nr\": \"AN-00001\", \"title\": null, \"contact_id\": 14, \"contact_sub_id\": null, \"user_id\": 1, \"project_id\": null, \"pr_project_id\": null, \"logopaper_id\": 1, \"language_id\": 1, \"bank_account_id\": 1, \"currency_id\": 1, \"payment_type_id\": 1, \"header\": \"Thank you very much for your inquiry. We would be pleased to make you the following offer:\", \"footer\": \"We hope that our offer meets your expectations and will be happy to answer your questions.\", \"total_gross\": \"17.800000\", \"total_net\": \"17.800000\", \"total_taxes\": \"1.3706\", \"total\": \"19.150000\", \"total_rounding_difference\": -0.02, \"mwst_type\": 0, \"mwst_is_net\": true, \"show_position_taxes\": false, \"is_valid_from\": \"2019-06-24\", \"is_valid_until\": \"2019-07-24\", \"contact_address\": \"Muster AG\\nMusterstrasse 15\\n8640 Rapperswil\", \"contact_address_manual\": \"UTA Immobilien AG\\nStadtturmstrasse 15\\n5400 Baden\", \"delivery_address_type\": 0, \"delivery_address\": \"Muster AG\\nMusterstrasse 15\\n8640 Rapperswil\", \"delivery_address_manual\": \"bexio AG\\nAlte Jonastrasse 24\\n8640 Rapperswil-Jona\", \"kb_item_status_id\": 3, \"api_reference\": null, \"viewed_by_client_at\": null, \"kb_terms_of_payment_template_id\": null, \"show_total\": true, \"updated_at\": \"2019-04-08 13:17:32\", \"template_slug\": \"581a8010821e01426b8b456b\", \"taxs\": [{\"percentage\": \"7.70\", \"value\": \"1.3706\"}], \"network_link\": \"\"}]",
    );
    bexio
        .quotes()
        .search(&Search::new().like("name", "sample"), &Default::default())
        .await
        .expect("v2SearchQuotes");
    sent(&http, "POST", "/2.0/kb_offer/search");
    drop(http);

    let http = answering(
        "{\"id\": 4, \"document_nr\": \"AN-00001\", \"title\": null, \"contact_id\": 14, \"contact_sub_id\": null, \"user_id\": 1, \"project_id\": null, \"pr_project_id\": null, \"logopaper_id\": 1, \"language_id\": 1, \"bank_account_id\": 1, \"currency_id\": 1, \"payment_type_id\": 1, \"header\": \"Thank you very much for your inquiry. We would be pleased to make you the following offer:\", \"footer\": \"We hope that our offer meets your expectations and will be happy to answer your questions.\", \"total_gross\": \"17.800000\", \"total_net\": \"17.800000\", \"total_taxes\": \"1.3706\", \"total\": \"19.150000\", \"total_rounding_difference\": -0.02, \"mwst_type\": 0, \"mwst_is_net\": true, \"show_position_taxes\": false, \"is_valid_from\": \"2019-06-24\", \"is_valid_until\": \"2019-07-24\", \"contact_address\": \"Muster AG\\nMusterstrasse 15\\n8640 Rapperswil\", \"contact_address_manual\": \"UTA Immobilien AG\\nStadtturmstrasse 15\\n5400 Baden\", \"delivery_address_type\": 0, \"delivery_address\": \"Muster AG\\nMusterstrasse 15\\n8640 Rapperswil\", \"delivery_address_manual\": \"bexio AG\\nAlte Jonastrasse 24\\n8640 Rapperswil-Jona\", \"kb_item_status_id\": 3, \"api_reference\": null, \"viewed_by_client_at\": null, \"kb_terms_of_payment_template_id\": null, \"show_total\": true, \"updated_at\": \"2019-04-08 13:17:32\", \"template_slug\": \"581a8010821e01426b8b456b\", \"taxs\": [{\"percentage\": \"7.70\", \"value\": \"1.3706\"}], \"network_link\": \"\", \"positions\": [{}]}",
    );
    bexio.quotes().show(1).await.expect("v2ShowQuote");
    sent(&http, "GET", "/2.0/kb_offer/1");
    drop(http);

    let http = answering(
        "{\"id\": 4, \"document_nr\": \"AN-00001\", \"title\": null, \"contact_id\": 14, \"contact_sub_id\": null, \"user_id\": 1, \"project_id\": null, \"pr_project_id\": null, \"logopaper_id\": 1, \"language_id\": 1, \"bank_account_id\": 1, \"currency_id\": 1, \"payment_type_id\": 1, \"header\": \"Thank you very much for your inquiry. We would be pleased to make you the following offer:\", \"footer\": \"We hope that our offer meets your expectations and will be happy to answer your questions.\", \"total_gross\": \"17.800000\", \"total_net\": \"17.800000\", \"total_taxes\": \"1.3706\", \"total\": \"19.150000\", \"total_rounding_difference\": -0.02, \"mwst_type\": 0, \"mwst_is_net\": true, \"show_position_taxes\": false, \"is_valid_from\": \"2019-06-24\", \"is_valid_until\": \"2019-07-24\", \"contact_address\": \"Muster AG\\nMusterstrasse 15\\n8640 Rapperswil\", \"contact_address_manual\": \"UTA Immobilien AG\\nStadtturmstrasse 15\\n5400 Baden\", \"delivery_address_type\": 0, \"delivery_address\": \"Muster AG\\nMusterstrasse 15\\n8640 Rapperswil\", \"delivery_address_manual\": \"bexio AG\\nAlte Jonastrasse 24\\n8640 Rapperswil-Jona\", \"kb_item_status_id\": 3, \"api_reference\": null, \"viewed_by_client_at\": null, \"kb_terms_of_payment_template_id\": null, \"show_total\": true, \"updated_at\": \"2019-04-08 13:17:32\", \"template_slug\": \"581a8010821e01426b8b456b\", \"taxs\": [{\"percentage\": \"7.70\", \"value\": \"1.3706\"}], \"network_link\": \"\", \"positions\": [{}]}",
    );
    bexio
        .quotes()
        .edit(1, &Default::default())
        .await
        .expect("v2EditQuote");
    sent(&http, "POST", "/2.0/kb_offer/1");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio.quotes().delete(1).await.expect("DeleteQuote");
    sent(&http, "DELETE", "/2.0/kb_offer/1");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio.quotes().issue(1).await.expect("v2IssueQuote");
    sent(&http, "POST", "/2.0/kb_offer/1/issue");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio
        .quotes()
        .revert_issue(1)
        .await
        .expect("v2RevertIssueQuote");
    sent(&http, "POST", "/2.0/kb_offer/1/revertIssue");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio.quotes().accept(1).await.expect("v2AcceptQuote");
    sent(&http, "POST", "/2.0/kb_offer/1/accept");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio.quotes().decline(1).await.expect("v2DeclineQuote");
    sent(&http, "POST", "/2.0/kb_offer/1/reject");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio.quotes().reissue(1).await.expect("v2ReissueQuote");
    sent(&http, "POST", "/2.0/kb_offer/1/reissue");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio
        .quotes()
        .mark_as_sent(1)
        .await
        .expect("v2RMarkAsSentQuote");
    sent(&http, "POST", "/2.0/kb_offer/1/mark_as_sent");
    drop(http);

    let http = answering(
        "{\"name\": \"document-00005.pdf\", \"size\": 9768, \"mime\": \"application/pdf\", \"content\": \"R0lGODlhAQABAIAAAAUEBAAAACwAAAAAAQABAAACAkQBADs=\"}",
    );
    bexio
        .quotes()
        .show_pdf(1, &Default::default())
        .await
        .expect("v2ShowQuotePDF");
    sent(&http, "GET", "/2.0/kb_offer/1/pdf");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio
        .quotes()
        .send(1, &Default::default())
        .await
        .expect("v2SendQuote");
    sent(&http, "POST", "/2.0/kb_offer/1/send");
    drop(http);

    let http = answering(
        "{\"id\": 4, \"document_nr\": \"AN-00001\", \"title\": null, \"contact_id\": 14, \"contact_sub_id\": null, \"user_id\": 1, \"project_id\": null, \"pr_project_id\": null, \"logopaper_id\": 1, \"language_id\": 1, \"bank_account_id\": 1, \"currency_id\": 1, \"payment_type_id\": 1, \"header\": \"Thank you very much for your inquiry. We would be pleased to make you the following offer:\", \"footer\": \"We hope that our offer meets your expectations and will be happy to answer your questions.\", \"total_gross\": \"17.800000\", \"total_net\": \"17.800000\", \"total_taxes\": \"1.3706\", \"total\": \"19.150000\", \"total_rounding_difference\": -0.02, \"mwst_type\": 0, \"mwst_is_net\": true, \"show_position_taxes\": false, \"is_valid_from\": \"2019-06-24\", \"is_valid_until\": \"2019-07-24\", \"contact_address\": \"Muster AG\\nMusterstrasse 15\\n8640 Rapperswil\", \"contact_address_manual\": \"UTA Immobilien AG\\nStadtturmstrasse 15\\n5400 Baden\", \"delivery_address_type\": 0, \"delivery_address\": \"Muster AG\\nMusterstrasse 15\\n8640 Rapperswil\", \"delivery_address_manual\": \"bexio AG\\nAlte Jonastrasse 24\\n8640 Rapperswil-Jona\", \"kb_item_status_id\": 3, \"api_reference\": null, \"viewed_by_client_at\": null, \"kb_terms_of_payment_template_id\": null, \"show_total\": true, \"updated_at\": \"2019-04-08 13:17:32\", \"template_slug\": \"581a8010821e01426b8b456b\", \"taxs\": [{\"percentage\": \"7.70\", \"value\": \"1.3706\"}], \"network_link\": \"\", \"positions\": [{}]}",
    );
    bexio
        .quotes()
        .copy(1, &Default::default())
        .await
        .expect("v2CopyQuote");
    sent(&http, "POST", "/2.0/kb_offer/1/copy");
    drop(http);

    let http = answering(
        "{\"id\": 4, \"document_nr\": \"AU-00001\", \"title\": null, \"contact_id\": 14, \"contact_sub_id\": null, \"user_id\": 1, \"project_id\": null, \"pr_project_id\": null, \"logopaper_id\": 1, \"language_id\": 1, \"bank_account_id\": 1, \"currency_id\": 1, \"payment_type_id\": 1, \"header\": \"Thank you very much for your inquiry. We would be pleased to make you the following offer:\", \"footer\": \"We hope that our offer meets your expectations and will be happy to answer your questions.\", \"total_gross\": \"17.800000\", \"total_net\": \"17.800000\", \"total_taxes\": \"1.3706\", \"total\": \"19.150000\", \"total_rounding_difference\": -0.02, \"mwst_type\": 0, \"mwst_is_net\": true, \"show_position_taxes\": false, \"is_valid_from\": \"2019-06-24\", \"contact_address\": \"Muster AG\\nMusterstrasse 15\\n8640 Rapperswil\", \"contact_address_manual\": \"UTA Immobilien AG\\nStadtturmstrasse 15\\n5400 Baden\", \"delivery_address_type\": 0, \"delivery_address\": \"Muster AG\\nMusterstrasse 15\\n8640 Rapperswil\", \"delivery_address_manual\": \"bexio AG\\nAlte Jonastrasse 24\\n8640 Rapperswil-Jona\", \"kb_item_status_id\": 5, \"is_recurring\": false, \"api_reference\": null, \"viewed_by_client_at\": null, \"updated_at\": \"2019-04-08 13:17:32\", \"template_slug\": \"581a8010821e01426b8b456b\", \"taxs\": [{\"percentage\": \"7.70\", \"value\": \"1.3706\"}], \"network_link\": \"\", \"positions\": [{}]}",
    );
    bexio
        .quotes()
        .create_order(1, &Default::default())
        .await
        .expect("v2CreateOrderFromQuote");
    sent(&http, "POST", "/2.0/kb_offer/1/order");
    drop(http);

    let http = answering(
        "{\"id\": 4, \"document_nr\": \"RE-00001\", \"title\": null, \"contact_id\": 14, \"contact_sub_id\": null, \"user_id\": 1, \"project_id\": null, \"pr_project_id\": null, \"logopaper_id\": 1, \"language_id\": 1, \"bank_account_id\": 1, \"currency_id\": 1, \"payment_type_id\": 1, \"header\": \"Thank you very much for your inquiry. We would be pleased to make you the following offer:\", \"footer\": \"We hope that our offer meets your expectations and will be happy to answer your questions.\", \"total_gross\": \"17.800000\", \"total_net\": \"17.800000\", \"total_taxes\": \"1.3706\", \"total_received_payments\": \"0.000000\", \"total_credit_vouchers\": \"0.000000\", \"total_remaining_payments\": \"19.150000\", \"total\": \"19.150000\", \"total_rounding_difference\": -0.02, \"mwst_type\": 0, \"mwst_is_net\": true, \"show_position_taxes\": false, \"is_valid_from\": \"2019-06-24\", \"is_valid_to\": \"2019-07-24\", \"contact_address\": \"Muster AG\\nMusterstrasse 15\\n8640 Rapperswil\", \"contact_address_manual\": \"bexio AG\\nAlte Jonastrasse 24\\n8640 Rapperswil-Jona\", \"kb_item_status_id\": 3, \"reference\": null, \"api_reference\": null, \"viewed_by_client_at\": null, \"updated_at\": \"2019-04-08 13:17:32\", \"esr_id\": 1, \"qr_invoice_id\": 1, \"template_slug\": \"581a8010821e01426b8b456b\", \"taxs\": [{\"percentage\": \"7.70\", \"value\": \"1.3706\"}], \"network_link\": \"\", \"positions\": [{}]}",
    );
    bexio
        .quotes()
        .create_invoice(1, &Default::default())
        .await
        .expect("v2CreateInvoiceFromQuote");
    sent(&http, "POST", "/2.0/kb_offer/1/invoice");
    drop(http);
}

#[laravel::test(app = create)]
async fn reports(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering(
        "[{\"id\": 1, \"ref_id\": 13, \"ref_uuid\": \"456fc553-f42b-417e-a2af-dd5c5b9bade6\", \"ref_class\": \"KbInvoice\", \"date\": \"2019-02-17T00:00:00+02:00\", \"debit_account_id\": 77, \"credit_account_id\": 139, \"description\": \"Website for client Smith\", \"amount\": 328.25, \"currency_id\": 1, \"currency_factor\": 1, \"base_currency_id\": 1, \"base_currency_amount\": 328.25}]",
    );
    bexio
        .reports()
        .list_journal_entries(&Default::default())
        .await
        .expect("ListJournalEntries");
    sent(&http, "GET", "/3.0/accounting/journal");
    drop(http);
}

#[laravel::test(app = create)]
async fn salutations(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering("[{\"id\": 1, \"name\": \"Herr\"}]");
    bexio
        .salutations()
        .list(&Default::default())
        .await
        .expect("v2ListSalutations");
    sent(&http, "GET", "/2.0/salutation");
    drop(http);

    let http = answering("{\"id\": 1, \"name\": \"Herr\"}");
    bexio
        .salutations()
        .create(&Default::default())
        .await
        .expect("v2CreateSalutation");
    sent(&http, "POST", "/2.0/salutation");
    drop(http);

    let http = answering("[{\"id\": 1, \"name\": \"Herr\"}]");
    bexio
        .salutations()
        .search(&Search::new().like("name", "sample"), &Default::default())
        .await
        .expect("v2SearchSalutations");
    sent(&http, "POST", "/2.0/salutation/search");
    drop(http);

    let http = answering("{\"id\": 1, \"name\": \"Herr\"}");
    bexio.salutations().show(1).await.expect("v2ShowSalutation");
    sent(&http, "GET", "/2.0/salutation/1");
    drop(http);

    let http = answering("{\"id\": 1, \"name\": \"Herr\"}");
    bexio
        .salutations()
        .edit(1, &Default::default())
        .await
        .expect("v2EditSalutation");
    sent(&http, "POST", "/2.0/salutation/1");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio
        .salutations()
        .delete(1)
        .await
        .expect("v2DeleteSalutation");
    sent(&http, "DELETE", "/2.0/salutation/1");
    drop(http);
}

#[laravel::test(app = create)]
async fn stock_areas(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering("[{\"id\": 1, \"name\": \"Shelf A-06\"}]");
    bexio
        .stock_areas()
        .list(&Default::default())
        .await
        .expect("v2ListStockAreas");
    sent(&http, "GET", "/2.0/stock_place");
    drop(http);

    let http = answering("[{\"id\": 1, \"name\": \"Shelf A-06\"}]");
    bexio
        .stock_areas()
        .search(&Search::new().like("name", "sample"), &Default::default())
        .await
        .expect("v2SearchStockAreas");
    sent(&http, "POST", "/2.0/stock_place/search");
    drop(http);
}

#[laravel::test(app = create)]
async fn stock_locations(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering("[{\"id\": 1, \"name\": \"Stock Berlin\"}]");
    bexio
        .stock_locations()
        .list(&Default::default())
        .await
        .expect("v2ListStockLocations");
    sent(&http, "GET", "/2.0/stock");
    drop(http);

    let http = answering("[{\"id\": 1, \"name\": \"Stock Berlin\"}]");
    bexio
        .stock_locations()
        .search(&Search::new().like("name", "sample"), &Default::default())
        .await
        .expect("v2SearchStockLocations");
    sent(&http, "POST", "/2.0/stock/search");
    drop(http);
}

#[laravel::test(app = create)]
async fn sub_positions(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering(
        "[{\"id\": 1, \"text\": \"This is a container to group other position types\", \"pos\": 1, \"internal_pos\": 1, \"show_pos_nr\": true, \"is_optional\": false, \"total_sum\": \"17.800000\", \"show_pos_prices\": true, \"type\": \"KbPositionSubposition\", \"parent_id\": null}]",
    );
    bexio
        .sub_positions()
        .list("kb_offer", 1, &Default::default())
        .await
        .expect("v2ListSubpositionPositions");
    sent(&http, "GET", "/2.0/kb_offer/1/kb_position_subposition");
    drop(http);

    let http = answering(
        "{\"id\": 1, \"text\": \"This is a container to group other position types\", \"pos\": 1, \"internal_pos\": 1, \"show_pos_nr\": true, \"is_optional\": false, \"total_sum\": \"17.800000\", \"show_pos_prices\": true, \"type\": \"KbPositionSubposition\", \"parent_id\": null}",
    );
    bexio
        .sub_positions()
        .create("kb_offer", 1, &Default::default())
        .await
        .expect("v2CreateSubpositionPosition");
    sent(&http, "POST", "/2.0/kb_offer/1/kb_position_subposition");
    drop(http);

    let http = answering(
        "{\"id\": 1, \"text\": \"This is a container to group other position types\", \"pos\": 1, \"internal_pos\": 1, \"show_pos_nr\": true, \"is_optional\": false, \"total_sum\": \"17.800000\", \"show_pos_prices\": true, \"type\": \"KbPositionSubposition\", \"parent_id\": null}",
    );
    bexio
        .sub_positions()
        .show("kb_offer", 1, 1)
        .await
        .expect("v2ShowSubpositionPosition");
    sent(&http, "GET", "/2.0/kb_offer/1/kb_position_subposition/1");
    drop(http);

    let http = answering(
        "{\"id\": 1, \"text\": \"This is a container to group other position types\", \"pos\": 1, \"internal_pos\": 1, \"show_pos_nr\": true, \"is_optional\": false, \"total_sum\": \"17.800000\", \"show_pos_prices\": true, \"type\": \"KbPositionSubposition\", \"parent_id\": null}",
    );
    bexio
        .sub_positions()
        .edit("kb_offer", 1, 1, &Default::default())
        .await
        .expect("v2EditSubpositionPosition");
    sent(&http, "POST", "/2.0/kb_offer/1/kb_position_subposition/1");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio
        .sub_positions()
        .delete("kb_offer", 1, 1)
        .await
        .expect("v2DeleteSubpositionPosition");
    sent(&http, "DELETE", "/2.0/kb_offer/1/kb_position_subposition/1");
    drop(http);
}

#[laravel::test(app = create)]
async fn subtotal_positions(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering(
        "[{\"id\": 1, \"text\": \"Subtotal\", \"value\": \"17.800000\", \"internal_pos\": 1, \"is_optional\": false, \"type\": \"KbPositionSubtotal\", \"parent_id\": null}]",
    );
    bexio
        .subtotal_positions()
        .list("kb_offer", 1, &Default::default())
        .await
        .expect("v2ListSubtotalPositions");
    sent(&http, "GET", "/2.0/kb_offer/1/kb_position_subtotal");
    drop(http);

    let http = answering(
        "{\"id\": 1, \"text\": \"Subtotal\", \"value\": \"17.800000\", \"internal_pos\": 1, \"is_optional\": false, \"type\": \"KbPositionSubtotal\", \"parent_id\": null}",
    );
    bexio
        .subtotal_positions()
        .create("kb_offer", 1, &Default::default())
        .await
        .expect("v2CreateSubtotalPosition");
    sent(&http, "POST", "/2.0/kb_offer/1/kb_position_subtotal");
    drop(http);

    let http = answering(
        "{\"id\": 1, \"text\": \"Subtotal\", \"value\": \"17.800000\", \"internal_pos\": 1, \"is_optional\": false, \"type\": \"KbPositionSubtotal\", \"parent_id\": null}",
    );
    bexio
        .subtotal_positions()
        .show("kb_offer", 1, 1)
        .await
        .expect("v2ShowSubtotalPosition");
    sent(&http, "GET", "/2.0/kb_offer/1/kb_position_subtotal/1");
    drop(http);

    let http = answering(
        "{\"id\": 1, \"text\": \"Subtotal\", \"value\": \"17.800000\", \"internal_pos\": 1, \"is_optional\": false, \"type\": \"KbPositionSubtotal\", \"parent_id\": null}",
    );
    bexio
        .subtotal_positions()
        .edit("kb_offer", 1, 1, &Default::default())
        .await
        .expect("v2EditSubtotalPosition");
    sent(&http, "POST", "/2.0/kb_offer/1/kb_position_subtotal/1");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio
        .subtotal_positions()
        .delete("kb_offer", 1, 1)
        .await
        .expect("v2DeleteSubtotalPosition");
    sent(&http, "DELETE", "/2.0/kb_offer/1/kb_position_subtotal/1");
    drop(http);
}

#[laravel::test(app = create)]
async fn tasks(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering(
        "[{\"id\": 1, \"user_id\": 1, \"finish_date\": \"2018-04-09T07:44:10+00:00\", \"subject\": \"Unterlagen versenden\", \"place\": 1, \"info\": \"so schnell wie möglich.\", \"contact_id\": 1, \"sub_contact_id\": null, \"project_id\": null, \"pr_project_id\": null, \"entry_id\": null, \"module_id\": null, \"todo_status_id\": 1, \"todo_priority_id\": null, \"has_reminder\": false, \"have_remember\": false, \"remember_type_id\": null, \"remember_time_id\": null, \"communication_kind_id\": null}]",
    );
    bexio
        .tasks()
        .list(&Default::default())
        .await
        .expect("v2ListTasks");
    sent(&http, "GET", "/2.0/task");
    drop(http);

    let http = answering(
        "{\"id\": 1, \"user_id\": 1, \"finish_date\": \"2018-04-09T07:44:10+00:00\", \"subject\": \"Unterlagen versenden\", \"place\": 1, \"info\": \"so schnell wie möglich.\", \"contact_id\": 1, \"sub_contact_id\": null, \"project_id\": null, \"pr_project_id\": null, \"entry_id\": null, \"module_id\": null, \"todo_status_id\": 1, \"todo_priority_id\": null, \"has_reminder\": false, \"have_remember\": false, \"remember_type_id\": null, \"remember_time_id\": null, \"communication_kind_id\": null}",
    );
    bexio
        .tasks()
        .create(&Default::default())
        .await
        .expect("v2CreateTask");
    sent(&http, "POST", "/2.0/task");
    drop(http);

    let http = answering(
        "[{\"id\": 1, \"user_id\": 1, \"finish_date\": \"2018-04-09T07:44:10+00:00\", \"subject\": \"Unterlagen versenden\", \"place\": 1, \"info\": \"so schnell wie möglich.\", \"contact_id\": 1, \"sub_contact_id\": null, \"project_id\": null, \"pr_project_id\": null, \"entry_id\": null, \"module_id\": null, \"todo_status_id\": 1, \"todo_priority_id\": null, \"has_reminder\": false, \"have_remember\": false, \"remember_type_id\": null, \"remember_time_id\": null, \"communication_kind_id\": null}]",
    );
    bexio
        .tasks()
        .search(&Search::new().like("name", "sample"), &Default::default())
        .await
        .expect("v2SearchTasks");
    sent(&http, "POST", "/2.0/task/search");
    drop(http);

    let http = answering(
        "{\"id\": 1, \"user_id\": 1, \"finish_date\": \"2018-04-09T07:44:10+00:00\", \"subject\": \"Unterlagen versenden\", \"place\": 1, \"info\": \"so schnell wie möglich.\", \"contact_id\": 1, \"sub_contact_id\": null, \"project_id\": null, \"pr_project_id\": null, \"entry_id\": null, \"module_id\": null, \"todo_status_id\": 1, \"todo_priority_id\": null, \"has_reminder\": false, \"have_remember\": false, \"remember_type_id\": null, \"remember_time_id\": null, \"communication_kind_id\": null}",
    );
    bexio.tasks().show(1).await.expect("v2ShowTask");
    sent(&http, "GET", "/2.0/task/1");
    drop(http);

    let http = answering(
        "{\"id\": 1, \"user_id\": 1, \"finish_date\": \"2018-04-09T07:44:10+00:00\", \"subject\": \"Unterlagen versenden\", \"place\": 1, \"info\": \"so schnell wie möglich.\", \"contact_id\": 1, \"sub_contact_id\": null, \"project_id\": null, \"pr_project_id\": null, \"entry_id\": null, \"module_id\": null, \"todo_status_id\": 1, \"todo_priority_id\": null, \"has_reminder\": false, \"have_remember\": false, \"remember_type_id\": null, \"remember_time_id\": null, \"communication_kind_id\": null}",
    );
    bexio
        .tasks()
        .edit(1, &Default::default())
        .await
        .expect("v2EditTask");
    sent(&http, "POST", "/2.0/task/1");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio.tasks().delete(1).await.expect("DeleteTask");
    sent(&http, "DELETE", "/2.0/task/1");
    drop(http);

    let http = answering("[{\"id\": 1, \"name\": \"High\"}]");
    bexio
        .tasks()
        .list_priorities(&Default::default())
        .await
        .expect("v2ListTaskPriorities");
    sent(&http, "GET", "/2.0/todo_priority");
    drop(http);

    let http = answering("[{\"id\": 1, \"name\": \"Open\"}]");
    bexio
        .tasks()
        .list_status(&Default::default())
        .await
        .expect("v2ListTaskStatus");
    sent(&http, "GET", "/2.0/todo_status");
    drop(http);
}

#[laravel::test(app = create)]
async fn taxes(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering(
        "[{\"id\": 1, \"uuid\": \"8078b1f3-f85b-4adf-aaa8-c3eeea964927\", \"name\": \"lib.model.tax.ch.sales_7_7.name\", \"code\": \"UN77\", \"digit\": \"302\", \"type\": \"sales_tax\", \"account_id\": 98, \"tax_settlement_type\": \"none\", \"value\": 7.7, \"net_tax_value\": null, \"start_year\": 2017, \"end_year\": 2018, \"is_active\": true, \"display_name\": \"ZOLLM  - Import Mat/SV 100.00%\", \"start_month\": 1, \"end_month\": 12}]",
    );
    bexio
        .taxes()
        .list(&Default::default())
        .await
        .expect("ListTaxes");
    sent(&http, "GET", "/3.0/taxes");
    drop(http);

    let http = answering(
        "{\"id\": 1, \"uuid\": \"8078b1f3-f85b-4adf-aaa8-c3eeea964927\", \"name\": \"lib.model.tax.ch.sales_7_7.name\", \"code\": \"UN77\", \"digit\": \"302\", \"type\": \"sales_tax\", \"account_id\": 98, \"tax_settlement_type\": \"none\", \"value\": 7.7, \"net_tax_value\": null, \"start_year\": 2017, \"end_year\": 2018, \"is_active\": true, \"display_name\": \"ZOLLM  - Import Mat/SV 100.00%\", \"start_month\": 1, \"end_month\": 12}",
    );
    bexio.taxes().show(1).await.expect("ShowTax");
    sent(&http, "GET", "/3.0/taxes/1");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio.taxes().delete(1).await.expect("DeleteTax");
    sent(&http, "DELETE", "/3.0/taxes/1");
    drop(http);
}

#[laravel::test(app = create)]
async fn text_positions(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering(
        "[{\"id\": 1, \"text\": \"This position type allows to add free text to a document\", \"show_pos_nr\": false, \"pos\": null, \"internal_pos\": 1, \"is_optional\": false, \"type\": \"KbPositionText\", \"parent_id\": null}]",
    );
    bexio
        .text_positions()
        .list("kb_offer", 1, &Default::default())
        .await
        .expect("v2ListTextPositions");
    sent(&http, "GET", "/2.0/kb_offer/1/kb_position_text");
    drop(http);

    let http = answering(
        "{\"id\": 1, \"text\": \"This position type allows to add free text to a document\", \"show_pos_nr\": false, \"pos\": null, \"internal_pos\": 1, \"is_optional\": false, \"type\": \"KbPositionText\", \"parent_id\": null}",
    );
    bexio
        .text_positions()
        .create("kb_offer", 1, &Default::default())
        .await
        .expect("v2CreateTextPosition");
    sent(&http, "POST", "/2.0/kb_offer/1/kb_position_text");
    drop(http);

    let http = answering(
        "{\"id\": 1, \"text\": \"This position type allows to add free text to a document\", \"show_pos_nr\": false, \"pos\": null, \"internal_pos\": 1, \"is_optional\": false, \"type\": \"KbPositionText\", \"parent_id\": null}",
    );
    bexio
        .text_positions()
        .show("kb_offer", 1, 1)
        .await
        .expect("v2ShowTextPosition");
    sent(&http, "GET", "/2.0/kb_offer/1/kb_position_text/1");
    drop(http);

    let http = answering(
        "{\"id\": 1, \"text\": \"This position type allows to add free text to a document\", \"show_pos_nr\": false, \"pos\": null, \"internal_pos\": 1, \"is_optional\": false, \"type\": \"KbPositionText\", \"parent_id\": null}",
    );
    bexio
        .text_positions()
        .edit("kb_offer", 1, 1, &Default::default())
        .await
        .expect("v2EditTextPosition");
    sent(&http, "POST", "/2.0/kb_offer/1/kb_position_text/1");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio
        .text_positions()
        .delete("kb_offer", 1, 1)
        .await
        .expect("v2DeleteTextPosition");
    sent(&http, "DELETE", "/2.0/kb_offer/1/kb_position_text/1");
    drop(http);
}

#[laravel::test(app = create)]
async fn timesheets(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering(
        "[{\"id\": 2, \"user_id\": 1, \"status_id\": 4, \"client_service_id\": 1, \"text\": \"\", \"allowable_bill\": true, \"charge\": null, \"contact_id\": 2, \"sub_contact_id\": null, \"pr_project_id\": null, \"pr_package_id\": null, \"pr_milestone_id\": null, \"travel_time\": null, \"travel_charge\": null, \"travel_distance\": 0, \"estimated_time\": \"02:30\", \"date\": \"2019-05-20\", \"duration\": \"01:40\", \"running\": false, \"tracking\": {}}]",
    );
    bexio
        .timesheets()
        .list(&Default::default())
        .await
        .expect("v2ListTimesheets");
    sent(&http, "GET", "/2.0/timesheet");
    drop(http);

    let http = answering(
        "{\"id\": 2, \"user_id\": 1, \"status_id\": 4, \"client_service_id\": 1, \"text\": \"\", \"allowable_bill\": true, \"charge\": null, \"contact_id\": 2, \"sub_contact_id\": null, \"pr_project_id\": null, \"pr_package_id\": null, \"pr_milestone_id\": null, \"travel_time\": null, \"travel_charge\": null, \"travel_distance\": 0, \"estimated_time\": \"02:30\", \"date\": \"2019-05-20\", \"duration\": \"01:40\", \"running\": false, \"tracking\": {}}",
    );
    bexio
        .timesheets()
        .create(&Default::default())
        .await
        .expect("v2CreateTimesheet");
    sent(&http, "POST", "/2.0/timesheet");
    drop(http);

    let http = answering(
        "[{\"id\": 2, \"user_id\": 1, \"status_id\": 4, \"client_service_id\": 1, \"text\": \"\", \"allowable_bill\": true, \"charge\": null, \"contact_id\": 2, \"sub_contact_id\": null, \"pr_project_id\": null, \"pr_package_id\": null, \"pr_milestone_id\": null, \"travel_time\": null, \"travel_charge\": null, \"travel_distance\": 0, \"estimated_time\": \"02:30\", \"date\": \"2019-05-20\", \"duration\": \"01:40\", \"running\": false, \"tracking\": {}}]",
    );
    bexio
        .timesheets()
        .search(&Search::new().like("name", "sample"), &Default::default())
        .await
        .expect("v2SearchTimesheets");
    sent(&http, "POST", "/2.0/timesheet/search");
    drop(http);

    let http = answering(
        "{\"id\": 2, \"user_id\": 1, \"status_id\": 4, \"client_service_id\": 1, \"text\": \"\", \"allowable_bill\": true, \"charge\": null, \"contact_id\": 2, \"sub_contact_id\": null, \"pr_project_id\": null, \"pr_package_id\": null, \"pr_milestone_id\": null, \"travel_time\": null, \"travel_charge\": null, \"travel_distance\": 0, \"estimated_time\": \"02:30\", \"date\": \"2019-05-20\", \"duration\": \"01:40\", \"running\": false, \"tracking\": {}}",
    );
    bexio.timesheets().show(1).await.expect("v2ShowTimesheet");
    sent(&http, "GET", "/2.0/timesheet/1");
    drop(http);

    let http = answering(
        "{\"id\": 2, \"user_id\": 1, \"status_id\": 4, \"client_service_id\": 1, \"text\": \"\", \"allowable_bill\": true, \"charge\": null, \"contact_id\": 2, \"sub_contact_id\": null, \"pr_project_id\": null, \"pr_package_id\": null, \"pr_milestone_id\": null, \"travel_time\": null, \"travel_charge\": null, \"travel_distance\": 0, \"estimated_time\": \"02:30\", \"date\": \"2019-05-20\", \"duration\": \"01:40\", \"running\": false, \"tracking\": {}}",
    );
    bexio
        .timesheets()
        .edit(1, &Default::default())
        .await
        .expect("v2EditTimesheet");
    sent(&http, "POST", "/2.0/timesheet/1");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio.timesheets().delete(1).await.expect("DeleteTimesheet");
    sent(&http, "DELETE", "/2.0/timesheet/1");
    drop(http);

    let http = answering("[{\"id\": 2, \"name\": \"In Progress\"}]");
    bexio
        .timesheets()
        .list_status(&Default::default())
        .await
        .expect("v2ListTimeSheetStatus");
    sent(&http, "GET", "/2.0/timesheet_status");
    drop(http);
}

#[laravel::test(app = create)]
async fn titles(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering("[{\"id\": 1, \"name\": \"Dr.\"}]");
    bexio
        .titles()
        .list(&Default::default())
        .await
        .expect("v2ListTitles");
    sent(&http, "GET", "/2.0/title");
    drop(http);

    let http = answering("{\"id\": 1, \"name\": \"Dr.\"}");
    bexio
        .titles()
        .create(&Default::default())
        .await
        .expect("v2CreateTitle");
    sent(&http, "POST", "/2.0/title");
    drop(http);

    let http = answering("[{\"id\": 1, \"name\": \"Dr.\"}]");
    bexio
        .titles()
        .search(&Search::new().like("name", "sample"), &Default::default())
        .await
        .expect("v2SearchTitles");
    sent(&http, "POST", "/2.0/title/search");
    drop(http);

    let http = answering("{\"id\": 1, \"name\": \"Dr.\"}");
    bexio.titles().show(1).await.expect("v2ShowTitle");
    sent(&http, "GET", "/2.0/title/1");
    drop(http);

    let http = answering("{\"id\": 1, \"name\": \"Dr.\"}");
    bexio
        .titles()
        .edit(1, &Default::default())
        .await
        .expect("v2EditTitle");
    sent(&http, "POST", "/2.0/title/1");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio.titles().delete(1).await.expect("v2DeleteTitle");
    sent(&http, "DELETE", "/2.0/title/1");
    drop(http);
}

#[laravel::test(app = create)]
async fn units(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering("[{\"id\": 1, \"name\": \"h\"}]");
    bexio
        .units()
        .list(&Default::default())
        .await
        .expect("v2ListUnits");
    sent(&http, "GET", "/2.0/unit");
    drop(http);

    let http = answering("{\"id\": 1, \"name\": \"h\"}");
    bexio
        .units()
        .create(&Default::default())
        .await
        .expect("v2CreateUnit");
    sent(&http, "POST", "/2.0/unit");
    drop(http);

    let http = answering("[{\"id\": 1, \"name\": \"h\"}]");
    bexio
        .units()
        .search(&Search::new().like("name", "sample"), &Default::default())
        .await
        .expect("v2SearchUnits");
    sent(&http, "POST", "/2.0/unit/search");
    drop(http);

    let http = answering("{\"id\": 1, \"name\": \"h\"}");
    bexio.units().show(1).await.expect("v2ShowUnit");
    sent(&http, "GET", "/2.0/unit/1");
    drop(http);

    let http = answering("{\"id\": 1, \"name\": \"h\"}");
    bexio
        .units()
        .edit(1, &Default::default())
        .await
        .expect("v2EditUnit");
    sent(&http, "POST", "/2.0/unit/1");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio.units().delete(1).await.expect("v2DeleteUnit");
    sent(&http, "DELETE", "/2.0/unit/1");
    drop(http);
}

#[laravel::test(app = create)]
async fn user_management(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering(
        "[{\"id\": 4, \"salutation_type\": \"male\", \"firstname\": \"Rudolph\", \"lastname\": \"Smith\", \"email\": \"rudolph.smith@example.com\", \"is_superadmin\": true, \"is_accountant\": false}]",
    );
    bexio
        .user_management()
        .list(&Default::default())
        .await
        .expect("v3ListUsers");
    sent(&http, "GET", "/3.0/users");
    drop(http);

    let http = answering(
        "{\"id\": 4, \"salutation_type\": \"male\", \"firstname\": \"Rudolph\", \"lastname\": \"Smith\", \"email\": \"rudolph.smith@example.com\", \"is_superadmin\": true, \"is_accountant\": false}",
    );
    bexio.user_management().show(1).await.expect("v3ShowUser");
    sent(&http, "GET", "/3.0/users/1");
    drop(http);

    let http = answering(
        "{\"id\": 4, \"salutation_type\": \"male\", \"firstname\": \"Rudolph\", \"lastname\": \"Smith\", \"email\": \"rudolph.smith@example.com\", \"is_superadmin\": true, \"is_accountant\": false}",
    );
    bexio.user_management().show_me().await.expect("v3ShowMe");
    sent(&http, "GET", "/3.0/users/me");
    drop(http);

    let http = answering(
        "[{\"id\": 4, \"salutation_type\": \"male\", \"firstname\": \"Rudolph\", \"lastname\": \"Smith\", \"email\": \"rudolph.smith@bexio.com\", \"title_id\": null}]",
    );
    bexio
        .user_management()
        .list_fictional(&Default::default())
        .await
        .expect("v3ListFictionalUsers");
    sent(&http, "GET", "/3.0/fictional_users");
    drop(http);

    let http = answering(
        "{\"id\": 4, \"salutation_type\": \"male\", \"firstname\": \"Rudolph\", \"lastname\": \"Smith\", \"email\": \"rudolph.smith@bexio.com\", \"title_id\": null}",
    );
    bexio
        .user_management()
        .create_fictional(&Default::default())
        .await
        .expect("v3CreateFictionalUser");
    sent(&http, "POST", "/3.0/fictional_users");
    drop(http);

    let http = answering(
        "{\"id\": 4, \"salutation_type\": \"male\", \"firstname\": \"Rudolph\", \"lastname\": \"Smith\", \"email\": \"rudolph.smith@bexio.com\", \"title_id\": null}",
    );
    bexio
        .user_management()
        .show_fictional(1)
        .await
        .expect("v3ShowFictionalUser");
    sent(&http, "GET", "/3.0/fictional_users/1");
    drop(http);

    let http = answering(
        "{\"id\": 4, \"salutation_type\": \"male\", \"firstname\": \"Rudolph\", \"lastname\": \"Smith\", \"email\": \"rudolph.smith@bexio.com\", \"title_id\": null}",
    );
    bexio
        .user_management()
        .update_fictional(1, &Default::default())
        .await
        .expect("v3UpdateFictionalUser");
    sent(&http, "PATCH", "/3.0/fictional_users/1");
    drop(http);

    let http = answering("{\"success\": true}");
    bexio
        .user_management()
        .delete_fictional(1)
        .await
        .expect("v3DeleteFictionalUser");
    sent(&http, "DELETE", "/3.0/fictional_users/1");
    drop(http);
}

#[laravel::test(app = create)]
async fn vat_periods(_app: Application) {
    let bexio = Bexio::with_token("token");

    let http = answering(
        "[{\"id\": 1, \"start\": \"2018-01-01\", \"end\": \"2018-03-31\", \"type\": \"quarter\", \"status\": \"closed\", \"closed_at\": \"2018-04-28\"}]",
    );
    bexio
        .vat_periods()
        .list(&Default::default())
        .await
        .expect("ListVatPeriods");
    sent(&http, "GET", "/3.0/accounting/vat_periods");
    drop(http);

    let http = answering(
        "{\"id\": 1, \"start\": \"2018-01-01\", \"end\": \"2018-03-31\", \"type\": \"quarter\", \"status\": \"closed\", \"closed_at\": \"2018-04-28\"}",
    );
    bexio.vat_periods().show(1).await.expect("ShowVatPeriod");
    sent(&http, "GET", "/3.0/accounting/vat_periods/1");
    drop(http);
}
