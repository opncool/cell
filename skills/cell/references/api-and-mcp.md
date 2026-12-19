# Cell management API and platform MCP

Base URL: `https://api.cell.cool` (or local override via `--api-url` / `CELL_API_URL`).
Authentication: browser account Cookie with Origin/CSRF for writes, or `Authorization: Bearer <CLI session credential>` obtained through `cell login`. CLI and Web use the same current account and Space role.
Correlation: every response includes `x-request-id`.

The user CLI is `cell`; its cloud module calls this public API without platform implementation dependencies. CLI syntax and profile configuration are maintained in the [Cell developer handbook](https://github.com/opncool/cell-sdk/blob/main/docs/development.md#cloud).

## Space roles and sessions

Owner manages members, invitations and whole-Space suspension/resumption. Editor manages resources and configuration. Viewer can inspect schemas, logs and configuration metadata. Business records, configuration values, file contents and download links require data access. Configuration lists for a Cell contain only its own entries. Check the Space list separately for inherited keys. All roles manage their own account, browser sessions and CLI sessions. Only an Owner manages Space deletion. The server checks current membership for direct HTTP and MCP calls as well as CLI/Web operations; no permission-scope selector or manually created API Token is needed.

`POST /auth/cli/requests` starts browser approval, followed by a proof-bound one-time `/auth/cli/exchange`. Ordinary automation uses the independently revocable account session saved by the CLI. Never put credentials, invitation links, secret values or session files in logs, repositories or artifacts.

List personal sessions with `GET /auth/sessions` and revoke one with `DELETE /auth/sessions/{id}`. Use `POST /auth/sessions/revoke` with `{"confirm":true,"application_id":"<UUID>"}` for one sign-in application or `{"confirm":true,"all":true}` for all devices. The current session can be affected. The CLI commands `cell sessions list` and `cell sessions revoke <SESSION_ID>` target CLI sessions.

Space collaboration uses stable IDs: list/create `/spaces`, inspect `/spaces/{space_id}`, members `/spaces/{space_id}/members`, leave `/spaces/{space_id}/leave`, active invitations `/spaces/{space_id}/invites`. Owner creates single-person bearer links (default 24 hours) with adjustable expiry and revocation. Preview does not consume a link; successful first membership creation does. Cell-specific hosting state is `/spaces/{space_id}/hosting`.

### Pending operations

Use the original account or scoped token with `GET /identity-operations/{operation_id}` or `cell operation <UUID> --json` after an uncertain management write. Check `phase` before taking further action. An HTTP 202, `pending`, `accepted` or `OPERATION_PENDING` indicates that a receipt is outstanding. After logout, use another active personal session to check revocation. The logout response must confirm both `status=confirmed` and `revoked=true` for the CLI to report remote revocation.

Save one-time credentials at issuance. Replaying the same `POST /tokens` idempotency key after issuance returns 409 `TOKEN_ALREADY_ISSUED`. If the secret was lost, revoke the token before requesting a replacement. A replay of Cell creation also omits the original secret.

### Manage scoped application data

Use the [data scope guide](development.md#user-storage) for SDK handles and local development. An authorized Space data operator can POST to `/spaces/{space_id}/resources/v2/users/list` or `/spaces/{space_id}/resources/v2/workspaces/list` with optional `realm_id`, `query`, `page_index`, `page_size` and a matching `user_id` or `workspace_id`. Each directory returns a page of active targets with the Realm ID, target ID, name and status.

Under the same `/spaces/{space_id}/resources/v2` prefix, use `/users/{realm_id}/{user_id}/{resource}/{action}` for a single account or `/workspaces/{realm_id}/{workspace_id}/{resource}/{action}` for a team. Scoped operations check current authorization and target availability, and record an audit event. Shared data and schema operations use `/{resource}/{action}`. Manage application identity separately. A Realm grant alone gives no access to business records.

### Space deletion and account closure

Use a personal session for these HTTP operations. Web writes include the current CSRF token. Identify each Space by its stable UUID. A Space deletion affects all members’ work there. Closing an account has separate confirmation and scope.

Read `GET /spaces/{space_id}` for `lifecycle` (`active`, `recovery` or `cleaning`), `deletion_id`, `deletion_requested_at`, `deletion_due_at`, `deletion_action` and `cleanup_error`. The timestamps are RFC 3339. An outstanding action (`stop`, `restore`, `purge`) identifies an operation awaiting confirmation. Refresh the original Space after an uncertain response. A stale deletion ID yields 409 `SPACE_DELETION_CONFLICT`.

| POST endpoint | JSON body | Result |
| --- | --- | --- |
| `/spaces/{space_id}/deletion` | `{"confirm":true}` | The first request starts a 168-hour recovery period. Repeating it preserves the deadline. |
| `/spaces/{space_id}/deletion/restore` | `{"deletion_id":"<current UUID>"}` | Restore the original Space and previous hosting state before the deadline. |
| `/spaces/{space_id}/deletion/purge` | `{"deletion_id":"<current UUID>","confirm":true}` | End recovery immediately. The response indicates cleaning. Ownership and name stay reserved until all cleanup is confirmed. |
| `/auth/account/close` | `{"account_id":"<current account UUID>","confirm":true}` | A successful `{"ok":true}` ends all sessions immediately. Personal profile and sign-in identities are removed. Contributions to others’ Spaces remain. |

The three Space operations return the updated Space. Recovery and early permanent deletion require a confirmed stop. Expiry enters cleaning even if the worker is delayed. After a restore, any new deletion uses a new ID. The same name may later designate a different Space.

Check `GET /auth/owned` before closing an account. Resolve every entry in `spaces` and `realms`. Transfer or delete application Realms in Account preferences. Contact the platform administrator if `realms` contains `platform_realm_id`. Owned Realms yield 409 `OWNERSHIP_BLOCKED`.

Account closure requires verification in the last ten minutes. On `REAUTHENTICATION_REQUIRED`, verify again in the browser and authorize a fresh CLI login if using the CLI. A 409 `ACCOUNT_OWNS_SPACES` returns `data.spaces` with blocking Spaces, including those awaiting cleanup. A rejected request is never queued. After all owned Spaces are gone, the account stays active until a separate confirmed request. Membership in others’ Spaces does not block closure. The former account deletion and cancellation operations are retired.

## Pagination & Error Contract

- Resource list endpoints use `Pos` query parameters (`page_index`, `page_size` `1..=100`, comma-separated `order_by=<col>.<asc|desc>`) and return `Paged<T>` (`items`, `page_index`, `page_size`, `total_pages`, `total_items`).
- Time-series logs (`GET /spaces/{space}/cells/{cell}/logs`) require `log:read` and Space access. Filter by RFC 3339 `start_time` and `end_time`, exact `request_id`, `kind` (`runtime` or `business`), positive `version_seq`, and `errors_only=true` (HTTP 4xx/5xx, platform errors and stderr). Use `limit` (1–500) and pass `next_cursor` as `cursor` with unchanged filters.
- Use the response's `x-request-id` to correlate runtime events with Wasm stdout and stderr. Each stream produces at most one business event per invocation. Output beyond 2048 bytes per stream, invalid UTF-8 and recognized secrets are replaced with a notice. Keep private data out of logs. Space viewers can read business messages. A missing version means the serving manifest predates version tracking.
- Configuration PUT/DELETE and Cell settings PATCH use `expected_version` from the current metadata. Use 0 to create a new configuration key. Stale writes return 409 `RESOURCE_MODIFIED` without replacing the current value; refresh and decide before retrying. MCP `env_set`, `env_delete` and `cell_update_settings` use the same revision field.
- Empty log results differ from 503 `LOGS_UNAVAILABLE`. Stable Space and Cell IDs isolate logs across name reuse.
- Deployment receipts check declared names against the Space and target Cell configuration at publication. Cell details recheck the active release. If the check is unavailable, the API returns 503 `CONFIG_CHECK_UNAVAILABLE` before allocating a new release. See [deployment and configuration](development.md#cloud) for `missing_secrets`.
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
