---
name: cell
description: >-
  Build, test, package, and deploy Rust WebAssembly services with Cell. Use this skill to
  try cell.cool, call a Cell over HTTP or MCP, manage cloud resources, and work with
  configuration and persistent storage through the Rust SDK, WIT, or Cell API.
---

# Develop and deploy a Cell

A Cell exposes one service to applications over HTTP and to agents through MCP tools derived from OpenAPI. Each invocation is stateless. A Space holds shared configuration and persistent data.

## Get started

[Your first Cell](references/development.md#first-cell) is also [available online](https://cell.cool/skills/cell/references/development.md#first-cell). A local greeting service is a useful starting point for someone exploring Cell. For an existing project, use its actual inputs and expected results. When you cannot run commands, give reproducible steps and identify what remains unverified.

- **Check the SDK and CLI.** The [setup guide](references/development.md#first-setup) covers installation and [platform requirements](references/development.md#platforms). Pair this kit with the [v0.12.0 CLI](https://github.com/opncool/cell-sdk/releases/tag/v0.12.0). The kit's wrappers verify the download against `SHA256SUMS`. For a matching local executable, set `CELL_BIN` to its absolute path. You can [test the SDK and examples](references/development.md#examples) with Cargo alone.
- **Work locally.** Use `cell init` for a new project. For a local SDK build, [pass `--sdk-path`](references/development.md#standalone-project) to use the local checkout. Start `cell dev`, then run `cell invoke` from the same project. Look up tool names and arguments in OpenAPI or with `--mcp-list`. Compare [HTTP and MCP results](references/development.md#invoke-checks) for the same business input. You can develop, test, and run `cell pack` before signing in. Keep the tested artifact for deployment.
- **Call a running service.** Use the service URL provided for the task. Read `_cell/SKILL.md` and `_cell/openapi.json` or discover tools at `_cell/mcp`. A private service can publish its descriptions while requiring authorization for actual calls. Send credentials only to the intended service.

## Build and package

Keep the [OpenAPI description and calling skill](references/development.md#self-description) alongside the implementation. Describe real parameters, defaults, and responses. Treat all files under `_cell/` as public. `cell pack` includes the code, configuration, and service descriptions. Keep private data scoped to the request and secrets out of code, artifacts, public descriptions, responses, and logs.

- [Configuration](references/development.md#environment). Variables and Secrets arrive as strings in the isolated WASI environment. Managed keys need no duplicate declarations in `cell.json`. `cell_sdk::config::get(key, default)` falls back only for a missing key. `require(key)` reports a missing key. Both preserve empty strings. Parse typed values in the service and handle authorization or decryption failures separately. For local settings use `cell resource config apply` or `cell dev --env-file .env`. See [scope, overrides, deletion, and request snapshots](references/development.md#config-local-cloud-example).
- [HTTP forwarding](references/development.md#stream-response). For large P3 downloads, inspect the upstream response with `http::send_stream`, select the headers your callers need, and forward the body once. Check the [hosted HTTP limits](references/development.md#hosted-http-limits) for the Space Owner and review `clamped_overrides` after deployment. Set `limits.max_stream_bytes` explicitly for downloads larger than the buffered limit. Use `cell me --json` as the Owner to check shared usage. Verify completion and content with a real HTTP client, including the effect of a slow reader or interrupted transfer. Use `http::send` for buffered data you need to parse.
- [Storage](references/development.md#managed-resources). `cell dev` stores local data in `.cell/resources/`. `cell resource` connects to the local session by default. For cloud resources select `--cloud --space <SPACE>`. Spaces provide standard and capacity KV, named tables and collections, and files addressed by path. Use the [checkout example](references/development.md#resources-live) and the [SDK, WIT, and Cell API](references/development.md#resource-interfaces) from the matching release. The [design examples](references/development.md#resource-examples) use pseudocode. Distinguish missing values from null, check versions and transaction boundaries, and stream large files. Resolve ambiguous writes before retrying a non-idempotent operation.
- [Application Workspaces and Team Docs](references/development.md#application-workspaces). Use the verified Realm, Workspace and current role for each request. Keep invitations private and check the latest version before editing or transferring ownership. For [Workspace data](references/development.md#workspace-storage), set scope on the table or collection at creation. Use `resources::workspace()?` for tenant KV and Files. Check business permissions and test the same key in two teams.
- [Application identity and Folio](references/development.md#application-identity). For [private data](references/development.md#user-storage), create tables and collections with User scope and use `resources::user()?` for KV and Files. Test two accounts with `cell dev --realm <REALM> --user <A> --user <B>` and `cell invoke /note --user <A>`. The account works without a team and keeps its data when switching teams. Keep application sessions, management sessions, and private service credentials separate. When the outcome of a write is uncertain, retain the operation ID. Use `cell operation <UUID> --json` to look up platform operations for the same account.

## Deploy and verify

For [the first deployment](references/development.md#first-cloud), the user completes Google sign-in and authorizes the CLI in a browser. First sign-in creates a Cell account. On a headless host, use `cell login --no-browser` and have the user open the authorization link privately. If login expires, sign in again and reuse the verified package.

Check the account, role, and quotas with `cell me`, `cell space list`, and `cell space get`. Use an authorized Space and confirm any costs before upgrading. `cell deploy` activates a new version by default. Choose an unused name for a first deployment and check the current target and version before updating an existing service. [CLI profiles](references/development.md#login) use `CELL_API_URL` and `CELL_CONFIG`.

If the service needs secrets before deployment, create it first and pass secret values on standard input. Store receipts privately. A new Cell returns its `access_secret` only once. Check the active version, `missing_secrets`, and `public_url`. Exercise both HTTP and MCP at the deployed URL. Private calls use separate credentials, so `CELL_ACCESS_SECRET` and `cell invoke --url` still work after `cell logout`. Report the project path, URL, active version, observed results, and repeatable checks.

Use the platform MCP tools for resource management and diagnostics. Upload artifacts through the CLI or the deployment API. The [API reference](references/api-and-mcp.md) describes roles, pagination, and errors.
