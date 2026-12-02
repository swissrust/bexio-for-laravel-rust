# Every operation

All operations of bexio's API, and the method the package has for each. Written by `tools/generate.py`.

## Absences

`bexio.absences()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | Retrieving absences of employee for given year | `GET /4.0/payroll/employees/{employeeId}/absences` |
| `create` | Create absence for employee | `POST /4.0/payroll/employees/{employeeId}/absences` |
| `show` | Retrieving absence for employee with given absence id | `GET /4.0/payroll/employees/{employeeId}/absences/{absenceId}` |
| `update` | Updating existing absence | `PUT /4.0/payroll/employees/{employeeId}/absences/{absenceId}` |
| `delete` | Deleting employee absence with given id | `DELETE /4.0/payroll/employees/{employeeId}/absences/{absenceId}` |

## Account Groups

`bexio.account_groups()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | Fetch a list of account groups | `GET /2.0/account_groups` |

## Accounts

`bexio.accounts()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | Fetch a list of accounts | `GET /2.0/accounts` |
| `search` | Search Accounts | `POST /2.0/accounts/search` |

## Additional Addresses

`bexio.additional_addresses()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | Fetch a list of additional addresses | `GET /2.0/contact/{contact_id}/additional_address` |
| `create` | Create additional address | `POST /2.0/contact/{contact_id}/additional_address` |
| `search` | Search additional addresses | `POST /2.0/contact/{contact_id}/additional_address/search` |
| `show` | Fetch an additional address | `GET /2.0/contact/{contact_id}/additional_address/{additional_address_id}` |
| `edit` | Edit an additional address | `POST /2.0/contact/{contact_id}/additional_address/{additional_address_id}` |
| `delete` | Delete an additional address | `DELETE /2.0/contact/{contact_id}/additional_address/{additional_address_id}` |

## Bank Accounts

`bexio.bank_accounts()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | Fetch a list of bank accounts | `GET /3.0/banking/accounts` |
| `show` | Fetch a single bank account | `GET /3.0/banking/accounts/{bank_account_id}` |

## Bills

`bexio.bills()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | Get Bills | `GET /4.0/purchase/bills` |
| `create` | Create new Bill | `POST /4.0/purchase/bills` |
| `show` | Get Bill | `GET /4.0/purchase/bills/{id}` |
| `update` | Update Bill | `PUT /4.0/purchase/bills/{id}` |
| `delete` | Delete Bill | `DELETE /4.0/purchase/bills/{id}` |
| `update_booking_status` | Update Bill status | `PUT /4.0/purchase/bills/{id}/bookings/{status}` |
| `run_action` | Execute Bill action | `POST /4.0/purchase/bills/{id}/actions` |
| `validate_document_number` | Validate whether document number is available or not | `GET /4.0/purchase/documentnumbers/bills` |

## Business Activities

`bexio.business_activities()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | Fetch a list of business activities | `GET /2.0/client_service` |
| `create` | Create business activity | `POST /2.0/client_service` |
| `search` | Search business activities | `POST /2.0/client_service/search` |

## Business Years

`bexio.business_years()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | Fetch a list of business years | `GET /3.0/accounting/business_years` |
| `show` | Fetch a business year | `GET /3.0/accounting/business_years/{business_year_id}` |

## Calendar Years

`bexio.calendar_years()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | Fetch a list of calendar years | `GET /3.0/accounting/calendar_years` |
| `create` | Create calendar year. | `POST /3.0/accounting/calendar_years` |
| `search` | Search calendar years | `POST /3.0/accounting/calendar_years/search` |
| `show` | Fetch a calendar year | `GET /3.0/accounting/calendar_years/{calendar_year_id}` |

## Comments

`bexio.comments()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | Fetch a list of comments | `GET /2.0/{kb_document_type}/{document_id}/comment` |
| `create` | Create a comment | `POST /2.0/{kb_document_type}/{document_id}/comment` |
| `show` | Fetch a comment | `GET /2.0/{kb_document_type}/{document_id}/comment/{comment_id}` |

## Communication Types

