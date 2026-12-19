# Team Docs

A small multi-tenant Cell with one shared text document per workspace. The
[handler](src/lib.rs) takes membership from the verified request. The
[client](client.mjs) binds each open document to its workspace. An edit in one
tab stays scoped to that team, even if another tab opens a different team.

## Deploy

From the toolkit root, replace `reader-demo` with your own test Space. Follow
[application sign-in](../../docs/development.md#application-identity) to connect a
Realm and register a login application. Deploy the public route so signed-in
app users can call it without a Cell access secret. The handler checks every
request for a signed-in workspace member.

```sh
cell pack --manifest-dir examples/team-docs --output team-docs.tar.gz
cell cell create --space reader-demo team-docs --auth public
cell deploy --space reader-demo --cell team-docs team-docs.tar.gz
```

## Share a team document

Use two different accounts in the same Realm. Here `owner` and `editor` each
represent a separate signed-in [client](../../crates/cell-sdk/js/README.md).
Run each user's steps in their own session. Share the one-time secret over a
private channel and keep it out of URLs, logs and analytics.

```js
import { teamDocs } from "./examples/team-docs/client.mjs"

const studio = await owner.workspaces.create({ name: "Northwind Studio" })
const store = await owner.workspaces.create({ name: "Fieldwork Supply" })
const id = studio.workspace_id
const invite = await owner.workspaces.invite(id, {
  role: "editor", expected_version: studio.version,
})

// On the recipient's device, preview and confirm before accepting.
const preview = await editor.workspaces.preview(invite.secret)
// Show preview.workspace_name and preview.role before asking the user to join.
const { workspace } = await editor.workspaces.accept(invite.secret)
const shared = teamDocs(editor, workspace.workspace_id)
await shared.save("December stock list")

// Back in the owner's session, switching teams selects different documents.
const first = teamDocs(owner, id)
const second = teamDocs(owner, store.workspace_id)
const draft = await first.read()  // { text: "December stock list" }
const empty = await second.read() // { text: null }
```

Select the recipient's account ID from `(await owner.workspaces.members(id)).items`.
To check a downgrade, change the editor to a viewer. Verify that their next save
fails with HTTP 403, then restore access and offer them ownership.

```js
const before = await owner.workspaces.get(id)
const changed = await owner.workspaces.changeRole(id, accountId, "viewer", {
  expected_version: before.version,
})
// The recipient can still read, but saving now returns HTTP 403.
await owner.workspaces.changeRole(id, accountId, "editor", {
  expected_version: changed.version,
})
const current = await owner.workspaces.get(id)
await owner.workspaces.transfer(id, accountId, { expected_version: current.version })

// After the recipient confirms the offer in their own session
const pending = await editor.workspaces.get(id)
await editor.workspaces.acceptTransfer(id, pending.transfer.id, {
  expected_version: pending.version,
})

// The former owner is now an editor and may leave.
const former = await owner.workspaces.get(id)
await owner.workspaces.leave(id, { expected_version: former.version })
await shared.read()  // still returns the shared draft
```

## Data and quotas

The [API](./_cell/openapi.json) uses Standard KV in
[Workspace scope](../../docs/development.md#workspace-storage). The service
selects the tenant from the verified request. Keys are identical across teams.

| Key | Use |
| --- | --- |
| `team-docs/document` | Shared text. A new team has no document. |
| `team-docs/plan` | App-managed plan. An absent key selects `starter`. |
| `team-docs/progress/{user_id}` | A member's reading position, private to this user and team. |

Only the trusted application operator should provision plans. For a test,
open **KV**, choose **Workspace** and select a team. Set its plan key to the JSON
string `"pro"`. Keep the other workspace on the default. Call `first.plan()`
and `second.plan()` while both teams are accessible. Starter allows 8,192
UTF-8 bytes and Pro allows 32,768. Longer writes fail with HTTP 413 and leave
the previous text intact. The plan is an application example and does not
change platform billing.

A member can read the document. Viewers can call `shared.saveProgress(7)`
and read their own `shared.progress()`. Pass zero to clear that position.
Owners and editors can replace the document. Concurrent
saves use the last successful write. Only the owner can clear the document
with `clear()`. Removing a user or transferring ownership leaves team content
intact. To clean up, first clear each test document as its current owner,
reset any saved positions, remove any provisioned plan key and then delete each test workspace. Workspace
deletion alone leaves application data in KV.

When upgrading a demo with keys under `team-docs/{realm_id}/{workspace_id}/`
in Space storage, pause edits and copy each team's `document` and `plan`
values into that team's Workspace keys. Compare the values and test isolation
before switching the deployment. The new handler never reads the old keys.

```js
const latest = await editor.workspaces.get(id) // now the owner
await editor.workspaces.delete(id, { confirm: true, expected_version: latest.version })
```

## Test

```sh
cargo test --locked --manifest-path examples/team-docs/Cargo.toml
node --test examples/team-docs/client.test.mjs
```

[verify.mjs](verify.mjs) also exercises two isolated teams, permissions, quota,
ownership transfer and cleanup against an existing local test deployment. It
reads a JSON object from a private stdin pipe. Supply loopback `api` and
`gateway` origins, the Space name in `space`, `cell` set to `team-docs`,
and temporary application session tokens in `owner` and `editor`. Optionally
supply `otherRealm` with its own `space` and `token` to verify cross-Realm
denial. Use isolated test accounts and never pass credentials on the command line.
