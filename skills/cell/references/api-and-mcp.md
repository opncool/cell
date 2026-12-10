# Cell 控制面 API 与平台 MCP

Base URL: `https://api.cell.cool` (or local override via `--api-url` / `CELL_API_URL`).
Authentication: browser account Cookie with Origin/CSRF for writes, or `Authorization: Bearer <CLI session credential>` obtained through `cell login`. CLI and Web use the same current account and Space role.
Correlation: every response includes `x-request-id`.

The user CLI is `cell`; its cloud module calls this public API without platform implementation dependencies. CLI syntax and profile configuration are maintained in the [Cell developer handbook](https://github.com/opncool/cell/blob/main/docs/development.md#官方云平台发布与管理).

## Space roles and sessions

Owner manages members, invitations and whole-Space suspension/resumption. Editor manages resources and configuration. Viewer reads resources. All roles can manage their own account, CLI sessions and account deletion. The server checks current membership for direct HTTP and MCP calls as well as CLI/Web operations; no permission-scope selector or manually created API Token is needed.

`POST /auth/cli/requests` starts browser approval, followed by a proof-bound one-time `/auth/cli/exchange`. Ordinary automation uses the independently revocable account session saved by the CLI. Never put credentials, invitation links, secret values or session files in logs, repositories or artifacts.

Space collaboration uses stable IDs: list/create `/spaces`, inspect `/spaces/{space_id}`, members `/spaces/{space_id}/members`, leave `/spaces/{space_id}/leave`, active invitations `/spaces/{space_id}/invites`. Owner creates single-person bearer links (default 24 hours) with adjustable expiry and revocation. Preview does not consume a link; successful first membership creation does. Cell-specific hosting state is `/spaces/{space_id}/hosting`.

## Pagination & Error Contract

- Resource list endpoints use `Pos` query parameters (`page_index`, `page_size` `1..=100`, comma-separated `order_by=<col>.<asc|desc>`) and return `Paged<T>` (`items`, `page_index`, `page_size`, `total_pages`, `total_items`).
- Time-series logs (`GET /spaces/{space}/cells/{cell}/logs`) use `start_time`, `end_time`, `request_id`, `limit` (`1..=500`), and `cursor`.
- Configuration PUT/DELETE and Cell settings PATCH use `expected_version` from the current metadata. Use 0 to create a new configuration key. Stale writes return 409 `RESOURCE_MODIFIED` without replacing the current value; refresh and decide before retrying. MCP `env_set`, `env_delete` and `cell_update_settings` use the same revision field.
- Empty log results differ from 503 `LOGS_UNAVAILABLE`; logs are isolated by stable Space identity even after name reuse.
- Errors return `{ "name": "<MACHINE_CODE>", "message": "...", "data": ... }` with `x-request-id`.
- Write endpoints `POST /spaces`, `POST /spaces/{space}/cells`, and `POST /spaces/{space}/cells/{cell}/releases` accept `Idempotency-Key`.

## Platform MCP (`POST /mcp`)

Stateless Streamable HTTP JSON-RPC 2.0 (`MCP-Protocol-Version: 2025-11-25` or `2026-07-28`):

Send `Content-Type: application/json` with the CLI session credential. `initialize` negotiates `2025-11-25`; clients using `2026-07-28` use `server/discover` with that protocol version.

The service name is `cell`: `initialize` returns it in `result.serverInfo.name`, and `server/discover` returns it in `result._meta["io.modelcontextprotocol/serverInfo"].name`. Both identities report the API package version in `version`.

- Spaces: `space_list`, `space_create`
- Cells: `cell_list`, `cell_get`, `cell_create`, `cell_rollback`, `cell_update_settings`, `cell_delete`
- Env/Secrets: `env_list`, `env_set`, `env_delete`
- Logs: `cell_logs_query`