`bexio.communication_types()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | Fetch a list of communication types | `GET /2.0/communication_kind` |
| `search` | Search communication types | `POST /2.0/communication_kind/search` |

## Company Profile

`bexio.company_profile()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | Fetch a list of company profiles | `GET /2.0/company_profile` |
| `show` | Show company profile | `GET /2.0/company_profile/{profile_id}` |

## Contact Groups

`bexio.contact_groups()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | Fetch a list of contact groups | `GET /2.0/contact_group` |
| `create` | Create contact group | `POST /2.0/contact_group` |
| `search` | Search contact groups | `POST /2.0/contact_group/search` |
| `show` | Fetch a contact group | `GET /2.0/contact_group/{contact_group_id}` |
| `edit` | Edit a contact group | `POST /2.0/contact_group/{contact_group_id}` |
| `delete` | Delete a contact group | `DELETE /2.0/contact_group/{contact_group_id}` |

## Contact Relations

`bexio.contact_relations()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | Fetch a list of contact relations | `GET /2.0/contact_relation` |
| `create` | Create contact relation | `POST /2.0/contact_relation` |
| `search` | Search contact relations | `POST /2.0/contact_relation/search` |
| `show` | Fetch a contact relation | `GET /2.0/contact_relation/{contact_relation_id}` |
| `edit` | Edit a contact relation | `POST /2.0/contact_relation/{contact_relation_id}` |
| `delete` | Delete a contact relation | `DELETE /2.0/contact_relation/{contact_relation_id}` |

## Contact Sectors

`bexio.contact_sectors()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | Fetch a list of contact sectors | `GET /2.0/contact_branch` |
| `search` | Search contact sectors | `POST /2.0/contact_branch/search` |

## Contacts

`bexio.contacts()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | Fetch a list of contacts | `GET /2.0/contact` |
| `create` | Create contact | `POST /2.0/contact` |
| `search` | Search contacts | `POST /2.0/contact/search` |
| `show` | Fetch a contact | `GET /2.0/contact/{contact_id}` |
| `edit` | Edit a contact | `POST /2.0/contact/{contact_id}` |
| `delete` | Delete a contact | `DELETE /2.0/contact/{contact_id}` |
| `bulk_create` | Bulk create contacts | `POST /2.0/contact/_bulk_create` |
| `restore` | Restore a contact | `PATCH /2.0/contact/{contact_id}/restore` |

## Countries

`bexio.countries()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | Fetch a list of countries | `GET /2.0/country` |
| `create` | Create country | `POST /2.0/country` |
| `search` | Search countries | `POST /2.0/country/search` |
| `show` | Fetch a country | `GET /2.0/country/{country_id}` |
| `edit` | Edit a country | `POST /2.0/country/{country_id}` |
| `delete` | Delete a country | `DELETE /2.0/country/{country_id}` |

## Currencies

`bexio.currencies()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | Fetch a list of currencies | `GET /3.0/currencies` |
| `create` | Create a currency | `POST /3.0/currencies` |
| `show` | Fetch a currency | `GET /3.0/currencies/{currency_id}` |
| `update` | Update a currency | `PATCH /3.0/currencies/{currency_id}` |
| `delete` | Delete a currency | `DELETE /3.0/currencies/{currency_id}` |
| `list_exchange_rates` | Fetch exchange rates for currencies | `GET /3.0/currencies/{currency_id}/exchange_rates` |
| `list_codes` | Fetch all possible currency codes | `GET /3.0/currencies/codes` |

## Default positions

`bexio.default_positions()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | Fetch a list of default positions | `GET /2.0/{kb_document_type}/{document_id}/kb_position_custom` |
| `create` | Create a default position | `POST /2.0/{kb_document_type}/{document_id}/kb_position_custom` |
| `show` | Fetch a default position | `GET /2.0/{kb_document_type}/{document_id}/kb_position_custom/{position_id}` |
| `edit` | Edit a default position | `POST /2.0/{kb_document_type}/{document_id}/kb_position_custom/{position_id}` |
| `delete` | Delete a default position | `DELETE /2.0/{kb_document_type}/{document_id}/kb_position_custom/{position_id}` |

## Deliveries

`bexio.deliveries()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | Fetch a list of deliveries | `GET /2.0/kb_delivery` |
| `show` | Fetch a delivery | `GET /2.0/kb_delivery/{delivery_id}` |
| `issue` | Issue a delivery | `POST /2.0/kb_delivery/{delivery_id}/issue` |

