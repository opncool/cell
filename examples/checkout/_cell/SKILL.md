---
name: checkout-cell
description: Inspect checkout settings and exercise Space-scoped storage in a test deployment.
---

# Checkout

Use the supplied private Cell base URL and pass the access secret as an HTTP header. The OpenAPI document lives at `_cell/openapi.json`.

- `GET /` validates payment settings and returns only the banner, promotion and timeout. Missing or invalid values yield HTTP 422.
- `POST /views` increments the shared view counter. Every call changes its value.
- `POST /inventory` opens or creates the inventory table and queries its first page.
- `POST /order` creates an order and reserves two units of the demo SKU atomically. `POST /order/transaction` uses the interactive transaction API for the same operation. Initialize inventory with at least two demo units first.
- `POST /stream` replaces the capacity storage key `checkout/sample` with 1 MiB of demonstration bytes and reads the data back.

Use an isolated test Space for operations that change data. For failures retain the request ID, and check the stored state before retrying a write.

## Order and recovery exercises

- Seed the demonstration customer, order and three lines with `POST /orders/seed`. Read `POST /orders/report` with `page_index` starting at 0 and optional `no_total`. For a separate single-shop reservation first stock the demo SKU, then submit `order_no` to `POST /orders/reserve`. Retain that number to check the outcome.
- `POST /offers` creates a 60-second marker if absent. `POST /snapshots` saves two reports. Continue `POST /snapshots/next` with the returned `next` in `after` until it is null, including empty pages.
- `POST /drafts` creates a draft. Pass its `id` and its version as `if_version` to `POST /drafts/edit`. An outdated version fails without overwriting anyone's edit.
- Before `POST /receipts`, save a fresh UUID as `upload_id`. Supply `if_version` to replace a known version. To check an interrupted completion use `POST /receipts/recover` with the original ID. A receipt describes that upload, even after later replacements.
- `POST /tasks/plan` initializes a sample task and proposes a fixed change. When planned, review the changes and save `submission_id` and `expected_version`. Only on approval send both to `POST /tasks/apply`. Use `POST /tasks/status` with the saved ID to check completion. A ready plan needs no further apply.
