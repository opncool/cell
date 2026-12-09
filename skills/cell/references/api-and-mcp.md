# Cell 控制面 API 与平台 MCP

Base URL: `https://api.cell.cool` (or local override via `--api-url` / `CELL_API_URL`).
Authentication: `Authorization: Bearer <token>`.
Correlation: every response includes `x-request-id`.

The user CLI is `cell`; its cloud module calls this public API without platform implementation dependencies. CLI syntax and profile configuration are maintained in the [Cell developer handbook](https://github.com/opncool/cell/blob/main/docs/development.md#官方云平台发布与管理).

## Scopes

| Scope | Grants |
| --- | --- |
| `*` | Full access within account (or bound space) |
| `space:read` / `space:write` | List/inspect spaces; create, suspend, resume spaces |
| `cell:read` / `cell:write` | List/inspect cells; pre-create, patch settings, soft-delete cells |
| `cell:deploy` | Upload `cell pack` releases and roll back versions |
| `secret:read` / `secret:write` | List env metadata; set/delete env vars and rotate space/cell secrets |
| `log:read` | Query tenant-isolated cell runtime logs |
| `audit:read` | List space audit events |
| `token:manage` | List, mint (non-escalating), and revoke API tokens |

## Pagination & Error Contract

- Resource list endpoints use `Pos` query parameters (`page_index`, `page_size` `1..=100`, comma-separated `order_by=<col>.<asc|desc>`) and return `Paged<T>` (`items`, `page_index`, `page_size`, `total_pages`, `total_items`).
- Time-series logs (`GET /spaces/{space}/cells/{cell}/logs`) use `start_time`, `end_time`, `request_id`, `limit` (`1..=500`), and `cursor`.
- Errors return `{ "name": "<MACHINE_CODE>", "message": "...", "data": ... }` with `x-request-id`.
- Write endpoints `POST /tokens`, `POST /spaces`, `POST /spaces/{space}/cells`, and `POST /spaces/{space}/cells/{cell}/releases` accept `Idempotency-Key`.

## Platform MCP (`POST /mcp`)

Stateless Streamable HTTP JSON-RPC 2.0 (`MCP-Protocol-Version: 2025-11-25` or `2026-07-28`):

Send `Content-Type: application/json` with the Bearer token. `initialize` negotiates `2025-11-25`; clients using `2026-07-28` use `server/discover` with that protocol version.

The service name is `cell`: `initialize` returns it in `result.serverInfo.name`, and `server/discover` returns it in `result._meta["io.modelcontextprotocol/serverInfo"].name`. Both identities report the API package version in `version`.

- Spaces: `space_list`, `space_create`
- Cells: `cell_list`, `cell_get`, `cell_create`, `cell_rollback`, `cell_update_settings`, `cell_delete`
- Env/Secrets: `env_list`, `env_set`, `env_delete`
- Logs: `cell_logs_query`