## Discount positions

`bexio.discount_positions()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | Fetch a list of discount positions | `GET /2.0/{kb_document_type}/{document_id}/kb_position_discount` |
| `create` | Create a discount position | `POST /2.0/{kb_document_type}/{document_id}/kb_position_discount` |
| `show` | Fetch a discount position | `GET /2.0/{kb_document_type}/{document_id}/kb_position_discount/{position_id}` |
| `edit` | Edit a discount position | `POST /2.0/{kb_document_type}/{document_id}/kb_position_discount/{position_id}` |
| `delete` | Delete a discount position | `DELETE /2.0/{kb_document_type}/{document_id}/kb_position_discount/{position_id}` |

## Document Settings

`bexio.document_settings()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | Fetch a list of document settings | `GET /2.0/kb_item_setting` |

## Document templates

`bexio.document_templates()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | List document templates | `GET /3.0/document_templates` |

## Documents

`bexio.documents()`

| Method | Does | Request |
| --- | --- | --- |
| `download_salary_certificate` | Retrieving pdf for employee for given month *(deprecated)* | `GET /4.0/payroll/employees/{employeeId}/paystub-pdf/{year}/{month}` |
| `download_paystub` | Download paystub pdf for employee for given month | `GET /4.0/payroll/employees/{employeeId}/paystub-pdf-download/{year}/{month}` |

## Employees

`bexio.employees()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | Retrieves all active employees | `GET /4.0/payroll/employees` |
| `create` | Create employee | `POST /4.0/payroll/employees` |
| `show` | Retrieve a single employee on a specific date | `GET /4.0/payroll/employees/{employeeId}` |
| `update` | Update employee | `PATCH /4.0/payroll/employees/{employeeId}` |

## Expenses

`bexio.expenses()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | Get Expenses | `GET /4.0/expenses` |
| `create` | Create new Expense | `POST /4.0/expenses` |
| `show` | Get Expense | `GET /4.0/expenses/{id}` |
| `update` | Update Expense | `PUT /4.0/expenses/{id}` |
| `delete` | Delete Expense | `DELETE /4.0/expenses/{id}` |
| `update_booking_status` | Update Expense status | `PUT /4.0/expenses/{id}/bookings/{status}` |
| `run_action` | Execute Expense action | `POST /4.0/expenses/{id}/actions` |
| `validate_document_number` | Validate whether document number is available or not | `GET /4.0/expenses/documentnumbers` |

## Files

`bexio.files()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | Fetch a list of files | `GET /3.0/files` |
| `create` | Create new file | `POST /3.0/files` |
| `search` | Search files | `POST /3.0/files/search` |
| `show` | Get single file | `GET /3.0/files/{file_id}` |
| `update` | Update existing file | `PATCH /3.0/files/{file_id}` |
| `delete` | Delete a existing file | `DELETE /3.0/files/{file_id}` |
| `download` | Download file | `GET /3.0/files/{file_id}/download` |
| `preview` | Get file preview | `GET /3.0/files/{file_id}/preview` |
| `show_usage` | Show file usage | `GET /3.0/files/{file_id}/usage` |

## Invoices

