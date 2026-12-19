# Cell identity for JavaScript

Copy [identity.mjs](identity.mjs) with its [TypeScript declarations](identity.d.mts).
The module has no external dependencies. See [application sign-in](../../../docs/development.md#application-identity)
for Realm binding, provider registration and the full callback flow.

## Choose a client

In a Mini Program, keep one `miniProgram(config, wx)` instance across pages and
call `await client.login()` before accessing account data. In a browser, mount
`webHandler(config)` on a same-origin HTTPS POST endpoint and call it from the
page with `webClient("/api/identity")`. The handler validates the origin and
keeps the session in HttpOnly cookies. Forward every Set-Cookie header.

```js
import { webClient } from "./identity.mjs"
const client = webClient("/api/identity")

// On sign-in, navigate to the URL returned by client.auth("start").
// In the callback, send client.auth("complete", { code, state }) once.
const { account } = await client.auth("account")
const { items } = await client.workspaces.list({ order_by: ["name.asc"] })
```

Both clients expose `auth("workspace", command)` and `request(cell, path, options)`.
If your application already has a trusted transport, pass its authenticated
`(action, data) => Promise<result>` function to `workspaceClient(auth)`. It must
reject failed and pending operations. Use a separate client per signed-in user.

## Workspace methods

An application user can belong to several teams. Each team has one owner. Members
can view the roster. The owner manages invitations and roles. Your Cell decides
which business records a member can access. Always pass the selected
`workspace_id` to each business call, as shown in [Team Docs](../../../examples/team-docs/README.md).

| Method on `client.workspaces` | Behavior |
| --- | --- |
| `create({ name, description? })` | Return the new workspace with the caller as owner. |
| `list(pos?)`, `get(id)` | Read the caller's workspaces or one membership. |
| `update(id, { name, description, expected_version })` | Replace the profile. Pass the existing description to keep it, or null to clear it. |
| `members(id, pos?)` | Read account IDs, roles and join dates. |
| `invite(id, { role, expected_version, expires_in_secs? })` | Issue a single-use invitation to an editor or viewer. The default is one day, with a maximum of seven days. |
| `inviteHistory(id, pos?)` | Read pending, used, expired and revoked invitations. Only creation returns the secret. |
| `preview(secret)`, `accept(secret)` | Show `workspace_name` and role before accepting. Acceptance returns `workspace` and `joined`. |
| `revokeInvite(id, inviteId, { expected_version })` | Revoke an outstanding invitation. |
| `changeRole(id, accountId, role, { expected_version })`, `remove(id, accountId, { expected_version })` | Set a member's role or remove them. |
| `transfer(id, accountId, { expected_version })` | Offer ownership to an existing member. Read the returned `transfer.id`. |
| `acceptTransfer(id, offerId, { expected_version })`, `cancelTransfer(id, offerId, { expected_version })` | The recipient may accept within 24 hours. The current owner may cancel. |
| `leave(id, { expected_version })`, `delete(id, { confirm: true, expected_version })` | A member may leave. Only the owner may delete the workspace. Business data retention is defined by your app. |

`pos` accepts `page_index` (zero-based), `page_size` (1–100, default 20) and an
ordered array of sort keys in `order_by`. Results include `items`, `page_index`,
`page_size`, `total_items` and `total_pages`. See the declarations for sort keys.

## Confirm writes and handle conflicts

- For every change to an existing workspace except accepting an invitation,
  pass the `version` returned by `get(id)` as `expected_version`. Invitation,
  membership, profile and ownership changes advance the same version. On a
  conflict, reload the workspace and ask the user to review their change.
- Writes generate a fresh `operation_id` and return it with the result. Creation
  also generates `workspace_id`. You can supply these UUIDs in the method's
  options. For `accept`, pass `{ operation_id }` as the second argument.
  If Web Crypto is unavailable in a Mini Program, inject a secure
  `randomUUID` function in its config or provide IDs yourself.
- After a timeout, preserve `error.operationId` and `error.workspaceId` and
  check the result before retrying the same operation. Use the same IDs and
  payload. Avoid retrying invitations blindly. A lost secret cannot be redisplayed.
  Review outstanding invitations and revoke the unused one before replacing it.
- On `OWNERSHIP_BLOCKED` during account closure, show `error.workspaces` so
  the user can transfer ownership. Each row has `workspace_id`, `name`, `status`
  and `version`.
  Membership changes do not grant Cell Space administration rights.