`bexio.invoices()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | Fetch a list of invoices | `GET /2.0/kb_invoice` |
| `create` | Create invoice | `POST /2.0/kb_invoice` |
| `search` | Search invoices | `POST /2.0/kb_invoice/search` |
| `show` | Fetch an invoice | `GET /2.0/kb_invoice/{invoice_id}` |
| `edit` | Edit an invoice | `POST /2.0/kb_invoice/{invoice_id}` |
| `delete` | Delete an invoice | `DELETE /2.0/kb_invoice/{invoice_id}` |
| `show_pdf` | Show PDF | `GET /2.0/kb_invoice/{invoice_id}/pdf` |
| `copy` | Copy a invoice | `POST /2.0/kb_invoice/{invoice_id}/copy` |
| `issue` | Issue an invoice | `POST /2.0/kb_invoice/{invoice_id}/issue` |
| `revert_issue` | Sets issued invoice to draft | `POST /2.0/kb_invoice/{invoice_id}/revert_issue` |
| `cancel` | Cancel an invoice | `POST /2.0/kb_invoice/{invoice_id}/cancel` |
| `mark_as_sent` | Mark invoice as sent | `POST /2.0/kb_invoice/{invoice_id}/mark_as_sent` |
| `send` | Send an invoice | `POST /2.0/kb_invoice/{invoice_id}/send` |
| `list_payments` | Fetch a list of payments | `GET /2.0/kb_invoice/{invoice_id}/payment` |
| `create_payment` | Create payment | `POST /2.0/kb_invoice/{invoice_id}/payment` |
| `show_payment` | Fetch a payment | `GET /2.0/kb_invoice/{invoice_id}/payment/{payment_id}` |
| `delete_payment` | Delete a payment | `DELETE /2.0/kb_invoice/{invoice_id}/payment/{payment_id}` |
| `list_reminders` | Fetch a list of reminders | `GET /2.0/kb_invoice/{invoice_id}/kb_reminder` |
| `create_reminder` | Create reminder | `POST /2.0/kb_invoice/{invoice_id}/kb_reminder` |
| `search_reminders` | Search invoice reminders | `POST /2.0/kb_invoice/{invoice_id}/kb_reminder/search` |
| `show_reminder` | Fetch a reminder | `GET /2.0/kb_invoice/{invoice_id}/kb_reminder/{reminder_id}` |
| `delete_reminder` | Delete a reminder | `DELETE /2.0/kb_invoice/{invoice_id}/kb_reminder/{reminder_id}` |
| `mark_reminder_as_sent` | Mark reminder as sent | `POST /2.0/kb_invoice/{invoice_id}/kb_reminder/{reminder_id}/mark_as_sent` |
| `mark_reminder_as_unsent` | Mark reminder as unsent | `POST /2.0/kb_invoice/{invoice_id}/kb_reminder/{reminder_id}/mark_as_unsent` |
| `send_reminder` | Send a reminder | `POST /2.0/kb_invoice/{invoice_id}/kb_reminder/{reminder_id}/send` |
| `show_reminder_pdf` | Show reminder PDF | `GET /2.0/kb_invoice/{invoice_id}/kb_reminder/{reminder_id}/pdf` |

## Item positions

`bexio.item_positions()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | Fetch a list of item positions | `GET /2.0/{kb_document_type}/{document_id}/kb_position_article` |
| `create` | Create an item position | `POST /2.0/{kb_document_type}/{document_id}/kb_position_article` |
| `show` | Fetch an item position | `GET /2.0/{kb_document_type}/{document_id}/kb_position_article/{position_id}` |
| `edit` | Edit an item position | `POST /2.0/{kb_document_type}/{document_id}/kb_position_article/{position_id}` |
| `delete` | Delete a item position | `DELETE /2.0/{kb_document_type}/{document_id}/kb_position_article/{position_id}` |

## Items

`bexio.items()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | Fetch a list of items | `GET /2.0/article` |
| `create` | Create item | `POST /2.0/article` |
| `search` | Search items | `POST /2.0/article/search` |
| `show` | Fetch an item | `GET /2.0/article/{article_id}` |
| `edit` | Edit an item | `POST /2.0/article/{article_id}` |
| `delete` | Delete an item | `DELETE /2.0/article/{article_id}` |

## Languages

`bexio.languages()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | Fetch a list of languages | `GET /2.0/language` |
| `search` | Search languages | `POST /2.0/language/search` |

## Manual Entries

`bexio.manual_entries()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | Fetch a list of manual entries | `GET /3.0/accounting/manual_entries` |
| `create` | Create manual entry | `POST /3.0/accounting/manual_entries` |
| `update` | Update manual entry | `PUT /3.0/accounting/manual_entries/{manual_entry_id}` |
| `delete` | Delete manual entry | `DELETE /3.0/accounting/manual_entries/{manual_entry_id}` |
| `get_next_reference_number` | Get next reference number | `GET /3.0/accounting/manual_entries/next_ref_nr` |
| `list_files` | Fetch files of manual entry line | `GET /3.0/accounting/manual_entries/{manual_entry_id}/entries/{entry_id}/files` |
| `upload_file` | Add file to manual entry line | `POST /3.0/accounting/manual_entries/{manual_entry_id}/entries/{entry_id}/files` |
| `show_file` | Fetch file of manual entry line | `GET /3.0/accounting/manual_entries/{manual_entry_id}/entries/{entry_id}/files/{file_id}` |
| `delete_file` | Delete connection between file and manual entry line | `DELETE /3.0/accounting/manual_entries/{manual_entry_id}/entries/{entry_id}/files/{file_id}` |
| `list_compound_files` | Fetch files of manual compound entry | `GET /3.0/accounting/manual_entries/{manual_entry_id}/files` |
| `upload_compound_file` | Add file to manual compound entry | `POST /3.0/accounting/manual_entries/{manual_entry_id}/files` |
| `show_compound_file` | Fetch file of manual compound entry | `GET /3.0/accounting/manual_entries/{manual_entry_id}/files/{file_id}` |
| `delete_compound_file` | Delete connection between file and manual compound entry | `DELETE /3.0/accounting/manual_entries/{manual_entry_id}/files/{file_id}` |

## Notes

`bexio.notes()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | Fetch a list of notes | `GET /2.0/note` |
| `create` | Create note | `POST /2.0/note` |
| `search` | Search notes | `POST /2.0/note/search` |
| `show` | Fetch a note | `GET /2.0/note/{note_id}` |
| `edit` | Edit a note | `POST /2.0/note/{note_id}` |
| `delete` | Delete a note | `DELETE /2.0/note/{note_id}` |

## Orders

`bexio.orders()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | Fetch a list of orders | `GET /2.0/kb_order` |
| `create` | Create order | `POST /2.0/kb_order` |
| `search` | Search orders | `POST /2.0/kb_order/search` |
| `show` | Fetch an order | `GET /2.0/kb_order/{order_id}` |
| `edit` | Edit an order | `POST /2.0/kb_order/{order_id}` |
| `delete` | Delete an order | `DELETE /2.0/kb_order/{order_id}` |
| `create_delivery` | Create delivery from order | `POST /2.0/kb_order/{order_id}/delivery` |
| `create_invoice` | Create invoice from order | `POST /2.0/kb_order/{order_id}/invoice` |
| `show_pdf` | Show PDF | `GET /2.0/kb_order/{order_id}/pdf` |
| `show_repetition` | Show repetition | `GET /2.0/kb_order/{order_id}/repetition` |
| `edit_repetition` | Edit a repetition | `POST /2.0/kb_order/{order_id}/repetition` |
| `delete_repetition` | Delete a repetition | `DELETE /2.0/kb_order/{order_id}/repetition` |

## Outgoing Payment

`bexio.outgoing_payment()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | Retrieve Outgoing Payments | `GET /4.0/purchase/outgoing-payments` |
| `create` | Create new Outgoing Payment | `POST /4.0/purchase/outgoing-payments` |
| `update` | Edit Outgoing Payment | `PUT /4.0/purchase/outgoing-payments` |
| `show` | Get Outgoing Payment | `GET /4.0/purchase/outgoing-payments/{id}` |
| `delete` | Delete Outgoing Payment | `DELETE /4.0/purchase/outgoing-payments/{id}` |

## Pagebreak positions

`bexio.pagebreak_positions()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | Fetch a list of pagebreak positions | `GET /2.0/{kb_document_type}/{document_id}/kb_position_pagebreak` |
| `create` | Create a pagebreak position | `POST /2.0/{kb_document_type}/{document_id}/kb_position_pagebreak` |
| `show` | Fetch a pagebreak position | `GET /2.0/{kb_document_type}/{document_id}/kb_position_pagebreak/{position_id}` |
| `edit` | Edit a pagebreak position | `POST /2.0/{kb_document_type}/{document_id}/kb_position_pagebreak/{position_id}` |
| `delete` | Delete a pagebreak position | `DELETE /2.0/{kb_document_type}/{document_id}/kb_position_pagebreak/{position_id}` |

## Payment Types

`bexio.payment_types()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | Fetch a list of payment types | `GET /2.0/payment_type` |
| `search` | Search payment types | `POST /2.0/payment_type/search` |

## Payments

`bexio.payments()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | Fetch a list of all payments | `GET /4.0/banking/payments` |
| `create` | Create a payment | `POST /4.0/banking/payments` |
| `show` | Get a payment | `GET /4.0/banking/payments/{payment_id}` |
| `update` | Update a payment | `PUT /4.0/banking/payments/{payment_id}` |
| `delete` | Delete a payment | `DELETE /4.0/banking/payments/{payment_id}` |
| `cancel` | Cancel a payment | `POST /4.0/banking/payments/{payment_id}/cancel` |

## Permissions

`bexio.permissions()`

| Method | Does | Request |
| --- | --- | --- |
| `show` | Get access information of logged in user | `GET /3.0/permissions` |

## Projects

`bexio.projects()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | Fetch a list of projects | `GET /2.0/pr_project` |
| `create` | Create project | `POST /2.0/pr_project` |
| `search` | Search projects | `POST /2.0/pr_project/search` |
| `show` | Fetch a project | `GET /2.0/pr_project/{project_id}` |
| `edit` | Edit a project | `POST /2.0/pr_project/{project_id}` |
| `delete` | Delete a project | `DELETE /2.0/pr_project/{project_id}` |
| `archive` | Archive a project | `POST /2.0/pr_project/{project_id}/archive` |
| `unarchive` | Unarchive a project | `POST /2.0/pr_project/{project_id}/reactivate` |
| `list_status` | Project status | `GET /2.0/pr_project_state` |
| `list_type` | Project types | `GET /2.0/pr_project_type` |
| `list_milestones` | Fetch a list of milestones | `GET /3.0/projects/{project_id}/milestones` |
| `create_milestone` | Create milestone | `POST /3.0/projects/{project_id}/milestones` |
| `show_milestone` | Fetch a milestone | `GET /3.0/projects/{project_id}/milestones/{milestone_id}` |
| `edit_milestone` | Edit a milestone | `POST /3.0/projects/{project_id}/milestones/{milestone_id}` |
| `delete_milestone` | Delete a milestone | `DELETE /3.0/projects/{project_id}/milestones/{milestone_id}` |
| `list_work_packages` | Fetch a list of work packages | `GET /3.0/projects/{project_id}/packages` |
| `create_work_package` | Create work package | `POST /3.0/projects/{project_id}/packages` |
| `show_work_package` | Fetch a work package | `GET /3.0/projects/{project_id}/packages/{package_id}` |
| `edit_work_package` | Edit a work package | `PATCH /3.0/projects/{project_id}/packages/{package_id}` |
| `delete_work_package` | Delete a work package | `DELETE /3.0/projects/{project_id}/packages/{package_id}` |

## Purchase Orders

`bexio.purchase_orders()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | Fetch a list of purchase orders | `GET /3.0/purchase_orders` |
| `create` | Create a purchase order | `POST /3.0/purchase_orders` |
| `show` | Fetch a single purchase order | `GET /3.0/purchase_orders/{purchase_order_id}` |
| `update` | Update a single purchase order | `PUT /3.0/purchase_orders/{purchase_order_id}` |
| `delete` | Delete a purchase order | `DELETE /3.0/purchase_orders/{purchase_order_id}` |

## Quotes

`bexio.quotes()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | Fetch a list of quotes | `GET /2.0/kb_offer` |
| `create` | Create quote | `POST /2.0/kb_offer` |
| `search` | Search quotes | `POST /2.0/kb_offer/search` |
| `show` | Fetch a quote | `GET /2.0/kb_offer/{quote_id}` |
| `edit` | Edit a quote | `POST /2.0/kb_offer/{quote_id}` |
| `delete` | Delete a quote | `DELETE /2.0/kb_offer/{quote_id}` |
| `issue` | Issue a quote | `POST /2.0/kb_offer/{quote_id}/issue` |
| `revert_issue` | Revert issue a quote | `POST /2.0/kb_offer/{quote_id}/revertIssue` |
| `accept` | Accept a quote | `POST /2.0/kb_offer/{quote_id}/accept` |
| `decline` | Decline a quote | `POST /2.0/kb_offer/{quote_id}/reject` |
| `reissue` | Reissue a quote | `POST /2.0/kb_offer/{quote_id}/reissue` |
| `mark_as_sent` | Mark quote as sent | `POST /2.0/kb_offer/{quote_id}/mark_as_sent` |
| `show_pdf` | Show PDF | `GET /2.0/kb_offer/{quote_id}/pdf` |
| `send` | Send a quote | `POST /2.0/kb_offer/{quote_id}/send` |
| `copy` | Copy a quote | `POST /2.0/kb_offer/{quote_id}/copy` |
| `create_order` | Create order from quote | `POST /2.0/kb_offer/{quote_id}/order` |
| `create_invoice` | Create invoice from quote | `POST /2.0/kb_offer/{quote_id}/invoice` |

## Reports

`bexio.reports()`

| Method | Does | Request |
| --- | --- | --- |
| `list_journal_entries` | Journal | `GET /3.0/accounting/journal` |

## Salutations

`bexio.salutations()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | Fetch a list of salutations | `GET /2.0/salutation` |
| `create` | Create salutation | `POST /2.0/salutation` |
| `search` | Search salutations | `POST /2.0/salutation/search` |
| `show` | Fetch a salutation | `GET /2.0/salutation/{salutation_id}` |
| `edit` | Edit a salutation | `POST /2.0/salutation/{salutation_id}` |
| `delete` | Delete a salutation | `DELETE /2.0/salutation/{salutation_id}` |

## Stock Areas

`bexio.stock_areas()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | Fetch a list of stock areas | `GET /2.0/stock_place` |
| `search` | Search stock areas | `POST /2.0/stock_place/search` |

## Stock locations

`bexio.stock_locations()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | Fetch a list of stock locations | `GET /2.0/stock` |
| `search` | Search stock locations | `POST /2.0/stock/search` |

## Sub positions

`bexio.sub_positions()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | Fetch a list of sub positions | `GET /2.0/{kb_document_type}/{document_id}/kb_position_subposition` |
| `create` | Create a sub position | `POST /2.0/{kb_document_type}/{document_id}/kb_position_subposition` |
| `show` | Fetch a sub position | `GET /2.0/{kb_document_type}/{document_id}/kb_position_subposition/{position_id}` |
| `edit` | Edit a sub position | `POST /2.0/{kb_document_type}/{document_id}/kb_position_subposition/{position_id}` |
| `delete` | Delete a sub position | `DELETE /2.0/{kb_document_type}/{document_id}/kb_position_subposition/{position_id}` |

## Subtotal positions

`bexio.subtotal_positions()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | Fetch a list of subtotal positions | `GET /2.0/{kb_document_type}/{document_id}/kb_position_subtotal` |
| `create` | Create a subtotal position | `POST /2.0/{kb_document_type}/{document_id}/kb_position_subtotal` |
| `show` | Fetch a subtotal position | `GET /2.0/{kb_document_type}/{document_id}/kb_position_subtotal/{position_id}` |
| `edit` | Edit a subtotal position | `POST /2.0/{kb_document_type}/{document_id}/kb_position_subtotal/{position_id}` |
| `delete` | Delete a subtotal position | `DELETE /2.0/{kb_document_type}/{document_id}/kb_position_subtotal/{position_id}` |

## Tasks

`bexio.tasks()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | Fetch a list of tasks | `GET /2.0/task` |
| `create` | Create task | `POST /2.0/task` |
| `search` | Search tasks | `POST /2.0/task/search` |
| `show` | Fetch a task | `GET /2.0/task/{task_id}` |
| `edit` | Edit a task | `POST /2.0/task/{task_id}` |
| `delete` | Delete a task | `DELETE /2.0/task/{task_id}` |
| `list_priorities` | Task priorities | `GET /2.0/todo_priority` |
| `list_status` | Task status | `GET /2.0/todo_status` |

## Taxes

`bexio.taxes()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | Fetch a list of taxes | `GET /3.0/taxes` |
| `show` | Fetch a tax | `GET /3.0/taxes/{tax_id}` |
| `delete` | Delete a tax | `DELETE /3.0/taxes/{tax_id}` |

## Text positions

`bexio.text_positions()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | Fetch a list of text positions | `GET /2.0/{kb_document_type}/{document_id}/kb_position_text` |
| `create` | Create a text position | `POST /2.0/{kb_document_type}/{document_id}/kb_position_text` |
| `show` | Fetch a text position | `GET /2.0/{kb_document_type}/{document_id}/kb_position_text/{position_id}` |
| `edit` | Edit a text position | `POST /2.0/{kb_document_type}/{document_id}/kb_position_text/{position_id}` |
| `delete` | Delete a text position | `DELETE /2.0/{kb_document_type}/{document_id}/kb_position_text/{position_id}` |

## Timesheets

`bexio.timesheets()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | Fetch a list of timesheets | `GET /2.0/timesheet` |
| `create` | Create timesheet | `POST /2.0/timesheet` |
| `search` | Search timesheets | `POST /2.0/timesheet/search` |
| `show` | Fetch a timesheet | `GET /2.0/timesheet/{timesheet_id}` |
| `edit` | Edit a timesheet | `POST /2.0/timesheet/{timesheet_id}` |
| `delete` | Delete a timesheet | `DELETE /2.0/timesheet/{timesheet_id}` |
| `list_status` | Timesheet status | `GET /2.0/timesheet_status` |

## Titles

`bexio.titles()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | Fetch a list of titles | `GET /2.0/title` |
| `create` | Create title | `POST /2.0/title` |
| `search` | Search titles | `POST /2.0/title/search` |
| `show` | Fetch a title | `GET /2.0/title/{title_id}` |
| `edit` | Edit a title | `POST /2.0/title/{title_id}` |
| `delete` | Delete a title | `DELETE /2.0/title/{title_id}` |

## Units

`bexio.units()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | Fetch a list of units | `GET /2.0/unit` |
| `create` | Create unit | `POST /2.0/unit` |
| `search` | Search units | `POST /2.0/unit/search` |
| `show` | Fetch a unit | `GET /2.0/unit/{unit_id}` |
| `edit` | Edit a unit | `POST /2.0/unit/{unit_id}` |
| `delete` | Delete a unit | `DELETE /2.0/unit/{unit_id}` |

## User Management

`bexio.user_management()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | Fetch a list of users | `GET /3.0/users` |
| `show` | Fetch a user | `GET /3.0/users/{user_id}` |
| `show_me` | Fetch the authenticated user | `GET /3.0/users/me` |
| `list_fictional` | Fetch a list of fictional users | `GET /3.0/fictional_users` |
| `create_fictional` | Create a fictional user | `POST /3.0/fictional_users` |
| `show_fictional` | Fetch a fictional User | `GET /3.0/fictional_users/{fictional_user_id}` |
| `update_fictional` | Update a fictional User | `PATCH /3.0/fictional_users/{fictional_user_id}` |
| `delete_fictional` | Delete a fictional user | `DELETE /3.0/fictional_users/{fictional_user_id}` |

## Vat Periods

`bexio.vat_periods()`

| Method | Does | Request |
| --- | --- | --- |
| `list` | Fetch a list of vat periods | `GET /3.0/accounting/vat_periods` |
| `show` | Fetch a vat period | `GET /3.0/accounting/vat_periods/{vat_period_id}` |
