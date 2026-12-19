<!-- Generated from docs/development.md by scripts/dev/sync-developer-docs.py. Edit the source handbook. -->

# Cell developer handbook

A Cell is a service you can deploy on its own. Write an HTTP handler in Rust and compile it to WebAssembly. Your app can call it over HTTP, and AI agents can use the same handler through MCP tools built from your OpenAPI description. Handlers are stateless. To keep data between requests, use [key-value storage, tables, documents, or files](#managed-resources).

This handbook covers the [Cell development kit](https://github.com/opncool/cell-sdk) `v0.12.0`. You can [test the SDK from source](#examples) with Rust and Cargo alone. Running a service locally, packaging it, and deploying it require the Cell CLI.

<a id="first-cell"></a>

## Build your first Cell

Start with an empty directory and build a greeting service that both apps and agents can call. `cell dev` runs the service and handles local authentication. You can develop, test, and package the service without an account. Follow the steps yourself or give this section to a coding agent with terminal access. If you already have an artifact, skip to [deployment](#first-cloud).

<a id="first-setup"></a>

### Set up your tools

**Fresh Ubuntu 24.04 x64 install, including Ubuntu on WSL2.** Run the commands in Bash, checking that each one succeeds before continuing. In a container running as root, use the commands as written. Otherwise, prefix both `apt-get` commands with `sudo` and run the rest as your regular user. You'll use `jq` later to read deployment receipts.

```sh
apt-get update
apt-get install -y --no-install-recommends ca-certificates curl git build-essential jq
```

If you don't have Rust yet, install rustup. Once you're in the project directory, rustup will read the project's toolchain file and download the required Rust version and Wasm target.

```sh
curl -fsSL https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain none --no-modify-path
export PATH="$HOME/.cargo/bin:$PATH"
```

**Match the CLI to the SDK.** This guide covers [v0.12.0](https://github.com/opncool/cell-sdk/releases/tag/v0.12.0). The release includes archives for Apple Silicon, Linux x64 and Windows x64, plus `SHA256SUMS`. If you already have a matching executable on `PATH`, skip the installer. You can also [test the SDK and examples from source](#examples) or [initialize a project from a local checkout](#standalone-project).

**Install a published CLI.** On Apple Silicon, x64 Linux, or WSL2 x64, start here once you have [Git, system build tools, and rustup](#platforms). The commands below select the latest release for a new project. For an existing project, use the version matching its SDK.

```sh
curl -fsSL https://cell.cool/install.sh | sh -s -- --version latest
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH"
```

Repeat the `export PATH` line in each new terminal. Adjust the paths if the installer reports a different location.

**Native Windows x64.** Install [MSVC and rustup](#platforms). To install a published CLI, run these commands in PowerShell. Reopen your terminal if prompted.

```powershell
$env:CELL_VERSION = 'latest'
irm https://cell.cool/install.ps1 | iex
```

### Run, call, and package the service locally

For a published SDK, run these commands in a writable directory. For a source checkout, use [`--sdk-path`](#standalone-project) with `cell init`. The command creates `my-cell` with a matching SDK dependency, a pinned toolchain, a Rust handler, an OpenAPI description, and a skill for callers.

```sh
cell --version
cell init my-cell
cd my-cell
rustc --version
cargo --version
rustup target list --installed
```

Check that Rust and Cargo match `rust-toolchain.toml` and that `wasm32-wasip2` appears in the installed targets. The first build downloads dependencies from GitHub and the Cargo registry. Run the unit tests, then start the service if they pass.

```sh
cargo test
cell dev
```

Leave `cell dev` running. Once it prints the local URL, open a second terminal, [set your PATH](#first-setup), and enter the same `my-cell` directory. `cell invoke` finds the running session automatically.

```sh
cell invoke /hello -q name=Cell --expect-status 200 --json
cell invoke --mcp-list
cell invoke --mcp hello --args '{"query":{"name":"Cell"}}' --expect-status 200 --json
```

The first command sends `GET /hello?name=Cell`. The second lists the MCP tools. Look for `hello`, named after its `operationId` in `_cell/openapi.json`. The third command calls that tool with the same input.

Check that both calls return `business_status` 200. In the HTTP response, look at `body`. In the MCP response, look at `mcp.result.structuredContent.body`. Both should contain `"greeting":"hello"` and `"name":"Cell"`. If your shell changes the JSON quoting, save the argument object as UTF-8 and pass `--args '@args.json'`.

Try changing the greeting in `src/lib.rs`. Once `cell dev` reloads, call the service again to see your change. Stop it with Ctrl-C in the first terminal, then package the project and keep the resulting archive.

```sh
cell pack --output my-cell.tar.gz
```

You now have a working local Cell. Next, [deploy the greeting service](#first-cloud), [try local storage](#resources-live), or [add user sign-in](#application-identity).

#### Add your own endpoint

When you change `src/lib.rs` and its tests, update the [OpenAPI description and skill](#self-description) as well. Run both HTTP and MCP calls with representative inputs before packaging. For a JSON POST, send the object directly over HTTP and wrap it in `body` for MCP. These commands use the [kit's `examples/hello` project](#examples), which includes an `/echo` endpoint.

| Interface | Run after starting `cell dev` in `examples/hello` |
| --- | --- |
| HTTP | `cell invoke /echo --body-json '{"message":"hello"}' --expect-status 200 --json` |
| MCP | `cell invoke --mcp hello_echo_post --args '{"body":{"message":"hello"}}' --expect-status 200 --json` |

MCP can reject arguments that violate the tool's `inputSchema` before your handler runs. In that case, the outer `status` may be 200 while `mcp.result.isError` is `true` and `business_status` is `null`. Use `--expect-status 400` only when the handler itself returns 400. See [status checks](#invoke-checks).

<a id="first-cloud"></a>

### Deploy to Cell Cloud (optional)

**Sign in and authorize the CLI.** Once you're ready to deploy, open the [Cell sign-in page](https://cell.cool/app/login) and sign in with Google. The first sign-in creates your account. An empty list of Spaces in the console is normal for a new account. If you're using a coding agent, approve the deployment first and complete sign-in yourself. Enter passwords and verification codes only in the browser.

In a private terminal, return to the directory containing `my-cell.tar.gz`. Run these commands separately in Windows PowerShell 5.1. In a container or remote terminal without a browser, use `cell login --no-browser` in place of `cell login`. Leave the command running, open the authorization page in the browser where you signed in, check the account and CLI details, then approve access.

```sh
cell login && cell me && cell space list
```

`cell login` tries to open your browser and prints a one-time link to stderr. To open the link manually, paste it directly into your browser's address bar. If the link expires or the command times out, run `cell login` again and use the new link. Your package is still valid. Keep authorization links and receipts out of chat, shell history, and logs.

**Choose a Space.** Review your plan, quotas, and available Spaces. Pick one where you're an Owner or Editor, or create one within your quota. New Space names must be globally unique. Use lowercase letters and digits, with optional hyphens between them. Get approval before making a purchase or upgrading a plan.

The next commands use a POSIX shell and `jq`. Create a private directory outside the project, note its path for future tests, then enter the Space name in the same terminal. In PowerShell, use `$SPACE = Read-Host 'Space name'`, set `$RECEIPTS` to a new private directory, and parse receipts with `ConvertFrom-Json`.

```sh
set +x
jq --version
RECEIPTS=$(mktemp -d "$HOME/.cell-first.XXXXXXXX") && printf '%s\n' "$RECEIPTS"
printf 'Space name: '
read -r SPACE
```

Check that `jq` works and that the private directory exists. Run the next command only when creating a Space. `set -C` protects existing receipts from being overwritten. If the name is taken, choose another and use a new receipt filename for the next attempt.

```sh
(
  umask 077
  set -C
  cell space create "${SPACE:?}" --json > "${RECEIPTS:?}/creation.json"
)
```

**Check the target and deploy.** Inspect the Space usage and the target Cell. If you switch terminals, restore `PATH`, `SPACE`, and `RECEIPTS`, return to the artifact directory, and check the current state before continuing.

```sh
cell space get "${SPACE:?}"
cell cell get --space "${SPACE:?}" my-cell --json
```

For a first deployment, check that your Space has room for another Cell and that the second command returns `CELL_NOT_FOUND`. If `my-cell` already exists, `deploy` will change its active version. Choose an unused name and update the commands below. Resolve permission or network errors before proceeding. If several people could claim the same name, [create the Cell first](#deploy) to reserve it.

```sh
(
  umask 077
  set -eC
  cell deploy --space "${SPACE:?}" --cell my-cell my-cell.tar.gz --json > "${RECEIPTS:?}/deploy.json"
  jq '{version: .release.version_seq, activated, public_url, mcp_url, missing_secrets}' "$RECEIPTS/deploy.json"
  cell cell get --space "$SPACE" my-cell --json | jq -e '.cell | {active_version_seq, auth_mode, public_url}'
)
```

Check that `activated` is `true`, `missing_secrets` is empty, and the active version and base URL match the receipt. The `auth_mode` should be `private`. Confirm that `public_url` points to the intended Space and Cell before sending credentials. This first deployment creates the Cell and returns `access_secret` only once. Keep this receipt and save future deployments to separate files.

**Test private access.** By default, anyone can discover the tools on a private Cell. Calling its handlers over HTTP or MCP without credentials should return a platform 401. The following commands check the anonymous HTTP status and then use the access secret from your first deployment receipt. The subshell clears the temporary environment variable when it exits.

```sh
(
  set +x
  set -eu
  BASE=$(jq -er .public_url "${RECEIPTS:?}/deploy.json")
  curl -q -sS -o /dev/null -w 'Anonymous HTTP %{http_code}\n' "${BASE%/}/hello?name=Cell"
  CELL_ACCESS_SECRET=$(jq -er .access_secret "$RECEIPTS/deploy.json")
  export CELL_ACCESS_SECRET
  cell invoke --url "$BASE" /hello -q name=Cell --expect-status 200 --json
  cell invoke --url "$BASE" --mcp hello --args '{"query":{"name":"Cell"}}' --expect-status 200 --json
)
```

In PowerShell, run `$receipt = Get-Content -Raw "$RECEIPTS/deploy.json" | ConvertFrom-Json`, `$BASE = $receipt.public_url`, and `$env:CELL_ACCESS_SECRET = $receipt.access_secret`. Run the same two `cell invoke` commands, then clear the secret with `Remove-Item Env:CELL_ACCESS_SECRET`.

Both authenticated calls should return the same greeting and name you saw locally. `cell logout` revokes the current CLI management session. Calls to the service use the separate `X-Cell-Access-Secret` header, so you can repeat the private calls after signing out. In a new terminal, restore `PATH` and set `RECEIPTS` to the private directory you saved. If an authenticated call still returns 401, check the target URL and that Cell's access secret. See [troubleshooting](#troubleshooting) for other errors.

### Install the development skill for a coding agent

Run `npx skills add https://cell.cool`. The installer reads the [discovery index](https://cell.cool/.well-known/agent-skills/index.json) and fetches an archive with `SKILL.md` at its root. For manual installation or upload to Claude, use the [downloadable package](https://cell.cool/downloads/cell-skill.zip), which includes `cell/SKILL.md`. For a local installation, extract the entire package into your agent's skills directory to preserve relative paths such as `cell/references/`.

<a id="platforms"></a>

## Supported platforms and tools

Developers and coding agents use the same projects, SDK, and tests. Check your OS, CPU architecture, and installed tools before choosing a setup path. Verify the setup with a build and a real HTTP call.
If a step requires manual installation, a restart, or approval, explain why and how to check that it worked.

| Platform | CLI wrapper and release target | Host build tools |
| --- | --- | --- |
| macOS on Apple Silicon | `bin/cell`, `darwin-aarch64` | [Xcode Command Line Tools](https://developer.apple.com/xcode/resources/) |
| Linux x64 | `bin/cell`, `linux-x86_64` | Your distribution's C/C++ compiler and linker |
| Native Windows x64 | `bin/cell.ps1`, `windows-x86_64` | Rust MSVC toolchain, [Microsoft C++ Build Tools](https://learn.microsoft.com/windows/dev-environment/rust/setup) with the Desktop development with C++ workload and Windows SDK |
| Windows with WSL2 x64 | `bin/cell` inside WSL2, `linux-x86_64` | Linux Rust toolchain and your distribution's build tools |

Choose a binary for your architecture. Check the release notes for platform test coverage and `SHA256SUMS` for the exact list of available archives.

### Prerequisites

- [Git](https://git-scm.com/downloads) fetches the kit and the SDK dependency. On Linux, install build tools and shell utilities through your distribution's package manager.
- [rustup, Rust, and Cargo](https://www.rust-lang.org/tools/install) use `rust-toolchain.toml` to select Rust `1.99.0` and `wasm32-wasip2`. Host-side macros and tests need the build tools listed above.
- On macOS, Linux, and WSL2, the wrapper uses a POSIX shell, `curl`, `tar`, and either `shasum` or `sha256sum`. Install Make for `make setup`.
- On native Windows, use Windows PowerShell 5.1 or PowerShell 7 with the system .NET libraries. Make and Bash are optional. Use `curl.exe` for HTTP requests in the terminal.
- The initial downloads require access to GitHub and GitHub Releases, Rust distribution servers, and the Cargo registry. To work offline, have the matching CLI, toolchain, and dependencies cached locally.

Python is only needed to maintain and verify the kit's documentation. You can run `cell init`, `dev`, `invoke`, and `pack` without it. Pass upstream API credentials through [environment variables and secrets](#environment) and [read them by key](#config-by-key) in the handler.

### Native Windows with PowerShell

Install the [Windows MSVC toolchain for Rust](https://www.rust-lang.org/tools/install) and the C++ tools and Windows SDK listed above. With a published Windows archive listed in `SHA256SUMS` or a matching `$env:CELL_BIN`, run these commands from the kit's root directory.

```powershell
rustup component add rustfmt clippy
rustup target add wasm32-wasip2
.\bin\cell.ps1 --ensure
.\bin\cell.ps1 dev --manifest-dir examples/hello
```

The PowerShell wrapper verifies the ZIP's SHA-256 digest, executable identity, and version. It caches the executable and license notices by digest and preserves command arguments, output, and exit codes.
Both wrappers accept `CELL_BIN`, `CELL_VERSION`, `CELL_CACHE_DIR`, and `CELL_DOWNLOAD_BASE_URL`.
To use an existing `cell.exe`, set `$env:CELL_BIN` to its path and check that its version matches. If no matching artifact exists, the wrapper reports an error.

If the current PowerShell execution policy blocks the wrapper, review the script first. Where permitted, you can set a policy for this process only.

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\bin\cell.ps1 dev --manifest-dir examples/hello
```

This leaves machine and user policies unchanged. Follow your organization's rules for any enforced policies.
In PowerShell, set environment variables with `$env:NAME = 'value'` and use `& 'path'` for executable paths that contain spaces.

### Windows WSL2

Install a Linux distribution using [Microsoft's WSL instructions](https://learn.microsoft.com/windows/wsl/install).
From PowerShell, check for version 2 with `wsl --list --verbose`, then run `wsl` to start a Linux shell.
Install the Linux Rust toolchain inside WSL2 and clone the kit under your Linux home directory using the [example commands](#examples).
Keep the project files, Cargo dependencies, build tools, and CLI in the same environment. Run Linux programs inside WSL2 and Windows programs in native PowerShell.
Once `cell dev` starts in WSL2, try `http://localhost:<port>` from Windows using the port printed by the CLI. Check forwarding on your system and verify that a protected endpoint returns `401` without credentials.

### Verify the setup

Build `hello`, call the local URL printed by the CLI, then edit the handler and check that the response changes.
Check that you can diagnose a configuration error and resume after fixing it. Run `pack` and verify that the archive contains matching code, project settings, and `_cell/` files. Stop the session with Ctrl-C and check that its temporary files are gone.
Record which steps you verified on each platform.

<a id="examples"></a>

## Run the examples

With [Git, rustup and build tools](#platforms), clone the repository and run the SDK and `hello` tests. The example depends on `crates/cell-sdk` in your checkout. These tests work before any CLI or Git tag is published.

```sh
git clone https://github.com/opncool/cell-sdk.git
cd cell-sdk
cargo test -p cell-sdk
cargo test --manifest-path examples/hello/Cargo.toml
```

The next steps run the service with the CLI. The wrappers require a [published archive](https://github.com/opncool/cell-sdk/releases) listed in `SHA256SUMS` for your platform or `CELL_BIN` set to the absolute path of a local executable matching `VERSION`. On macOS, Linux, or WSL2, run these commands from the kit's root directory.

```sh
make setup
./bin/cell dev --manifest-dir examples/hello
```

The CLI builds the example, starts it on an available loopback port, and prints the URL and a ready-to-run curl command. The default Space is `local`. The Cell name comes from project settings or the Cargo package name.

`hello` requires authentication by default. Copy the printed `curl --config '…/curl.conf' 'http://…/local/hello/'` command. To try other routes, change the URL's path to `/local/hello/hello` or `/local/hello/echo`. The CLI writes the local test secret to a private curl config so it stays out of the terminal. Requests without credentials return `401`.

The CLI watches source files, Cargo settings, `cell.json`, `.env`, and the `_cell/` directory. It reloads the handler and its descriptions together. If a rebuild fails, it keeps serving the last working version and its descriptions until you fix the error. A configuration or build error on first startup stops the command. Press Ctrl-C to stop the session and clean up its temporary files.

For automation, read events from `cell dev --json` one line at a time and wait for `ready` before calling the service. You can also [wait for the local session and assert the handler's status](#invoke-checks) in one command.

The kit's `examples/hello` and the project generated by `cell init` have different interfaces. In `examples/hello`, `GET /hello` maps to `hello_message` and returns `"message":"hello from cell"`. Check each project's OpenAPI file or run `cell invoke --mcp-list` for the actual tool names.

| Project | What to try | Requests |
| --- | --- | --- |
| `examples/hello` | Async routes, request context, and non-sensitive environment settings | `/hello`, `/echo`, `/status/418` |
| `examples/fanout` | Concurrent outbound HTTP and [streaming downloads](#stream-response) | `POST /fanout` with `{"urls":["https://example.com"]}` or `GET /download?url=...` |
| `examples/checkout` | [Configuration, KV, inventory, and order transactions](#resources-live) | `POST /views`, `POST /inventory`, `POST /stream` |
| `examples/folio` | [Private bookshelves](#user-storage) and [hosted sign-in](#application-identity) | `/shelf`, `/note`, `/progress`, `/family` |
| `examples/city-guide` | Combining public API results and handling upstream failures | `/search?city=Tokyo&sort=distance_asc&limit=5` |

Change `--manifest-dir` to switch projects. The city guide uses public APIs and needs no API key by default. Response time and availability depend on your connection and the upstream services.

<a id="standalone-project"></a>

## Create a standalone project

Run `cell init` from any writable directory. It generates `Cargo.toml`, `rust-toolchain.toml`, `cell.json`, `src/lib.rs` with unit tests, `_cell/openapi.json`, `_cell/SKILL.md`, and `.gitignore`. It runs without a model and protects conflicting files by default.

```sh
export CELL_REPO="/path/to/cell-sdk"
"$CELL_REPO/bin/cell" init my-cell --sdk-path "$CELL_REPO/crates/cell-sdk"
cd my-cell
cargo test
"$CELL_REPO/bin/cell" dev
```

The `--sdk-path` option points Cargo at the checked-out SDK. Once a matching Git tag is published, omit this option to use the tagged dependency. If you already have a matching `cell` on your `PATH`, you can use it directly.

The wrapper reads `VERSION` and `SHA256SUMS` to download and verify the archive for your platform, including licenses and third-party notices. Set `CELL_BIN` to use an existing executable of the same version, or `CELL_CACHE_DIR` to choose a cache directory. If downloading or verification fails, the wrapper stops before running the program.

In PowerShell, start in the kit's root directory.

```powershell
$env:CELL_REPO = (Get-Location).Path
$Cell = Join-Path $env:CELL_REPO 'bin/cell.ps1'
& $Cell init ..\my-cell --sdk-path (Join-Path $env:CELL_REPO 'crates/cell-sdk')
Set-Location ..\my-cell
cargo test
& $Cell dev
```

To create or adjust a project manually, use this `Cargo.toml` for a project next to the cloned `cell-sdk` directory. Adjust the relative path if your checkout is elsewhere.

```toml
[package]
name = "my-cell"
version = "0.1.0"
edition = "2024"

[lib]
crate-type = ["cdylib"]

[dependencies]
cell-sdk = { path = "../cell-sdk/crates/cell-sdk" }
serde = { version = "1", features = ["derive"] }
serde_json = "1"

[dev-dependencies]
futures = "0.3"

[profile.release]
opt-level = "z"
lto = true
codegen-units = 1
panic = "abort"
strip = true
```

Add `rust-toolchain.toml` to your project.

```toml
[toolchain]
channel = "1.99.0"
targets = ["wasm32-wasip2"]
```

Implement your handler in `src/lib.rs`.

```rust
use cell_sdk::{Request, Response};

async fn handle(req: Request) -> Response {
    match req.path() {
        "/" | "/hello" => {
            let greeting = std::env::var("GREETING")
                .unwrap_or_else(|_| "hello".to_owned());
            Response::json(200, &serde_json::json!({ "greeting": greeting }))
        }
        _ => Response::json(404, &serde_json::json!({ "error": "not found" })),
    }
}

cell_sdk::export!(handle);
```

Create `cell.json` next to `Cargo.toml`.

```json
{
  "env": {
    "GREETING": "hello"
  }
}
```

Start the local development session.

```sh
"$CELL_REPO/bin/cell" dev
```

The CLI handles compilation and local authentication. In another terminal, set `CELL_REPO` and run `"$CELL_REPO/bin/cell" invoke /hello` from the project directory, or use the printed curl command. You should see the configured greeting.

You can debug the handler before writing its descriptions. Before shipping, have your coding agent prepare and check the OpenAPI file and skill as described below. Commit them with your source code.

<a id="self-description"></a>

## Describe a Cell for callers

Each Cell ships its own interface description. Your code stays in an ordinary HTTP handler. The runtime handles discovery and MCP, so you don't need a routing DSL or a separate MCP service. Have your coding agent maintain these files alongside the handler.

```text
_cell/
  openapi.json
  SKILL.md
  references/                   # Optional supporting files
  scripts/                      # Optional scripts
```

Commit and ship the entire `_cell/` directory. It is the only source for the Cell's descriptions. Builds, packaging, and the runtime ignore the older `api/` and `skills/<skill-name>/` layouts for this purpose. Treat everything under `_cell/` as public and keep secrets out of it.

The skill entry point is `_cell/SKILL.md`. Its Markdown front matter must include `name` and `description`. The `name` identifies the skill independently of the directory name. Show callers what the service does, how to prepare inputs, how to call it, and how to interpret results. Use safe example data. The kit's separate `skills/cell/` skill helps developers build and deploy Cells.

The runtime creates a deterministic ZIP from `_cell/` and keeps relative paths and script execute permissions intact. The discovery index lists the skill name, description, relative archive URL, and SHA-256 digest. Install the skill with `npx skills add <cell-base>` or `npx skills add <cell-base>/_cell/skill.zip`.

### URLs and access

Append these paths to the Cell's base URL, including its `/{space}/{cell}` prefix where applicable.

| Path | Contents |
| --- | --- |
| `/_cell/SKILL.md` | The caller skill from `_cell/SKILL.md` |
| `/_cell/openapi.json` | The API description from `_cell/openapi.json` |
| `/_cell/skill.zip` | Generated archive with `SKILL.md`, `openapi.json`, and supporting files at its root |
| `/_cell/mcp` | MCP Streamable HTTP endpoint provided by the runtime |
| `/_cell/<relative-path>` | Any other public file under `_cell/`, such as `_cell/references/usage.md` |
| `/.well-known/agent-skills/index.json` | Generated Agent Skills Discovery v0.2.0 index with a link to `../../_cell/skill.zip` and its SHA-256 digest |

Use relative links within the skill so they work both online and in the extracted archive. Callers supply the target base URL. Keep ports, deployment domains, and URLs for other environments out of the description.

`SKILL.md` and `openapi.json` must each pass format checks. Leave `_cell/mcp` and `_cell/skill.zip` to the runtime. Static files with those names are invalid. The platform reserves `/_cell` and `/.well-known/agent-skills` and all paths beneath them. Unknown paths and unsupported methods in these subtrees never reach the handler. Other `/.well-known/` paths remain available to your application.

By default, descriptions, skill downloads, discovery, MCP initialization, and tool listings are public even on private Cells. These requests run without a Wasm instance or application secrets.

Every `tools/call` uses the same identity scope, authentication, resource limits, and execution rules as the corresponding HTTP request. Public Cells accept anonymous calls. For a private Cell, supply `X-Cell-Access-Secret` in the MCP HTTP request headers on every call. Keep credentials out of tool arguments, descriptions, and examples.

To hide the descriptions and disable MCP access, set `self_description.hidden` in `cell.json`.

```json
{
  "self_description": {
    "hidden": true
  }
}
```

The default is `false`. When set to `true`, all new requests to the two reserved subtrees return 404, including MCP requests with valid credentials. Your HTTP endpoints keep their original access rules. The descriptions still belong in source control and in the package.

### How OpenAPI operations map to MCP tools

Write `_cell/openapi.json` as OpenAPI 3.1.2 JSON. Set `"servers": [{"url":".."}]` at the top level so clients resolve the service root relative to `/_cell/openapi.json`. Validation rejects a missing `servers` entry because clients could otherwise use the domain root. The adapter reports unsupported server URLs and operation-level overrides that cannot resolve to this Cell. Use JSON Pointers within the same file (`#/...`). Validation and runtime resolution never fetch external references.

Give each operation a nonempty `operationId` unique within the Cell. This becomes the MCP tool name. Document accepted parameters, defaults, empty values, enums, units, normalization, responses, and errors. Describe dynamic behavior explicitly. For instance, if the handler accepts `limit=51` and lowers it to 50, setting `maximum: 50` would incorrectly reject a valid input.

The adapter derives the tool definition and request mapping from the same OpenAPI file. It groups arguments by source to avoid collisions.

| Tool argument | HTTP input |
| --- | --- |
| `path` | Object containing path parameters |
| `query` | Object containing query parameters |
| `headers` | Object containing application request headers |
| `body` | Request body, preserving JSON value types or using a string for text |
| `contentType` | Media type when several are available. JSON takes precedence by default. Set `text/plain` explicitly for text. |

For `POST /search` with a JSON body of `{"city":"Tokyo"}`, pass `{"body":{"city":"Tokyo"}}` as the tool arguments. For `GET /search?city=Tokyo`, pass `{"query":{"city":"Tokyo"}}`. Arguments cannot declare or override platform credentials or trusted context.

The initial mapping supports path, query, and header parameters plus JSON and text request bodies. It preserves the meaning of each HTTP parameter. The `structuredContent` result contains the application response `status`, `headers` (each name maps to an array of values), and `body`. JSON retains its value types. Text is a string and binary data uses `{"encoding":"base64","data":"..."}`.

`tools/list` names each unmappable operation in `unsupported`, with `operationId`, `method`, `path`, and `reason`. Other tools remain usable. An invalid OpenAPI document produces an explicit error.

### MCP protocol and clients

The endpoint uses [Streamable HTTP](https://modelcontextprotocol.io/specification/2026-07-28/basic/transports/streamable-http). Each request is a separate POST with a JSON response. There is no MCP session across requests. Cell supports [protocol version `2026-07-28`](https://modelcontextprotocol.io/specification/2026-07-28/basic/versioning) and the `2025-11-25` initialization flow.

For `2026-07-28`, call `server/discover` to read the server's version, capabilities, and identity without initialization.

- Include `io.modelcontextprotocol/protocolVersion` and `io.modelcontextprotocol/clientCapabilities` in `params._meta` on every request. Optional `io.modelcontextprotocol/clientInfo` must include `name` and `version` if present.
- Set `MCP-Protocol-Version` and `Mcp-Method` to match the version and method in the body.
- For `tools/call`, set `Mcp-Name` to `params.name`. For `resources/read`, use `params.uri`. If the name or URI contains non-ASCII characters, leading or trailing whitespace, or the Base64 sentinel, encode the header value as `=?base64?<UTF-8 Base64>?=`.
- When a tool schema uses `x-mcp-header`, mirror the corresponding inputs in `Mcp-Param-*` headers and check them against the request body.

For example, use the following headers and JSON body for public discovery.

```http
Content-Type: application/json
Accept: application/json, text/event-stream
MCP-Protocol-Version: 2026-07-28
Mcp-Method: server/discover
```

```json
{
  "jsonrpc": "2.0",
  "id": "discover-1",
  "method": "server/discover",
  "params": {
    "_meta": {
      "io.modelcontextprotocol/protocolVersion": "2026-07-28",
      "io.modelcontextprotocol/clientCapabilities": {}
    }
  }
}
```

For `2025-11-25`, send `initialize` with `protocolVersion`, `capabilities`, and `clientInfo`. Once you receive the negotiated version, send the initialized notification. Include `MCP-Protocol-Version: 2025-11-25` on subsequent requests and supply credentials on each protected tool call.

Use a string or integer request ID. A null ID is invalid. Under the current protocol, missing or mismatched required headers return HTTP 400 with `-32020`. An unsupported version returns HTTP 400 with `-32022` and the supported and requested versions. An unimplemented method returns HTTP 404 with `-32601`. Check both MCP protocol errors and tool results marked `isError` when diagnosing invalid inputs or application failures.

### Keep code and descriptions in sync

When an endpoint is added, changed, or removed, update its description and check it against the handler. Source code, types, tests, and real calls can all help. Keep tests with side effects within the authorized environment and scope. Builds, `pack`, and runtime requests require no model or model credentials.

`dev` lets you debug handlers with missing or invalid OpenAPI or skill files. The affected discovery features return 503. `pack` requires complete resources and checks JSON, skill format, references, and operation IDs. On failure, it identifies the affected file or location. A valid OpenAPI operation may still be unsupported by MCP. Check actual HTTP behavior and each supported MCP mapping against the description.

The runtime switches code, configuration, and descriptions together. Editing the descriptions alone triggers a reload. If a rebuild fails, the previous code and its saved descriptions stay active. Rollback restores the entire selected version. If an active resource is missing, corrupt, or unusable, the endpoint returns 503. It never substitutes an earlier description, reads unactivated working files, or forwards the request to the application handler.

<a id="project-config"></a>

## Project configuration

Configure a project in `cell.json` next to `Cargo.toml`. This file is optional. An empty object `{}` selects all defaults. Check `schema/cell.schema.json` in the kit or run `cell schema` for the full JSON Schema.

Read managed [Variables and Secrets](#config-by-key) by key. You can use them without repeating their names in the project. `env` and `secrets` declarations filter local file and process inputs.

| Field | Behavior and defaults |
| --- | --- |
| `name` | Cell name. Defaults to the Cargo package name. |
| `auth` | Defaults to `private`. Set `public` to allow anonymous calls. |
| `cors` | Defaults to `false`. Set `true` or provide an object listing allowed origins, methods, and headers. |
| `env` | Non-sensitive environment variables and their string defaults. |
| `secrets` | Array of required secret names. Omit their values. |
| `limits` | Optional request resource limits. |
| `execution` | Defaults to `{"mode":"ephemeral"}`. Trusted services with long-running I/O can use `shared`. |
| `self_description` | Defaults to `{"hidden":false}`. Set `hidden` to `true` to return 404 on the reserved description paths. |
| `$schema` | Optional schema reference for editors. |

Local Cell and Space names use 1 to 128 characters from `[A-Za-z0-9._-]`. The names `.` and `..` are invalid. Validation rejects unknown fields, invalid variable names, duplicate secret names, and overlap between `env` and `secrets`. Errors identify the field while keeping secret values private.

This example configures a public Cell with CORS and an upstream service.

```json
{
  "name": "my-cell",
  "auth": "public",
  "cors": {
    "allow_origins": ["https://example.com"],
    "allow_methods": ["GET", "POST"],
    "allow_headers": ["content-type"],
    "max_age_secs": 600
  },
  "env": {
    "GREETING": "hello",
    "UPSTREAM_BASE_URL": "https://api.example.com"
  },
  "secrets": ["UPSTREAM_API_TOKEN"]
}
```

Supply a nonempty value for every declared secret in the local environment before starting `dev`. `pack` only includes the names and needs no secret values. The example domain and variables above are placeholders. The greeting service works without them.

<a id="environment"></a>

### Environment variables and secrets

Inside a request, read the instance's environment with `cell_sdk::config::get`, `cell_sdk::config::require`, or `std::env::var`. `cell dev` selects inputs for the project and keeps the rest of the host environment private.

- If both `env` and `secrets` are empty, use [`cell resource config apply`](#resources-live) or explicitly import a private file with `cell dev --env-file .env`. The file import skips reserved platform variables such as `CELL_` keys. Undeclared variables are only imported when you select a file explicitly.
- If either field contains declarations, the CLI reads only the declared names from files and the process environment. The environment file overrides defaults from `cell.json`, then the CLI's process environment overrides the file. For example, a declared `GREETING` set in your terminal takes precedence over `GREETING=hello locally` in the file.

The host then merges managed configuration. Shared Space settings override earlier values with the same key, and Cell-specific settings take highest priority. Configure local and cloud environments separately.

Variable names must match `[A-Za-z_][A-Za-z0-9_]*`. The runtime reserves the `CELL_` prefix. The only name under that prefix you can declare in `env` or `secrets` is `CELL_SPACE_SECRET`.

If your handler needs Space-level access, include `CELL_SPACE_SECRET` in `secrets` and supply its value through the local environment or private deployment settings.
This credential grants access to the Space and is injected only when declared.
The runtime also supplies `CELL_SPACE` and, when the Cell has an access secret, `CELL_SECRET`. Keep these values out of responses and logs.

`cell dev` adds `/.env` and `/.cell/` to the project's `.gitignore`. Keep `.env`, service credentials, and private curl configuration out of source control. Keep secrets out of packages, error responses, and logs. The CLI manages local invocation credentials separately from your application's `secrets`.

### Execution modes and limits

| Setting | Local default | Meaning |
| --- | --- | --- |
| `limits.max_concurrency` | `64` | Maximum concurrent requests per Cell |
| `limits.cpu_ms` | `200` | Compute budget in milliseconds, excluding waits for outbound network calls |
| `limits.wall_ms` | `10000` | Elapsed milliseconds from admission through request body read, loading, execution and buffered response or stream admission |
| `limits.memory_mib` | `32` | Memory limit in MiB per instance |
| `limits.max_body_bytes` | `4194304` | Maximum bytes per incoming request body or buffered application response |
| `limits.max_stream_bytes` | Follows `max_body_bytes` | Maximum cumulative body bytes per [streamed HTTP response](#stream-response) |

Limits must be positive integers. For [hosted HTTP limits](#hosted-http-limits), check the Space Owner's plan. A service that accepts small requests and serves larger downloads can set a separate transfer budget. For example, this local configuration allows 4 MiB requests and buffered responses, and 32 MiB downloads. The handler has 30 seconds to prepare the response. A [forwarded HTTP body](#stream-response) has its own time limit.

```json
{
  "limits": {
    "max_body_bytes": 4194304,
    "max_stream_bytes": 33554432,
    "wall_ms": 30000
  }
}
```

For batch processing, measure the serialized request including escaping and encoding. Parsing, transformation and serialization consume memory and compute independently of the byte limits.

The default `ephemeral` mode isolates each request. For trusted services you've tested with long-running I/O, you can choose `shared` mode. Keep the handler stateless in both modes. Requests with a verified application account always use a fresh instance. This keeps the account, optional Workspace membership and stream handles private to that request.

```json
{
  "execution": {
    "mode": "shared",
    "max_concurrent_per_instance": 200,
    "max_requests_per_instance": 10000,
    "instance_idle_ttl_ms": 30000
  }
}
```

The example shows the default `shared` settings. Valid ranges are `1..=1024` for `max_concurrent_per_instance`, `1..=1000000` for `max_requests_per_instance`, and `100..=3600000` for `instance_idle_ttl_ms`. `cell dev` reloads `cell.json` automatically. Test each mode you use with real requests.

With `execution.max_concurrent_per_instance = 1`, an instance runs one task group at a time. Each invocation has its own compute budget. Child tasks can continue after a client disconnects or receives a response. The concurrency slot stays occupied until the group finishes or the instance is destroyed. Check whether external writes are idempotent before retrying.

<a id="hosted-http-limits"></a>

### Hosted HTTP limits

Hosted Cells run in `ephemeral` mode. The Space Owner's plan applies even when an Editor deploys the Cell. The following allowances apply where the hosting environment has enabled metering and higher limits. Check `clamped_overrides` in the deployment result for any reductions.

| Limit | Free | Pro |
| --- | ---: | ---: |
| CPU budget per invocation | 200 ms | 500 ms |
| Execution time including stream admission | 10 s | 30 s |
| Memory per instance | 32 MiB | 64 MiB |
| Concurrent invocations per Cell per replica | 16 | 64 |
| Concurrent upstream requests per invocation | 16 | 64 |
| Default request or buffered response size | 4 MiB | 8 MiB |
| Maximum declared `limits.max_body_bytes` | 4 MiB | 16 MiB |
| Maximum declared `limits.max_stream_bytes` | 32 MiB | 320 MiB |
| Monthly egress per Owner account | 1 GiB | 50 GiB |
| Concurrent large transfers per Owner account | 1 | 4 |
| Compute units per UTC minute per Owner account | 768,000,000,000 | 7,680,000,000,000 |

In `cell.json`, specify sizes in bytes. If you omit `limits.max_stream_bytes`, each streamed response inherits the effective `limits.max_body_bytes`. For example, a Pro Cell with `max_body_bytes` set to `16777216` and no stream limit can return up to 16 MiB per stream. Set `max_stream_bytes` explicitly for larger downloads.

All Spaces owned by the same account share the monthly egress allowance, large transfer slots and per-minute CPU budget. An Editor deploying to your Space uses your plan. Check `clamped_overrides` after deployment. To raise the limit on an existing Cell, update its declared limits, repack the project and deploy the new artifact.

An invocation uses one large transfer slot if either its response body or the combined request bodies it sends upstream exceed the plan's default buffered size. For a streamed response, Cell checks `Content-Length` when known and the effective stream limit otherwise. On Pro, an 8 MiB stream of known length uses no slot by itself. An unknown-length stream with a 16 MiB limit uses one.

Cell counts application response bodies and the request bodies your Cell sends upstream. Bytes already transferred count even if the request fails or the caller disconnects. Each request counts toward the UTC calendar month in which Cell admitted it. Cell reserves capacity before transfer and releases unused bytes when it settles the request. If the runtime loses contact before reporting the result, the reservation counts in full.

Cell adds the compute units used by an invocation to the CPU budget counter for the UTC minute in which it settles. Once the counter reaches the budget, Cell rejects new invocations for that Owner until the next UTC minute. Each invocation still has its own `limits.cpu_ms` budget.

Run `cell me` to check the signed-in account's usage across the Spaces it owns. For exact values, use `cell me --json`.

- The `usage.egress_bytes` total for `usage.month_utc` already includes `usage.reserved_bytes`. Compare that total with `quotas.monthly_egress_bytes`. The monthly breakdown includes `response_bytes`, `outbound_bytes` and `requests`.
- The monthly compute total covers invocations admitted that month. The CPU rate limit uses only the current minute's settlements.
- Compare `usage.active_large_transfers` with `quotas.max_large_transfers`. Transfers still active at the start of a new month keep their slots.

<a id="commands"></a>

## Development commands

Choose the commands you need. For a complete walkthrough, see [Build your first Cell](#first-cell).

```sh
# Choose one. The default is private. Public access allows anonymous local calls.
cell init my-cell
cell init my-cell --auth public

# Build and watch for changes from the root of the application crate.
cell dev

# Select a project from a different working directory.
cell dev --manifest-dir /path/to/my-cell

# Set the local route and loopback address.
cell dev --space local --cell my-cell --bind 127.0.0.1:8080

# Build once and run without watching for changes.
cell dev --no-watch

# Select a local environment file.
cell dev --env-file /path/to/local.env

# Allow outbound calls to a mock service on loopback.
cell dev --outbound-allow-cidr 127.0.0.1/32

# Call the local session over HTTP. The CLI handles authentication privately.
cell invoke /hello -q name=Cell
cell invoke /hello --json

# Send a POST request to the kit's examples/hello project.
cell invoke /echo --body-json '{"message":"hello"}'

# Supply an explicit base URL. Use CELL_ACCESS_SECRET or --secret-env for credentials.
cell invoke /hello --url http://127.0.0.1:18080/local/my-cell

# Discover and call tools through _cell/mcp.
cell invoke --mcp-discover
cell invoke --mcp-list
cell invoke --mcp hello --args '{"query":{"name":"Cell"}}'

# Build and package the project.
cell pack
cell pack --manifest-dir /path/to/my-cell --output /path/to/my-cell.tar.gz

# Print or save the project configuration schema.
cell schema
cell schema --output cell.schema.json
```

If `cell` is missing from `PATH`, use `"$CELL_REPO/bin/cell"`. `--manifest-dir` defaults to the working directory. Use `--cell` to override the name for one command. `dev` listens on loopback by default. Use `--bind` to choose a different address for a LAN preview.

The default `.env` is optional. An explicitly selected environment file must exist. Relative `--env-file` paths start at the project directory. Relative `--output` paths start at the directory where you ran the command.

Set `CELL_ACCESS_SECRET` for authenticated remote `invoke` calls.

`pack` writes `.cell/artifacts/<name>.tar.gz` under the project directory by default. It includes `cell.json`, `module.wasm`, and the full public `_cell/` directory. It records secret names without reading or bundling local secret values. Packaging runs independently of the current `dev` session and uses existing descriptions without calling a model. A directory named after the skill's front matter is only used for a separate installable skill export.

<a id="invoke-checks"></a>

### Wait for a session and check the handler's status

Check `cell invoke --help` for `--wait-ready-ms` and `--expect-status`. After an upgrade, restart `cell dev` with the new version to enable session liveness checks. From the kit root, run `cell dev --manifest-dir examples/hello --json`, then run the following command in a second terminal. The local session supplies the platform credentials. The `/status/401` handler deliberately returns 401.

```sh
cell invoke --manifest-dir examples/hello --wait-ready-ms 120000 --json \
  --mcp hello_status --args '{"path":{"code":"401"}}' --expect-status 401
```

By default, `invoke` and local `resource` commands wait up to 120 seconds for a starting session. They report a missing session immediately. A positive `--wait-ready-ms` also waits for a session to appear, which helps when both processes start together. Set it to `0` to check once. This wait is independent of `--timeout-ms` and never sends a test request or replays the actual call. Explicit `--url` calls and `resource --cloud` skip the local session.

On a first build failure, `dev --json` reports `build_failed` with `previous_generation_serving=false`. On a failed reload, the flag is `true`. If waiting fails, the calling command exits with a nonzero code. In `--json` mode, inspect `name` on stderr. Only parse stdout when a response arrives.

| Error | Meaning |
| --- | --- |
| `dev_not_running` | No session is running. |
| `dev_starting` | The session is still starting. |
| `dev_start_failed` | Startup failed while waiting. |
| `dev_ready_timeout` | The session failed to become ready in time. |
| `dev_session_stale` | The session is stale. |

In `invoke --json`, `status` is the outer HTTP status, `business_status` is the handler's status or `null` if no valid handler response arrived, and `ok` records whether the command succeeded. In the example, `status` is 200, `business_status` is 401, and `mcp.is_error` is `true`. The expected status matches, so `ok` is `true` and the exit code is 0. A handler response of 200 would fail this assertion.

- By default, a non-2xx HTTP handler response still yields exit code 0. An MCP tool reporting `isError` yields a nonzero exit code. Use `--fail` to exit with a nonzero code on non-2xx handler responses over either protocol.
- `--expect-status` works with HTTP requests and MCP tool calls. Choose either `--expect-status` or `--fail`. Network failures, platform errors (`x-cell-error`), MCP protocol errors, and tool errors with no handler response always fail. Use `request_id` to correlate diagnostics.

<a id="application-identity"></a>

## Add user sign-in to a Cell

Version 0.12.0 includes the web and Mini Program SDK in `crates/cell-sdk/js/identity.mjs` and a bookshelf example in `examples/folio`. You can [test Folio with local accounts](#user-storage) and package it locally. Live sign-in requires a hosted environment with application identity, a bound Realm and a registered sign-in application. Put the matching CLI on your PATH, run `cell login` and deploy the example in your own Space. Replace `reader-demo` with its name throughout.

```sh
cell pack --manifest-dir examples/folio --output folio.tar.gz
cell cell create --space reader-demo folio --auth public
cell deploy --space reader-demo --cell folio folio.tar.gz
```

Sign in to the console with Google. Open **App identity** in your Space, create a Realm for readers, authorize this Space and set the binding as the default. Register a separate sign-in application for each client. Copy the instance UUID into `applicationId`. To select another binding, also supply `bindingId`. Only Realm administrators can change sign-in settings. Check the target, origin and callback before saving. Keep provider secrets, platform credentials and Space access secrets out of clients.

### A private bookshelf in a WeChat Mini Program

Register the Mini Program with WeChat, verify its Open Platform ownership and add the authentication and service domains to the allowed request domains. The defaults here are `https://api.cell.cool` and `https://reader-demo.run.cell.cool`. Bundle the SDK module with the Mini Program and reuse one client within the process.

```js
import { miniProgram } from "./identity.mjs"

const reader = miniProgram({ space: "reader-demo", applicationId }, wx)
const user = await reader.login()
const { account } = await reader.auth("account")
if (user.id !== account.id) throw new Error("Reader changed")
const result = await reader.request("folio", "/shelf", {
  method: "PUT", data: { text: "Night Flight" },
})
const shelf = await reader.request("folio", "/shelf")
if (!result.saved || shelf.text !== "Night Flight") throw new Error("Shelf mismatch")
await reader.logout()
```

`login()` calls `wx.login()` and keeps the session in memory. If it returns `IDENTITY_LINK_REQUIRED`, ask the reader to use a linked sign-in method to verify and link the new identity. Nicknames, emails and client-supplied OpenIDs are insufficient proof. A reader can sign in again through another verified application. Each Space requires a separate login even within one Realm. Cells share storage only within the same Space.

`/shelf`, `/note` and `/progress` store the current reader’s bookshelf, notes and reading progress. GET returns the current text or null. PUT replaces up to 8192 UTF-8 bytes per item. DELETE removes one entry. Test with two readers. Have each write, sign out and sign back in. Check that each sees only their own data. Before launch, also test in the actual Mini Program on a device.

### Web applications

Mount the Fetch handler on your same-origin HTTPS service. Preserve all `Set-Cookie` headers and disable cross-origin access to this route. Register the site’s exact origin and callback URL with the sign-in application.

```js
import { webHandler } from "./identity.mjs"

export const POST = webHandler({
  origin: "https://reader.example", redirectUri: "https://reader.example/callback",
  space: "reader-demo", applicationId,
})
```

POST JSON to the handler with `X-Cell-Intent: app`. Send `{"action":"start"}` and navigate to the returned `authorization_url`. At the callback, extract `code` and `state`, promptly remove the query string and submit `{action:"complete",data:{code,state}}`. The handler stores sign-in state and the application session in separate Secure, HttpOnly, SameSite=Lax cookies.

Save a note with `{action:"request",cell:"folio",path:"/note",method:"PUT",data:{text:"Excerpt"}}` and read it back with GET. Send `{action:"revoke"}` to sign out. The handler contacts only targets configured at initialization. Exclude authorization codes, cookies, session headers and request bodies from logs.

#### Link another sign-in method

Sign-in applications on one site can share a handler. Add registered instance UUIDs to the trusted handler configuration using `additionalApplicationIds: [googleId]`. Register the same origin and callback for these instances. For multiple bindings, pin a separate `bindingId` per handler. The frontend supplies only the instance ID and intent. The handler checks the allowed instances and retains the original instance, binding and operation through the callback.

1. Within five minutes of a WeChat web sign-in, let the reader choose to link Google. Send `{action:"start",data:{intent:"bind",application_id:googleId}}` and submit `code` and `state` as in the sign-in callback.
2. Check that the user ID stays the same and inspect `identities` in `account`. Successful linking rotates the session. Sign out, send `{action:"start",data:{application_id:googleId}}`, sign in with Google and read the original note.
3. With Google linked, use `intent:"reauthenticate"` for a fresh verification. To replace a sign-in identity, use `intent:"replace"` and include the original identity ID in `replace_id`. Ownership conflicts leave existing links intact.

### Protect private data and share a family workspace

Folio sets `auth: "public"` locally in `cell.json`. Hosted Cells default to private access, so create a public Cell explicitly before the first deployment or verify the existing access mode. Anonymous readers can open the home page. Private data still requires an application session.

In Rust, `req.user()` returns `None` when signed out. Private endpoints should return 401. For signed-in readers, [User scope](#user-storage) binds private data to the Space, `user.realm_id` and `user.id` automatically. The field `user.application_id` identifies the sign-in instance. Check object-level permissions in your handler. The runtime keeps the raw session private. Responses to calls carrying an application session use `Cache-Control: private, no-store`. For 3xx responses the runtime strips `Location` to avoid forwarding session headers elsewhere. For navigation, return data and let the client make a separate request to an authorized target.

```js
const family = await reader.workspaces.create({ name: "Family" })
const familyId = family.workspace_id
const invite = await reader.workspaces.invite(familyId, {
  role: "editor", expected_version: family.version,
})
// Privately deliver the invitation to another signed-in reader.
await otherReader.workspaces.accept(invite.secret)
await otherReader.request("folio", "/family", {
  workspace: familyId, method: "PUT", data: { text: "Family reading list" },
})
```

The runtime verifies current workspace membership for family requests. Read the verified `(id, role)` from `user.workspace`. Owners and Editors can write. Viewers have read-only access. Check that the next call respects a downgrade or removal. Application Workspace permissions are separate from platform Space roles.

<a id="application-workspaces"></a>
### Application Workspaces

A Space hosts Cells and resources. A Workspace groups application users in a Realm. Users can sign in before they create or join a Workspace. Different Spaces bound to the same Realm can share memberships. Each Space still has its own resources. Realm administration, Space access and Workspace roles are separate permissions.

Both the web client and the Mini Program client expose `workspaces`. To use an existing authenticated transport, pass its `auth(action, body)` function to `workspaceClient`. See the [JavaScript types](https://github.com/opncool/cell-sdk/blob/main/crates/cell-sdk/js/identity.d.mts) and [Team Docs walkthrough](https://github.com/opncool/cell-sdk/tree/main/examples/team-docs).

```js
const ws = reader.workspaces
const team = await ws.create({ name: "Studio", description: "Illustration team" })
const id = team.workspace_id
const edited = await ws.update(id, {
  name: "Studio", description: "Design and illustration", expected_version: team.version,
})
const { secret } = await ws.invite(id, { role: "editor", expected_version: edited.version })

// Deliver the secret privately. Show the preview and ask the recipient to confirm.
const incoming = await otherReader.workspaces.preview(secret)
await otherReader.workspaces.accept(secret)
const current = await ws.get(id)
// In the owner's session, select and confirm the intended member from the roster.
const roster = await ws.members(id)
const recipient = roster.items.find(member => member.account_id === selectedAccountId)
if (!recipient || recipient.role === "owner") throw new Error("Select a team member")
await ws.transfer(id, recipient.account_id, { expected_version: current.version })

// The recipient confirms in their own session.
const pending = await otherReader.workspaces.get(incoming.workspace_id)
await otherReader.workspaces.acceptTransfer(id, pending.transfer.id, {
  expected_version: pending.version,
})
```

For direct clients, POST the action in the JSON body to `/applications/{space}/auth/workspace` using the application session. The URL selects the hosting Space by name. Use `workspace_id` for the team. Names may repeat and change. The UUID remains stable. The SDK generates a new UUID for creation and an `operation_id` for each write. Except for `create`, `accept` and `close`, every write requires the current Workspace `version` as `expected_version`. Members, invitations, transfers and profile changes all advance that version. When retrying the same operation, keep the same IDs and input. Refresh the record on a version conflict and review the change before submitting again.

| Action | Who and how |
| --- | --- |
| `list`, `get`, `members` | Members can list their teams and read the selected team and its members. Lists support zero-based page indexes. |
| `create`, `update` | A signed-in user becomes the sole Owner on creation. The Owner edits the name and optional description (up to 1,024 UTF-8 bytes). Supply the current `version` as `expected_version` on update. |
| `invite`, `invite_history`, `revoke` | The Owner issues a one-use Editor or Viewer invitation, valid for 24 hours by default. Only creation returns the secret. History includes pending, used, expired and revoked invitations, recipient and timing when available. |
| `preview`, `accept` | A user in the same Realm reviews and accepts the invitation with its secret. |
| `change`, `remove`, `leave` | The Owner manages other members by `account_id`. Members can leave. |
| `transfer`, `cancel_transfer`, `accept_transfer` | The Owner selects a current member by `account_id`. The Owner can cancel, or the recipient can accept within 24 hours. Use `offer_id` from `transfer.id` for either action. All three require the current `version`. On acceptance the former Owner becomes an Editor. |
| `delete`, `close` | Require explicit confirmation with `confirm: true`. An Owner must transfer or delete each owned team before closing their account, including resolution of frozen teams with the Realm administrator. |

In Rust, read the verified `(id, role)` pair from `user.workspace`. Use [Workspace data scope](#workspace-storage) for documents, plans and quota lookups. Authorize every operation using the current role. Team Docs lets Viewers read and save their own reading position. Only Editors and Owners can replace the shared text. Your application sets quotas, enforces subscriptions and decides when to erase business data. Leaving or deleting a Workspace does not erase its documents automatically.

In **App identity → Workspaces**, a Realm administrator can inspect membership, invitation history and transfer status. Freezing a Workspace blocks its use, cancels an outstanding transfer and revokes pending invitations. Restoration rechecks membership on the next request. Issue fresh invitations where needed. Both changes require a reason and appear in Audit.

### HTTP clients and failure handling

Custom clients POST JSON to `/applications/{space}/auth/{action}`. SDK clients can pin trusted `api` and `runtime` origins at initialization. Use the Space runtime domain for HTTPS. For local loopback HTTP, the SDK adds the Space name to the path.

| Action | Request and result |
| --- | --- |
| `applications`, `start` | List instances using `binding_id` or the default binding. Start with `application_id`. For web sign-in include the registered Origin and `redirect_uri`. Save the returned `binding_id`, `binding` and `state`. |
| `complete` | Use the same target, instance, origin and callback, the three saved fields and the single-use `code`. Read `account` and `session_token` from the result. |
| `account`, `profile`, `sessions` | Send `X-Cell-Session` to fetch your account, update your display profile or page through sessions. Use the same header on service calls and add `X-Cell-Workspace` when membership is required. |
| `workspace` | Body actions include `list`, `members`, `create`, `invite`, `accept`, `change` and `remove`. Role changes take `workspace_id`, `account_id`, `role`, `expected_version` and `operation_id`. Workspace deletion and account closure also require `confirm: true`. |
| `unbind`, `revoke` | Include an operation UUID to unlink an `identity_id`. Revocation targets the current session by default or another session of yours identified by `session_id`. Confirm success only when `status=confirmed` and `revoked=true`. |

Sign in again after an authentication endpoint returns 401. A service 401 may also indicate a private access secret or workspace restriction. Check the session using `account`. For 403, check bindings and permissions. On 202 or `OPERATION_PENDING`, retain the operation ID and verify the outcome. Slow down on 429 and recheck later on 503. Avoid replaying writes with uncertain outcomes. For platform management operations, run `cell operation <UUID> --json` using a valid session for the same account. CLI logout clears local credentials first and exits nonzero when remote revocation remains unconfirmed.

<a id="cloud"></a>

## Deploy to Cell Cloud

Use the same `cell` CLI to develop locally, package a service and deploy it to [Cell Cloud](https://cell.cool/). The public management API defaults to `https://api.cell.cool`. Cell manages accounts, quotas, artifact storage and deployment.

<a id="login"></a>

### Sign in and select a Space

Run `cell login` and approve the request in your browser. The CLI gets its own session. You don't need to create a token, copy credentials or select scopes. If the browser doesn't open, run `cell login --no-browser` and follow the link. A canceled, expired or failed request leaves you signed out of that new session.

```sh
cell login
cell me
cell space list
cell space use alpha
cell space current
cell logout
```

The CLI and web console use the same account and Space roles. Owners manage membership, invitations and suspension of the entire Space. Editors manage resources. Viewers can inspect structure, runtime logs and settings metadata. Business records, configuration values, file contents and download URLs are restricted. The server checks role changes, removals and session revocations on each request.

Manage your CLI sessions with `cell sessions list` and `cell sessions revoke <SESSION_ID>` or in the web console under account security. The console lists both browser and CLI sessions. You can revoke one session, revoke by sign-in application or sign out on all devices. Revoking the current browser session signs you out. If a result is pending, keep the operation ID and check it on the security page with a valid session for the same account. `cell logout` revokes the current CLI session and removes local credentials. Browser sessions stay separate. If the server is unreachable, the CLI still clears local credentials and reports that revocation is unconfirmed. You can finish revoking the session in the web console.

| Setting | Flag | Environment variable |
| --- | --- | --- |
| Management API | `--api-url` | `CELL_API_URL` |
| Space for this command | `--space` | `CELL_SPACE` |
| CLI configuration file | `--config` | `CELL_CONFIG` |

The CLI uses the first nonempty API URL from the flag, environment, saved setting or default. For the Space, it checks `--space`, then `CELL_SPACE`, then the selection saved by `cell space use`. Run `cell space current` to see the effective target and its source.

The CLI stores a stable Space ID per account and API endpoint. If the saved Space becomes inaccessible, select another one explicitly. A new Space with the same name has a different ID. When you supply a name, the CLI resolves it to an accessible ID once per command. Each browser tab uses the Space ID in its URL. Browser and CLI selections are independent.

Use `--config` or `CELL_CONFIG` to override `$XDG_CONFIG_HOME/cell/config.json`. When XDG is unset, macOS and Linux use `$HOME/.config/cell/config.json`. Native Windows checks `%APPDATA%/cell/config.json`, then `%USERPROFILE%/.config/cell/config.json` or the corresponding path under `HOME`. Credentials are stored per endpoint and account, with mode `0600` on Unix. Keep them out of project repositories and artifacts.

Local `init`, `dev`, `invoke`, `pack` and `schema` commands run without reading your cloud identity or Space. `CELL_ACCESS_SECRET` authenticates calls to protected services independently of your management session.

### Share and manage a Space

As an Owner, run `cell invite create --space alpha --role editor` and send the single-use link to the intended recipient. Links expire after one day by default. You can set an expiry or revoke an invitation. A signed-in user must confirm acceptance. The first successful join consumes the link. Previews and visits by existing members leave it valid. Use `member list/update/remove/leave` to manage membership or leave. Ownership transfer is unavailable.

The console uses the same API and permissions. From the Space overview, Cell details, Space settings and account settings, you can provision resources, activate previous releases, manage configuration and secrets, and inspect logs, quotas and audits. Build and upload artifacts with the CLI. There is no hosted source editor or build step.

An Owner can rename a Space under **Space Settings → General**. Preview the new runtime address and update HTTP and MCP clients after the rename. The Space ID, members, Cells, releases and credentials stay the same. Routing retries transient synchronization failures. Existing management links and saved CLI selections use the stable ID. No redeployment is needed.

<a id="space-recovery"></a>

#### Delete or restore a Space

Review the impact under **Space Settings → General** or check the target with `cell space list` and `cell space get <SPACE_ID>`. Deletion stops new calls and writes across the entire Space for all members. Lifecycle commands require a stable ID. Check the current server state from the CLI or console.

| Owner action | Command |
| --- | --- |
| Preview deletion | `cell space delete <SPACE_ID>` |
| Confirm deletion and start the recovery window | `cell space delete <SPACE_ID> --yes` |
| Restore before the deadline | `cell space restore <SPACE_ID> --deletion-id <DELETION_ID>` |
| Preview an early permanent deletion | `cell space purge <SPACE_ID> --deletion-id <DELETION_ID>` |
| Confirm and end the recovery window immediately | `cell space purge <SPACE_ID> --deletion-id <DELETION_ID> --yes` |

You have **168 hours** from the first accepted deletion request. Repeating it keeps the same deadline. Restoration preserves the ID, name, data, current members and prior hosting state, including manual suspension. A later deletion receives a new deletion ID.

Expiry or a confirmed purge starts irreversible cleanup. Cell reserves the name and ownership until cleanup succeeds and retries failed steps. Once released, the name can refer to a new Space with independent data and a new ID. Select it explicitly. Other Spaces and accounts remain available.

<a id="account-closure"></a>

#### Close your account

Check the account and any blockers under account security or with `cell account close`. All Spaces you own must finish cleanup, including any still in recovery. Transfer or delete application Realms you personally own under account preferences. Platform administrators manage platform Realms. Membership in someone else's Space doesn't block closure. If a request fails these checks, submit it again once the blockers are gone.

Review the account ID and consequences, then confirm in the console or run `cell account close --confirm-account <ACCOUNT_ID>`. You must have authenticated within the last ten minutes. If prompted, reauthenticate in the browser and run `cell login` for a fresh CLI session. Closure immediately revokes all sessions, removes profile and sign-in identities, and leaves other Spaces while preserving shared work. Closure is permanent. Signing up again creates a new account ID.

<a id="deploy"></a>

### Deploy a local artifact

For a first deployment, private storage of receipts and a live test, see [Your first Cell](#first-cell). Before updating a service, run `cell cell get --space "$SPACE" my-cell` with your Cell name and verify the target, access mode and active version.

`cell deploy` streams the `.tar.gz` produced by `cell pack`, creates an immutable release and activates it by default. The result includes the version, service URL, MCP endpoint and `missing_secrets`. Use `--no-activate` to upload and validate without switching traffic, `--idempotency-key` to identify retries of the same deployment, and `--source-meta` for JSON metadata free of secrets.

At deployment, Cell checks names declared in the artifact's `secrets` against shared Space settings and Cell overrides. `missing_secrets` reports names missing at that point. Empty strings count as configured. Validate nonempty values in your application. The platform handles `CELL_SPACE_SECRET` separately. For new projects using managed configuration, you can omit duplicate declarations in the artifact. Run `cell cell get` to check the active version again after configuration changes, then send a real request. If the check is unavailable, deployment stops before assigning a version with `503 CONFIG_CHECK_UNAVAILABLE`.

Use lowercase, DNS-safe names for Spaces and Cells. Check your permissions and available quota. Creation and explicit rotation reveal the access secret only once. Private Cells, the default, require `X-Cell-Access-Secret` for service calls. Public descriptions and MCP discovery allow anonymous access. Tool execution enforces service authentication. Keep the saved credential for an existing Cell. Rotation invalidates the old credential. Rotate a Space credential with `cell secret rotate --space "$SPACE"` and update callers.

To reserve a name or set secrets before deployment, create the Cell before the [first deployment](#first-cell). Read `.access_secret` from `cell-create.json` in this case. The deployment receipt won't include it. If the name is taken, choose another and verify that creation succeeded before continuing.

```sh
cell cell create --space "$SPACE" my-cell --json > "$RECEIPTS/cell-create.json"

# Only if the service needs API_KEY
printf '%s' "$API_KEY" | cell env set --space "$SPACE" --cell my-cell API_KEY --value-stdin
```

Supply `API_KEY` through your process's secret source. Omit `--cell` for a shared Space setting. A Cell-specific value takes precedence. `env list` shows metadata only. `--public` marks a regular setting, still encrypted at rest. You can rotate secrets independently of deploying code.

<a id="cloud-commands"></a>

### Connect a custom subdomain

A Space owner can add one HTTPS alias under **Space Settings → General**. Use a dedicated subdomain such as `apps.example.com`. It serves every current and future Cell in the Space at its existing path. For example, `/notes/42` and `/notes/_cell/mcp` work on both hosts. The default address stays available.

1. Enter the subdomain. Copy the generated CNAME target into the DNS record for that name. Use DNS-only mode and keep the CNAME visible. Zone apexes, wildcards and flattened records are unsupported.
2. Wait for DNS verification and certificate issuance. Use **Check** after changing DNS. HTTPS may be unavailable during initial setup, so use a new subdomain when migrating live traffic. If issuance stalls, check your CAA policy and public access on port 80.
3. Once active, copy the URLs from the Cell page. Review allowed browser origins and login callbacks separately. Credentials and quotas are shared with the default address.

Keep the CNAME for automatic renewal. Renaming the Space preserves the alias. To disconnect, remove the binding, wait until removal finishes, then delete the DNS record. Rebinding requires a new target.

With Cell CLI v0.12.0, use the same Space ID for each step. After binding, add the returned CNAME before requesting a check. Repeat `get` until the status is `active`.

```sh
cell space domain bind apps.example.com --space "$SPACE_ID"
# Add the CNAME at your DNS provider.
cell space domain check --space "$SPACE_ID"
cell space domain get --space "$SPACE_ID"
# To remove, use the binding ID shown by get.
cell space domain unbind --binding-id "$BINDING_ID" --space "$SPACE_ID"
```

### Management commands

| Command after `cell` | Purpose |
| --- | --- |
| `login/logout/status/me` | Authorize the CLI, end its session or check your identity |
| `operation <UUID>` | Check the original operation with a valid session for the same account, including unconfirmed remote revocation during logout |
| `sessions list/revoke` / `account get/close` | Manage your sessions and account |
| `member list/update/remove/leave` / `invite create/list/revoke/preview/accept` | Manage Space membership and invitations |
| `space list/create/get/use/current` | Create and select a Space, inspect quotas |
| `space delete/restore/purge` | Delete, restore or permanently remove a Space |
| `space suspend/resume/audit/rotate-secret` | Suspend or resume hosting, review audit events or rotate the Space credential |
| `cell list/create/get/update/delete` | Manage hosted Cells, access, CORS, description visibility and enabled state |
| `deploy` / `releases list/activate` / `rollback` | Publish, list or activate immutable releases |
| `resource <RESOURCE> <ACTION> --cloud --space <SPACE>` | Access [configuration and data](#resources-live) in an authorized Space |
| `env list/set/delete` | Manage Space or Cell settings and secrets |
| `secret rotate` | Rotate a Space or Cell access secret |
| `logs` | Query runtime logs by time, `request_id` and cursor when logging is available |

```sh
cell releases list --space alpha --cell hello
cell rollback --space alpha --cell hello --version 1
cell --json space list --page-index 0 --page-size 20 --order-by name.asc
```

Cloud commands with `--json` return the structured success result. Failures exit nonzero and report a machine-readable code and `x-request-id` on stderr. List requests accept `page_index`, `page_size` and ordered `order_by` entries (`<column>.<asc|desc>`, comma-separated or repeated). Responses contain `items`, `page_index`, `page_size`, `total_pages` and `total_items`. Sortable fields vary by endpoint.

On `RESOURCE_MODIFIED`, reread the setting or Cell before deciding whether to resubmit. Configuration responses hide secrets. Activating an older release keeps the current secrets. Logs have their own time window and cursor. An empty result is distinct from a logging outage. See each command's `--help` for details.

After deployment, test HTTP behavior, `/_cell/openapi.json`, `/_cell/skill.zip` and `/_cell/mcp` at the returned address. [Platform MCP](https://api.cell.cool/mcp) supports lightweight management operations. Both `initialize` in `serverInfo.name` and `server/discover` in `_meta["io.modelcontextprotocol/serverInfo"].name` identify the service as `cell`. The `version` identifies the API package. Upload artifacts with `cell deploy` or the deployment HTTP API.

<a id="runtime"></a>

## Runtime behavior

- Export `async fn handle(req: Request) -> Response` with `cell_sdk::export!(handle)`. Other return types implementing `IntoResponse` also work. Build a `cdylib` for `wasm32-wasip2`.
- Requests use `/{space}/{cell}/{path}`. `req.path()` removes the Space and Cell prefix and normalizes an empty path to `/`. Query values are preserved. `req.space()`, `req.cell()` and `req.request_id()` provide trusted routing context.
- Reserve `/_cell` and its subtree for the platform's [service description](#self-description).
- Keep user data, secrets and request state local to each request. Read settings and credentials per request to keep both execution modes consistent. Avoid mutable global state shared across requests.
- Use the SDK's asynchronous outbound and timer APIs. Native thread and socket libraries can't run directly on this Wasm target. Blocking sleeps and futures with no way to wake up can stall the handler.
- Public outbound HTTP and HTTPS are allowed by default. Loopback, private networks and cloud metadata endpoints are restricted. Set upstream timeouts and handle failures. Opt in to loopback access for local mocks when needed.
- The platform checks and strips `X-Cell-Access-Secret` before invoking your handler. Space and Cell names identify the route, not the caller. Return application errors with your own HTTP status and body. The platform reserves `x-cell-error` and `x-cell-stream`.

The default `json` and `p3` SDK features provide asynchronous handlers in `ephemeral` and `shared` modes. The Rust target name `wasm32-wasip2` doesn't select the SDK's `p2` feature. For standard WASI 0.2, set `default-features = false, features = ["json", "p2"]`, use synchronous handler and outbound signatures, and select `ephemeral`. Choose only one of `p2` and `p3`.

Read the request's environment snapshot with `cell_sdk::config` and access persistent data with `cell_sdk::resources`. The host determines the running Space. See the [working example](#resources-live).

### SDK quick reference

| API | Methods or behavior |
| --- | --- |
| `Request` | `method()`, `path()`, `query()`, `query_param()`, `headers()`, `body()`, `into_body()`, `text()`, `json::<T>()` |
| `Response` | `new()`, `text()`, `bytes()`, `json()`, `with_status()`, `with_header()`, `with_body()` |
| `http::OutboundRequest` | `get/post/put/patch/delete(url)`, `header()`, `body()`, `json()`, `timeout_ms()` |
| `http::send(req).await` | Buffer the response for `body()`, `into_body()`, `text()` or `json::<T>()` |
| `http::send_stream(req).await` | Inspect the upstream status and headers, then [forward the body](#stream-response) once (P3) |
| `http::send_all(reqs).await` | Send requests concurrently and return results in input order |
| `sleep_ms(ms).await` | Wait asynchronously |

```rust
use cell_sdk::http::{self, OutboundRequest};

let requests = vec![
    OutboundRequest::get("https://example.com/a").timeout_ms(3000),
    OutboundRequest::get("https://example.com/b").timeout_ms(3000),
];
let results = http::send_all(requests).await;
```

In native unit tests, drive the handler with `futures::executor::block_on` to check routes, validation and failure handling. Outbound calls on non-Wasm targets return `unsupported_target`. Test real outbound traffic under `cell dev`.

<a id="stream-response"></a>

### Forward an HTTP response without buffering the body

Use `http::send_stream` for a proxy or file download that can decide what to return from the upstream status and headers. It delivers a `StreamResponse` as soon as those are available. Check authorization before contacting the upstream. The example below uses a service-configured source and accepts a complete binary download.

```rust
use cell_sdk::http::{self, OutboundRequest};
use cell_sdk::{Request, Response};

async fn handle(_req: Request) -> Response {
    let Ok(url) = cell_sdk::config::require("DOWNLOAD_URL") else {
        return Response::text(503, "download not configured");
    };
    let upstream = match http::send_stream(OutboundRequest::get(url).timeout_ms(5000)).await {
        Ok(response) => response,
        Err(http::HttpError::Timeout(_)) => return Response::text(504, "upstream timed out"),
        Err(_) => return Response::text(502, "download unavailable"),
    };
    if upstream.status() != 200
        || upstream.headers().get("content-type") != Some("application/octet-stream")
    {
        return Response::text(502, "unexpected download");
    }
    upstream
        .forward(&["content-type", "content-length", "content-encoding", "etag"])
        .with_header("content-disposition", "attachment")
}

cell_sdk::export!(handle);
```

`forward` keeps the upstream status and only the named header fields. Names match case-insensitively and repeated values survive. Pass `&[]` to start with no upstream headers. Use `with_status`, `with_header` or `append_header` on the result. Select fields appropriate to the representation, especially its encoding. Keep cookies, credentials and private upstream errors out of the response. A selected `content-length` lets Cell reject a known oversized body before transmission. Cell controls downstream framing and omits upstream trailers.

A P3 `Response` owns a single-use body and no longer implements `Clone`. For a forwarded response, `is_streaming()` is true and `body()` has no buffered bytes. Dropping the response or replacing the body with `with_body` discards the stream. Inbound requests and outbound uploads still use buffered bytes. Use `request.into_body()` to move a request's bytes into an `OutboundRequest` without another allocation.

Use HTTP/1.1 or newer for streaming. Cell returns 505 for an HTTP/1.0 stream because a connection close alone cannot signal truncation reliably. A slow reader applies backpressure to the upstream.

On runtimes with separate transfer timing, `wall_ms` covers request preparation, Wasm execution, upstream headers and stream admission. A forwarded HTTP body then has up to 30 minutes by default. Waiting for data or for the client to read can time out sooner (10 seconds of inactivity by default). Progress does not reset the total transfer timer. The download keeps its concurrency slot until it completes or stops. Finish application work before returning the response. The transfer gives your handler no additional execution time or compute budget.

Earlier runtimes, including 0.8.0, apply `wall_ms` to the entire download. Check the runtime serving your Cell. Clients and proxies can also impose shorter timeouts. The local `cell invoke` command collects the response and defaults to a 30-second client timeout. Set `--timeout-ms` for a longer test or use a streaming HTTP client for large downloads.

An interruption, timeout, size violation or loss of usage authorization after headers terminates the transfer. Check for a clean end of the HTTP body and verify a digest when available before using or publishing the result. An initial 200 alone cannot prove completion. Use HTTP for large downloads. MCP collects a single tool result under the original `wall_ms` and `max_body_bytes` limits.

To exercise the kit example with a local fixture, start `cell dev --manifest-dir examples/fanout --outbound-allow-cidr 127.0.0.1/32`. Set `CURL_CONFIG` and `CELL_BASE` from the printed curl command, with no trailing slash on the base URL. Set `SOURCE_URL` to a loopback HTTP endpoint serving your fixture. Use a matching SDK, CLI and runtime with streaming support.

```sh
curl --config "$CURL_CONFIG" --fail --get "$CELL_BASE/download" \
  --data-urlencode "url=$SOURCE_URL" --output download.bin
```

<a id="managed-resources"></a>

## Configuration and persistent storage

Cell provides configuration, standard KV, capacity KV, Tables, Documents and Files. Use `cell_sdk` or the versioned WIT interface in a handler. Use `cell resource` or the Cell API for scripts, debugging and integration tests. Cell supplies the Space context and checks permissions. Read Variables and Secrets by key without duplicating names in `cell.json`. The same code works with local project data and a deployed Space.

`v0.12.0` includes `cell_sdk::config`, `cell_sdk::resources`, asynchronous WIT and `cell resource`. Start with the [working example](#resources-live). Later examples marked as pseudocode illustrate design choices. For exact signatures, use the SDK types for your version.

<a id="user-storage"></a>
<a id="workspace-storage"></a>

### Choose Space, User or Workspace for each resource

Use **Space** for shared data and application-authorized queries across accounts, **User** for one application account’s private data and **Workspace** for a team. A single handler can use all three. A Space holds trusted application code and its resources. A Realm manages application accounts and Workspaces. Each isolated partition belongs to one Space and Realm.

| Resource | Space (default) | User | Workspace |
| --- | --- | --- | --- |
| Standard KV | `resources::kv()` | `resources::user()?.kv()` | `resources::workspace()?.kv()` |
| Capacity KV | `resources::capacity()` | `resources::user()?.capacity()` | `resources::workspace()?.capacity()` |
| Files | `resources::files()` | `resources::user()?.files()` | `resources::workspace()?.files()` |
| Tables and Documents | `"data_scope":"space"` | `"data_scope":"user"` | `"data_scope":"workspace"` |

#### Try private data with Folio

Folio stores `folio/note`, `folio/shelf` and `folio/progress` using User KV. The host verifies the application session and selects the stable account ID. The same account can use different sign-in applications and switch teams without losing its private entries. A personal account works without joining a team. The family shelf uses Workspace KV at `folio/family`.

In `examples/folio`, set `REALM`, `ALICE` and `BOB` to three distinct UUIDs in both terminals. Use a fresh project for this test. The local CLI issues a temporary credential for each configured account. These credentials work only in that development session.

```sh
# Terminal 1
cell dev --realm "$REALM" --user "$ALICE" --user "$BOB"

# Terminal 2
cell invoke /note --user "$ALICE" -X PUT --body-json '{"text":"Night Flight"}'
cell invoke /note --user "$BOB"      # text is null
cell invoke /note --user "$ALICE"    # text is Night Flight
cell resource kv get --realm "$REALM" --user "$ALICE" --input - <<'JSON'
{"key":"folio/note"}
JSON
cell invoke /note --user "$ALICE" -X DELETE
```

To test family access, add `--workspace "$FAMILY"` to `cell dev` with a fourth UUID. Run `cell invoke /family --user "$ALICE" --workspace "$FAMILY"`. All configured test accounts share the configured memberships and role. Always select a local account with `--user` when testing a Workspace.

Disabling an account blocks access. Restoring the same account requires a valid session. Closing an account leaves its business data in place. Registering again creates a different account with its own partition. Plan retention and cleanup in the application. To erase private data while the account is active, delete the entries and files through their scoped handles before closing the account. Permanent deletion of the containing Space removes its resources.

#### Share data with Team Docs

```rust
use cell_sdk::resources::{self, Model};
use serde_json::Value;

async fn load_team() -> resources::Result<(Option<String>, Value)> {
    let text = resources::workspace()?.kv().get::<String>("team-docs/document").await?;
    let notes = resources::open(Model::Documents, "team_notes", None).await?;
    let page = notes.query(serde_json::json!({})).await?;
    Ok((text, page))
}
```

The caller sends an application session and chooses a team using `X-Cell-Workspace`. The host verifies membership on each request. Missing, frozen or revoked membership blocks Workspace data access. Never retry an authorization failure using a shared handle. The application decides what each role can do. Restrict edits to authorized users even when storage would accept them.

Select **Data scope** in **New table** or **New collection**, or set `data_scope` on `open_or_create`. Tables and collections have one immutable scope and share one definition across all accounts or teams. Manage the definition with the console or `cell resource` without a User or Workspace target. Open it by name in the handler and inspect `handle.data_scope()`. Records, business keys, indexes, counts, versions and references follow the definition. References, joins and transactions must stay in the same partition. For raw KV, capacity and file calls, add `"data_scope":"user"` or `"data_scope":"workspace"` to each operation's arguments, including each batch item's `body` and stream options. Guest arguments select only the scope. The host supplies the verified identity. Missing identity fails the operation. A User handle cannot select another account.

Use the same file handle scope for upload creation, completion and cancellation. Keep signed upload and download URLs private. They can remain usable for up to 15 minutes, until `expires_at`, even after account or membership access is revoked. Check permissions again before serving a new URL. A direct upload still needs an authorized completion call before publication. Use server-mediated streaming when every new download must check access.

For a local test, open `examples/team-docs` and choose four distinct UUIDs for `REALM`, `ALICE`, `NORTH` and `SOUTH`. In one terminal start a test member with access to two teams. In another terminal in the same directory, use the same IDs with `cell invoke`. These flags use a temporary local credential. They require no cloud session.

```sh
# Terminal 1
cell dev --realm "$REALM" --user "$ALICE" --workspace "$NORTH" --workspace "$SOUTH" --workspace-role editor

# Terminal 2
cell invoke /document --user "$ALICE" --workspace "$NORTH" -X PUT --body-json '{"text":"North only"}'
cell invoke /document --user "$ALICE" --workspace "$SOUTH"    # text is null in a new team
cell resource documents open_or_create --input - <<'JSON'
{"name":"team_notes","data_scope":"workspace","schema":{}}
JSON
cell resource kv get --realm "$REALM" --workspace "$NORTH" --input - <<'JSON'
{"key":"team-docs/document"}
JSON
```

#### Manage and migrate scoped data

For cloud management, run `cell resource users list --cloud --space <SPACE>` or `cell resource workspaces list --cloud --space <SPACE>` to find active targets. Use `--input -` with a JSON filter such as `{"query":"Alice","page_index":0,"page_size":10}`. Add `--cloud --space <SPACE>` to the local resource examples above. Select one target with `--realm` plus either `--user` or `--workspace`. The cloud API checks Space data permissions, the Realm binding and the active target on each access and audits scoped operations. Realm administration alone grants no access to business records.

Existing data keeps its original scope. A custom `user_id` or `workspace_id` column or key prefix has no automatic effect. For migration, pause writes, back up the source and create new definitions in the selected scope. Copy each account’s or team’s records and objects to its verified target, preserving a mapping for generated IDs and references. Compare per-target counts, contents and file checksums. Check that another account or team cannot read the same records. Switch the application only after validation. Keep the original data until rollback is no longer needed. Renaming, transferring or deleting a Workspace does not erase its business data.

<a id="resources-live"></a>

### Run the checkout example locally

`cell dev` includes storage and listens only on loopback. There is no additional service to install or cloud account to set up. Press Ctrl-C to end the session. Your local identity and data persist in the project's `.cell/resources/` directory. Keep it private. Before upgrading, stop the old session and back up that directory.

Install the toolkit, Rust toolchain and project dependencies. From the toolkit root, change to `examples/checkout` and run `cell dev`. In a second terminal in the same directory, run the following shell commands. They use test settings and require no payment service. If the matching CLI isn't on your PATH, replace `cell` with `../../bin/cell` or `..\..\bin\cell.ps1` in PowerShell.

```sh
cell resource config apply --input - <<'JSON'
{"items":[{"key":"PAYMENT_URL","value":"https://pay.example.invalid"},
          {"cell":"checkout","key":"PAYMENT_TOKEN","kind":"secret","value":"local-fixture"},
          {"cell":"checkout","key":"WELCOME_BANNER","value":""}]}
JSON
cell invoke /
cell invoke -X POST /views
cell resource kv get --input - <<'JSON'
{"key":"checkout/views"}
JSON
cell invoke -X POST /inventory
cell invoke -X POST /stream
```

The home page returns display settings only and preserves the empty banner. Each call to `/views` increments the same counter. `/inventory` opens or creates the inventory table and queries the first page. `/stream` writes and reads 1 MiB of test data in chunks.

Once the session is ready, scripts can populate data without calling the handler. `cell resource <RESOURCE> <ACTION> --input -` reads a JSON object on stdin. You can pass a filename instead. Omitting `--input` sends an empty object. From another directory, use `--manifest-dir` to select the running project. For binary content, use SDK streams or the HTTP endpoints below.

#### Run resource commands in the cloud

After [signing in and deploying](#cloud), specify `--cloud --space <SPACE>`. For example, with a private `checkout` Cell deployed in the `shop` Space, inspect its settings and list the Space's tables.

```sh
printf '%s' '{"cell":"checkout"}' | cell resource config list --cloud --space shop --input -
cell resource tables list --cloud --space shop
```

You can also create a Cell and set its secrets before the first deployment. Cloud operations check your current membership permissions on each request. Cells in one Space share tables, collections, KV and files by default. Choose [User or Workspace data scope](#user-storage) for private or team data. Deployment includes project settings from `cell.json` and leaves `.env` and `.cell/resources/` on your machine. Use a dedicated test Space for cloud writes and transactions. Without `--cloud`, resource commands connect only to the local project session.

#### Configure checkout and place orders

See [Environment variables and secrets](#environment) for local file selection and precedence. Each request receives one complete configuration snapshot. Cell-specific values override shared values. Call `config list` with `{}` for shared settings or `{"cell":"checkout"}` for Cell-specific entries only. Inspect both sources to determine the effective settings. Cell values win, including empty strings. Secret values are redacted.

`config apply` saves its `items` atomically. Each item can include `if_absent` or `if_version`. Omitting a value preserves it. Use `"delete":true` to remove an entry. To change its classification, supply `change_kind`, the new `kind` and a replacement string. Read settings with `config::get("KEY","default")` and `config::require("KEY")?`. Parse numbers and JSON in your application.

After the first call to `/inventory`, start with an empty inventory and place two orders. Each takes two units, leaving zero in stock. A third call to either order endpoint should roll back, keeping the order count at two. Before repeating the test, check for existing records. Inserting the same SKU twice causes a primary key conflict.

```sh
cell resource tables insert --input - <<'JSON'
{"name":"inventory","values":{"sku":"demo","qty":4,"title":"Sample","shop":"east"}}
JSON
cell invoke -X POST /order
cell invoke -X POST /order/transaction
cell --json resource transaction atomic --input - <<'JSON'
{"items":[{"resource":"tables","action":"get","body":{"name":"inventory","key":{"sku":"demo"}}},
          {"resource":"documents","action":"count","body":{"name":"orders"}}]}
JSON
```

Run `cell resource tables inspect --input -` with `{"name":"inventory"}` to get the schema and its version. `cell resource tables list` and `cell resource documents list_collections` page through the Space's catalogs by name, returning names, IDs and schema versions. `documents list` reads documents in a collection and requires data access.

Older clients can keep using the view returned on open, for example `{"table_id":"<TABLE_ID>","view":"<SCHEMA_VERSION>","key":{"sku":"demo"}}`. The `view` identifies the schema version. Use `if_version` for the record version when changing a row. With `--json`, a failed resource command exits nonzero and writes structured errors to stderr. On HTTP 412, review `data.current_version` if present before resubmitting.

#### Use resources from Rust

Add `cell-sdk` and `serde_json` to your crate. Keep the default `p3` and `json` features enabled. Native unit tests have no Wasm host, so `resources::call` returns `missing_component_host`. Test actual reads and writes in `cell dev` or a deployed Cell.

This function opens a table by name, inserts a row, updates it using the returned version and queries the remaining stock in SKU order. Choose a new SKU on each run or use an explicit upsert to avoid duplicate keys.

```rust
use cell_sdk::resources::{self, Model};
use serde_json::{json, Value};

async fn receive(sku: &str) -> resources::Result<Value> {
    let schema = json!({
        "fields":{"sku":{"type":"string"},"qty":{"type":"integer","required":true}},
        "primary":["sku"]
    });
    let stock = resources::open(Model::Tables, "inventory", Some(&schema)).await?;
    let row = stock.call("insert", json!({"values":{"sku":sku,"qty":2}})).await?;
    stock.call("update", json!({
        "id":row["id"], "if_version":row["version"],
        "changes":{"qty":3}
    })).await?;
    stock.call("query", json!({
        "filter":[{"field":"qty","op":"gte","value":1}],
        "pos":{"page_index":0,"page_size":20,"order_by":["sku.asc"]}
    })).await
}
```

`resources::open(model, name, None)` opens an existing resource. Passing `Some(&schema)` creates it if missing. Implement `resources::TableModel` with `NAME` and `schema()` to call `open_table::<T>()` or `open_or_create_table::<T>()`. See `examples/checkout`.

A handle keeps the resource model and identity. `handle.call(action, json!(...))` supplies the target and, for Tables, the schema view. With `resources::call(Model::Tables, action, &params)` or a tool request, include `name` or the identity from the handle in the parameters. A table and a collection can share a name. Guest code cannot switch Spaces.

In WIT package `cell:platform@1.0.0`, the `application` world imports `resources`. Its asynchronous `call` takes a model, action and JSON text. For direct bindings, call `require-user` before using User handles and `require-workspace` before using Workspace handles. Both calls check the current request and leave the default scope unchanged. Encode arguments as a JSON object. The reply preserves `status`, `request-id` and `json`. SDK storage calls run in the guest instance.

| Resource or operation | Input and result |
| --- | --- |
| `kv` and `capacity` | Use `key` for `get`, `set` and `delete`. Include `value` for `set` and a positive `ttl_seconds` for expiry. For `list`, pass `prefix` and `page_size`, then pass a nonempty `next` unchanged as `after`. Capacity listings can include expired keys. Use `read_stream` above 2 MiB because a direct `get` returns 413. |
| `kv` | Also supports `get_entry`, `incr` with `delta`, `delete_if_version` and the options `if_absent`, `if_version` and `keep_ttl`. With `resources::kv().get::<Value>(key).await?`, `None` means missing and `Some(Value::Null)` means stored JSON null. |
| `tables` and `documents` | Use `name` with `open`, `open_or_create` and `inspect`. Supply `schema` for creation. Declare table `fields` and use one to four columns for `primary` and each index's `fields`. A document index can use `{"indexes":[{"name":"by_tag","paths":[["tags"]],"multi":true}]}`. Use `id` with `get`, `delete` and `delete_if_version`. The last also requires `if_version`. |
| `tables` | `insert` takes `values`. `get` and `update` can also use a business `key` object. Supply `changes` or `increment` for updates. `filter` supports `eq/ne/lt/lte/gt/gte`. With `required: true`, zero matches roll back the operation. For `upsert`, provide `conflict_target` (such as `primary`), `values` and `changes`. `query` and `count` accept `filter`. Declare a reference with `{"type":"reference","table":"customers"}` and use `"joins":[{"field":"customer","as":"buyer"}]` to follow it. |
| `documents` | `insert` takes `value`. `put` takes `id` and a complete `value`. For `update`, send `id`, `if_version` and `patch`. Put `set` and `remove` alongside `patch`, as in `{"name":"orders","id":"<ID>","if_version":"<VERSION>","patch":{"qty":3},"set":[{"path":["meta","tag"],"value":null}],"remove":[["draft"]]}`. A `set` inside `patch` is a normal property. `find` and `count` accept `"filter":[{"path":["subject"],"op":"eq","value":"hello"}]`. `list` uses stable ordering by default. |
| Pagination and types | `pos.page_index` starts at 0. `page_size` ranges from 1 to 1000 and defaults to 50. `order_by` lists fields and directions in priority order. Standard pages include `total_items` and `total_pages`. A top-level `no_total: true` on a table query replaces the totals with `has_more`. Send exact decimal strings and RFC 3339 timestamps with an offset. |
| `batch` and `transaction` | `resources::batch(&items)` returns individual results. `resources::atomic(&items)` commits everything or rolls it all back. One item might be `{"resource":"tables","action":"get","body":{"name":"inventory","key":{"sku":"A"}}}`. Atomic and interactive transactions combine CRUD, queries and counts for Tables and Documents. Schema changes, KV and Files are outside their scope. For an interactive transaction, call `resources::Transaction::begin().await?`, use `step(resource,action,body)` and finish with `commit` or `rollback`. |
| `files` | Use `path` for `stat`, `delete` and `presign_read`. Add `if_version` for `delete_if_version`. Generate and retain a fresh UUID as `upload_id` before `create_upload`. Supply `path` and `upload_id` plus optional `size`, `content_type` and `if_version`. PUT the bytes to `url`, then call `complete_upload` with the same `upload_id`. Check `status` after a disconnect. Repeating confirmation returns the original result. Cancel with `abort_upload`. Use `prefix` and `after` for `list`. |

#### Change a schema without losing data

1. Read the current `version` with `inspect`. Send `name`, `expected_version` and `changes` to `plan`, for example `{"name":"inventory","expected_version":"<VERSION>","changes":{"rename":{"qty":"available"}}}`.
2. Add a field with `"fields":{"note":{"type":"string"}}`. For a required field on existing rows, supply `required` and `default`. Omitting a field preserves it. Use `retire` for explicit retirement. Check affected versions in `view_impact` and include them in `exit_views` only after old callers have stopped. Replan the change. Logical retirement retains data. Back up the data before using `cleanup` to remove it physically.
3. Check `compatible`, `issues` and the expected backfill. Save the plan's `submission_id` and pass the plan to `apply`.
4. If the response is lost, call `status` with the name and original `submission_id`. Use `resume` for `building`. Diagnose `failed` before retrying. Only `ready` confirms activation.
5. On a version conflict, inspect the current schema and review the differences. Reopen the resource for new calls. Existing handles keep their original views until those views exit or become invalid.

#### Stream data and build tools

`resources::write_stream(Model::Files, json!({"path":"reports/a","upload_id":operation_id}))` returns a writer. Await `send(&bytes).await` for each chunk before sending the next, then call `finish().await`. Dropping an unfinished writer cancels the stream. Use `resources::read_stream(Model::Files,json!({"path":"reports/a"}))` and `next_chunk().await` to read. For capacity KV, use `Model::Capacity` and `key`. Check the outcome of interrupted writes before attempting them again, including direct uploads.

Management data routes start with `/_cell/resources/v2` locally and `/spaces/{space_id}/resources/v2` in the cloud. Append `/{resource}/{action}` for shared data or structural changes. Append `/users/{realm_id}/{user_id}/{resource}/{action}` or `/workspaces/{realm_id}/{workspace_id}/{resource}/{action}` for one target. The cloud directories at `/users/list` and `/workspaces/list` accept a POST with optional `realm_id`, the matching `user_id` or `workspace_id`, `query` and top-level pagination fields. Append `/config/{action}` for configuration. Prefer the CLI for session access.

- Ordinary operations accept JSON via POST.
- POST `read_stream` with JSON to receive raw bytes.
- PUT `write_stream` with query parameters and a raw byte body. JSON CLI commands don't forward binary streams.

For failures, inspect `status`, `name`, `message`, `data` and the request ID. A 404 can indicate a missing resource. A 409 signals a conflict and a 412 signals a version mismatch. If you receive `outcome_unknown`, check the original result.

| Task | Guide |
| --- | --- |
| Choose a storage model | [Resource selection](#resource-selection) |
| Implement orders, TTL, snapshots, document edits, uploads, configuration and migrations | [Nine examples and expected results](#resource-examples) |
| Declare a table name, composite key or index in Rust | [Table models](#table-model) |
| Filter by four columns, join three tables or skip totals | [Order and line item queries](#tables-query-example) |
| Use WIT, local tools, errors and streams | [SDK, WIT and Cell API](#resource-interfaces) |
| Generate and verify code with a coding agent | [Check the target version](#resource-code-generation) |

**Cells in a Space trust one another and share data by default.** If `checkout` writes orders, KV entries, documents and invoice files, `reports` in the same Space can read and write them by table name, key, collection name or path. Adding a Cell requires no per-resource bindings, storage keys or grants.

Use separate Spaces for mutually untrusted code. Use User data scope for private application accounts and Workspace data scope for teams. The host determines the Space independently of request parameters. The application must still authorize each user to access an order or download an invoice.

```rust
// Pseudocode. See the working example above for v0.12.0 signatures.
use cell_sdk::{config, kv, tables, documents, files};

let state = kv::standard();
let snapshots = kv::object();
let orders = tables::open::<Order>().await?;                 // Open the table named by Order.
let profiles = documents::open_or_create("profiles").await?; // Create if missing.
let logo = files::stat("branding/logo.svg").await?;
```

For both tables and collections, `open` requires an existing resource. `open_or_create` reuses a compatible resource or creates a missing one if the declaration is sufficient. These method names illustrate the two operations.

`snapshots` is a local variable. Table and collection names identify resources in your application. The platform resolves internal IDs and keeps them in handles. The two KV stores have independent key spaces, as do table and collection names. You can save row and document IDs. Those IDs don't grant access to the original data from another Space.

<a id="resource-selection"></a>

### Choose a resource

| Resource | Purpose | Examples | Key behavior |
| --- | --- | --- | --- |
| Variables | Change settings independently of releases | Feature flags, upstream URLs, thresholds | Each request sees a complete snapshot. Best for infrequent changes. |
| Secrets | Control access to sensitive values | Payment keys, external API tokens | Management and value access have separate permissions. Cell manages encryption and key rotation. |
| Standard KV | Update small values by key | Caches, counters, short-lived markers | Atomic operations on one key, conditional writes and TTL. |
| Capacity KV | Store large objects and snapshots | JSON exports, computation results, archives | Whole-value or streaming replacement, second-level expiry and relaxed listings. No conditional writes or increments. |
| Tables | Enforce structure and relationships | Orders, inventory, users, ledger entries | Schemas, unique keys, references, joins, exact values and transactions. |
| Documents | Query and edit flexible JSON | Preferences, drafts, third-party payloads | Literal keys, path queries, atomic patches and selective indexing. |
| Files | Track files by path through upload and publication | Images, attachments, downloadable reports, direct uploads | Streams, metadata, conditional publication, repeatable confirmation and recovery. |

Use capacity KV for large JSON that you read and write as a whole. Use Documents if you frequently query or edit internal paths. For filenames, upload sessions and controlled downloads, choose Files. Enforce unique emails, order numbers and referential integrity in Tables. A client-side lookup followed by a write leaves a race.

<a id="config-by-key"></a>

### Read Variables and Secrets by key

Configuration suits settings read by many requests and changed infrequently by administrators or authorized tools. Both Variables and Secrets store strings. The host injects a complete snapshot into the Cell's isolated WASI environment. The SDK's `config` module reads standard environment variables. Once you configure a key for a Space or Cell, you can use it without repeating its name or classification in `cell.json`.

Each refresh loads shared and Cell-specific values from one snapshot and switches the merged configuration as a unit. Each request sees a single version. New and dynamically selected keys work after a full refresh without repackaging or redeploying. The host reports authorization, loading, decryption and environment setup failures separately from missing keys. SDK reads use the same values as direct environment access without extra WIT or remote requests.

| SDK call | Behavior |
| --- | --- |
| `config::get(key, default) -> String` | Returns the default only for a missing key. Leaves stored configuration unchanged. |
| `config::require(key) -> Result<String, config::Missing>` | Reports a missing key by name without exposing secret values. |

Both preserve empty strings. `require` checks presence only. Validate format, ranges and nonempty values in your application. `get` returns a `String` directly.

```rust
use cell_sdk::config;
let payment_url = config::require("PAYMENT_URL")?;
let payment_token = config::require("PAYMENT_TOKEN")?;
let banner = config::get("WELCOME_BANNER", "Welcome");
let timeout_ms: u64 = config::get("TIMEOUT_MS", "3000").parse()?;
// Pass the token to the payment client. Keep it out of responses, logs and public descriptions.
```

Use Variables for ordinary settings and Secrets for sensitive data. Set secrets through Cell management tools. Keep only the key names in source and examples. Encode numbers, booleans and JSON as strings. A malformed `TIMEOUT_MS` fails parsing even when a default exists.

A Cell can override a shared `PAYMENT_URL`. The host merges only that Cell's entries with the Space's shared values. A stored empty string takes precedence. The application gets the complete version for that request.

| Change | Result |
| --- | --- |
| Omit a value in an update | Preserve its value and classification. |
| Save an empty string | Override any inherited value with an empty string. |
| Save the text `"null"` | Store the four characters `null`. |
| Submit JSON null, a number, boolean, object or array | Reject the input. Encode the value explicitly as a string. |
| Delete a configuration entry | Remove it from that source and reevaluate inheritance. |
| Update a URL and secret in one batch | Commit or reject the entire batch. |
| Save successfully | The change is durable. Check separately which version each running instance has loaded. |

To rotate a shared `PAYMENT_URL` together with a Cell-specific `PAYMENT_TOKEN`, update both sources in one batch. After the switch, new requests use both new values and in-flight requests keep both old values.

The host reports refresh failures. It can reuse the last complete snapshot only during a transient failure while the Space, target and configuration sources remain valid. The deadline for emergency revocation and retirement of old secrets is unspecified. Cell handles storage encryption, key wrapping and platform access credentials. If your application needs end-to-end encryption, define its requirements separately and use established encryption libraries.

When `WELCOME_BANNER` is missing, the example returns `Welcome`. Saving an empty string returns an empty string. Deleting a Cell override reveals the shared value if available. With no inherited value, `get` uses its default and `require` reports a missing key. Never save a masked secret placeholder as its value. Local and cloud settings follow the same rules. See the [configuration walkthrough](#config-local-cloud-example).

### Standard KV

Choose standard KV for independently updated values. A prefix such as `jobs/job-42/` helps list related keys without creating a container or permission boundary. Use atomic `incr` for counters. A read, increment and overwrite can lose concurrent updates.

```rust
// Pseudocode
let state = kv::standard();
state.set("jobs/job-42/status", &"running").await?;
let total = state.incr("metrics/exports_started", 1).await?;
let old = state.get_entry::<JobState>("jobs/job-42").await?;
if let Some(old) = old {
    state.set_if_version("jobs/job-42", &next, old.version).await?;
}
```

Use conditional creation to write only when absent and an expected version to update what you read. Ordinary `set` replaces the whole value. Versions are opaque and change even for a write of the same value or a TTL change. On conflict, reevaluate the state before retrying.

For nullable text, `resources::kv().get::<Option<String>>(key).await?` returns `None` for a missing key, `Some(None)` for stored JSON null and `Some(Some(text))` for text. A type mismatch produces a decoding error. Use `get_entry` when you also need the version.

Expired entries disappear from reads and listings even if physical cleanup runs later. TTL provides no event notification. Avoid tying entitlements or inventory changes to physical deletion. Ordinary batches do not provide transactions.

An in-progress marker reduces duplicate work but can expire, and a payment may succeed even if its response is lost. For financial operations, keep an operation ID, use the provider's idempotency support and retain a verifiable record. See [Orders](#orders).

### Capacity KV

Store complete results under keys such as `reports/2026-12-12/sales.json`. Ordinary and streaming operations access the same bytes. Each overwrite can specify a TTL in seconds. Omitting it clears any previous deadline. The last complete write to take effect wins. Include a run ID in the key to keep separate results.

**TTL starts when a large upload is initialized.** With `ttl_seconds(3600)`, an upload started at 10:00 and completed at 10:20 expires at 11:00. Pauses and retries count against the hour. Completion at or after 11:00 leaves the key immediately unreadable, even if a listing still shows it.

```rust
// Pseudocode. Keep the snapshot for an hour from upload initialization.
let objects = kv::object();
let key = "reports/run-42.json";
objects.write_stream(key, source, ttl_seconds(3600)).await?;
if let Some(stream) = objects.read_stream(key).await? {
    consume_with_backpressure(stream, consumer).await?;
}
```

- **Reads respect the expiry second.** From that second, `get`, `read_stream` and `stat` report a missing key. Use `stat` to inspect size and optional expiry without reading the body. Streaming supports backpressure without loading a complete byte array or JSON tree.
- **Listings return candidates.** Cloud cleanup runs asynchronously by day, and local cleanup may also lag. `list` pages through keys and summaries by prefix and can include expired objects. Read each key to confirm availability. Even if all reads fail to find data on a page, check the continuation token.
- **Writes replace whole objects.** Capacity KV has no service version, conditional creation, versioned overwrite or conditional deletion. Use standard KV for conditional updates to small values or Files for concurrent file edits.

If a write disconnects, the outcome can remain unknown. Later absence or a different value doesn't prove the write failed. For durable upload sessions with recoverable results, choose Files.

### Tables

Use Tables for structured data with uniqueness or relationship constraints. Reuse compatible schemas. Review differences and apply explicit changes when the model changes. Routine CRUD leaves the schema intact.

<a id="table-model"></a>

#### Declare table names and constraints in Rust

Several shops can share one order table. The `#[table]` macros and typed queries below are **pseudocode**. In v0.12.0, implement `resources::TableModel` with `NAME` and `schema()` to declare the logical table name and JSON schema. See the [working example](#resources-live) and `examples/checkout`.

Each index, primary key or unique key can contain **one to four fields**, compared in declaration order. The table itself can have more fields. An empty or five-column key fails creation or migration and leaves an existing definition in effect.

```rust
// Pseudocode
#[derive(Table)]
#[table(name = "customers")]
struct Customer {
    #[primary_key]
    id: String,
    #[unique]
    email: String,
    name: String,
}

#[derive(Table)]
#[table(name = "orders")]
#[unique(shop_id, order_no)]
#[index(status, amount)]
#[index(customer, created_at)]
struct Order {
    #[primary_key]
    id: String,

    shop_id: String,
    order_no: String,
    customer: Ref<Customer>,
    status: String,
    amount: Decimal,
    created_at: DateTime<Utc>,
}

#[derive(Table)]
#[table(name = "order_items")]
#[unique(order_ref, line_no)]
struct OrderItem {
    #[primary_key]
    id: String,
    order_ref: Ref<Order>,
    line_no: i32,
    product: String,
}

// During setup, create any missing tables explicitly.
let customers = tables::open_or_create::<Customer>().await?;
let orders = tables::open_or_create::<Order>().await?;
let items = tables::open_or_create::<OrderItem>().await?;
```

In a handler, `let orders = tables::open::<Order>().await?;` opens only an existing table. The host supplies the Space. An explicit table name survives renaming the Rust struct.

| Declaration | Effect |
| --- | --- |
| `#[primary_key]` | Look up, update or delete an order by its business key `id`. |
| `#[unique(shop_id, order_no)]` | Each shop can use an order number once. Different shops can reuse it. |
| `#[index(status, amount)]` | Filter by status and an amount range, including ties. |
| `#[index(customer, created_at)]` | Find recent orders for a customer, even when several share a timestamp. |
| `Ref<Customer>` | Construct a reference from a customer record. The server checks ownership and existence. |

<a id="tables-query-example"></a>

#### Query customers through orders and orders through line items

**Write a reference.** In this pseudocode, look up the customer with key `c-1`, handle a missing customer and use the returned record to create a reference.

```rust
let customer = customers.get("c-1").await?.ok_or(CustomerMissing)?;
let customer_ref = customer.reference();
let order = Order {
    id: "o-42".into(),
    shop_id: "shop-1".into(),
    order_no: "web-0042".into(),
    customer: customer_ref.clone(),
    status: "paid".into(),
    amount: decimal("199.90")?,
    created_at: utc("2026-12-12T08:00:00Z")?,
};
orders.insert(&order).await?;
```

The reference remains valid if the customer’s business key changes. The server enforces ownership, existence and deletion constraints. Use exact decimals for money and timestamps with explicit offsets normalized to UTC. Send only the fields you intend to change. Omission and explicit null have different meanings.

**Upsert by composite key.** If the same order number in the same shop should update status and amount, replace the previous `insert` with this operation. A conflict preserves the original record identity and other fields. Include the shop in lookups too.

```rust
orders.upsert(&order)
    .on_conflict(["shop_id", "order_no"])
    .update(["status", "amount"])
    .await?;

let saved = orders.query()
    .eq("shop_id", "shop-1")
    .eq("order_no", "web-0042")
    .first().await?;
```

**Filter by amount.** Use the `(status, amount)` index to find paid orders from 100 through 500, inclusive.

```rust
let paid = orders.query()
    .eq("status", "paid")
    .gte("amount", decimal("100")?)
    .lte("amount", decimal("500")?)
    .order_by("amount", Desc)
    .page_without_total(0, 20).await?;
```

**Filter by four columns and join the customer.** If you frequently look up recent orders by shop, customer and status, add `#[index(shop_id, customer, status, created_at)]` to `Order`. For an existing table, [apply the schema change](#evolution) and wait for the index to become ready. Match the first three columns exactly and use the last for time ranges and sorting. Each index adds maintenance work, so choose indexes based on real queries.

```rust
let since = utc("2026-12-01T00:00:00Z")?;
let recent = || orders.query()
    .eq("shop_id", "shop-1")
    .eq("customer", customer_ref.clone())
    .eq("status", "paid")
    .gte("created_at", since)
    .join("customer")
    .select(["order_no", "amount", "customer.name"])
    .order_by("created_at", Desc);

// Use a standard page when the UI displays totals.
let page = recent().page(0, 20).await?;
println!("{} items on {} pages", page.total_items, page.total_pages);

// For a Load more button, use this instead of the standard page.
let first = recent().page_without_total(0, 20).await?;
show(first.items);
if first.has_more {
    let next = recent().page_without_total(1, 20).await?;
    show(next.items);
}
```

**Fetch each line item with its order and customer.** After the initial `insert` succeeds, retrieve the order by its business key `o-42` and use its reference to create three line items.

```rust
let order = orders.get("o-42").await?.ok_or(OrderMissing)?;
for (line_no, product) in [(1, "Keyboard"), (2, "Mouse"), (3, "Mouse pad")] {
    items.insert(&OrderItem {
        id: format!("o-42-{line_no}"),
        order_ref: order.reference(),
        line_no,
        product: product.into(),
    }).await?;
}
```

Filter on shop `shop-1` and order number `web-0042` together. The server follows each item’s order reference and then the order’s customer reference. The application sends one query per page.

```rust
let lines = |page_index| items.query()
    .join("order_ref")
    .join("order_ref.customer")
    .eq("order_ref.shop_id", "shop-1")
    .eq("order_ref.order_no", "web-0042")
    .select(["line_no", "product", "order_ref.order_no",
             "order_ref.customer.name"])
    .order_by("line_no", Asc)
    .page_without_total(page_index, 2);

let first = lines(0).await?;  // Items 1 and 2, has_more = true
let last  = lines(1).await?;  // Item 3, has_more = false
```

Pages start at 0. Both modes return `items`, `page_index` and `page_size`. A join pages over the expanded rows, giving three rows across two standard pages here. Without totals, the only extra field is `has_more`. It is false even when the last page is full. With just two items, stop after page zero. Follow the flag instead of guessing from row counts. A failed request is an error, never an end marker. For a separate count, use `count` with matching filters.

The server breaks ties consistently. Rows and totals, or rows and the continuation flag, come from the same snapshot within each request. Data can change between requests. Skipping totals still incurs the cost of filtering, joins, sorting and skipping earlier pages.

For changes that must commit together, use a supported atomic batch or transaction. Keep interactive transactions short. Handle user prompts, external payments and large uploads outside the transaction. Check the supported Tables and Documents operations before combining them.

Express a rename explicitly as `old_name -> new_name` to preserve field identity. Removing a field from a model leaves the stored field intact. Check indexes, unique keys, references and compatible views before retirement. A retired field name remains reserved in that table. Rolling back code cannot restore cleaned-up data. See [Schema evolution](#evolution).

### Documents

Use Documents to query, sort and edit JSON by path. Field names, values and nesting are preserved. Formatting and object key order can change. Unsupported input returns an error. Use a collection name and the document ID and version returned by the service. Index only the paths you query. Other fields can still be stored.

```json
{
  "status": "draft",
  "customer": {"id": "c-1", "name": "Lin"},
  "total": "199.90",
  "notes": "Call before shipping",
  "vendor.code": "A17"
}
```

Use `["customer", "id"]` for nested `customer.id` and `["vendor.code"]` for the literal key containing a dot. Choose the comparison type in your schema or query. Here `total` is a JSON string and sorts as text. Use Tables for orders that need numeric constraints on amounts.

A `patch` updates top-level properties. Setting `customer` to `{"name":"Qin"}` replaces the entire nested object, including its ID. To keep the ID and other properties, set the path `["customer","name"]` atomically. Null is a value. To remove a field, use an explicit removal. Patching a missing document does not create it.

Different documents can be updated concurrently. Supply the expected version to detect competing edits on the same document. For frequently updated summaries, consider independent documents or a summary you can rebuild. Small patches and fewer indexes reduce overhead, though updating a large JSON body still takes work.

For arrays, distinguish one element satisfying both conditions from separate elements independently satisfying each condition. Use supported same-element expressions. Multivalue indexes return each document once in results and counts.

### Files

Files use logical paths such as `invoices/order-42.pdf`. Work with paths, metadata, versions, upload operations and their results. A path prefix grants no access. Check permissions on the corresponding order or user in the application.

Stream small or generated content directly. For large browser uploads, start a direct upload through the SDK or Cell API, send the bytes to the returned temporary URL, then publish with the original `upload_id`. Treat the URL as a credential. Use it unchanged and keep it out of logs.

Starting an upload captures the current path version or its absence. Publication succeeds only if that state still matches. On conflict, check the current version and explicitly start a new operation if replacement is intended. Transferring all bytes alone does not publish the file.

Confirming again with the original ID returns the original result, even if the path has since changed. After a disconnect, retain the ID and check the outcome before uploading again. Canceling does not undo a completed publication. Ending a request leaves durable upload sessions intact. See [Concurrent uploads](#file-upload).

### Combine resources

Choose one authoritative source for each fact. For example, keep orders in Tables, flexible notes in Documents, PDFs in Files and rebuildable task progress in standard KV. Give each copy a clear purpose and source for rebuilding. Keep the payment status in one place.

File uploads, external payments and database transactions commit independently. Use verifiable operation IDs, explicit intermediate states and recovery paths. Define which steps must be atomic and how your application handles uncertain results.

<a id="resource-examples"></a>

## Resource examples and design patterns

The nine examples below describe application behavior. The pseudocode illustrates the operations and their order. For the exact SDK types and supported calls, see the [runnable checkout example](#resources-live).

### 1. Choose a resource for each part of an application

Consider a store that takes orders and generates reports.

| Data | Resource | Why |
| --- | --- | --- |
| Payment endpoint and token | Variable and Secret | Read both from one configuration snapshot. Keep the token out of responses and logs. |
| Customers, orders and stock | Tables | Enforce unique order numbers, customer references and conditional stock updates. |
| Customer surveys and preferences | Documents | Preserve the original JSON and index the paths you query. |
| Progress of a report job | Standard KV | Rebuild progress if needed. Use a TTL to expire it. |
| Complete report snapshots | Capacity KV | Read a result by key, either in full or as a stream. |
| Invoices in PDF format | Files | Publish and download files by path and recover interrupted uploads. |

All of these resources belong to the current Space. The application defines its own keys, such as `order-42`, independently of any internal Space, table or collection ID. Cells in the same Space can share order data. Each application checks whether the user may access a particular order.

<a id="orders"></a>

### 2. Prevent duplicate orders and overselling

In this single-store example, `Inventory` maps to `inventory` and `CheckoutOrder` maps to `checkout_orders`. Order numbers are unique across the entire table. The [multi-store example](#table-model) uses the combination of store and order number instead.

```text
customers: id (primary key), email (unique)
inventory: sku (primary key), available (integer)
checkout_orders: id (primary key), order_no (unique), customer_ref (reference to a customers record),
                 sku, quantity, total (decimal), status
```

A customer with key `c-1` places order `web-0042` for two units of SKU `book`, with a total of `"199.90"`. There are five units in stock. Look up the customer by key and construct `customer_ref` from the record the SDK returns. If the customer is missing, return an application error. Commit the stock change and the order as a single transaction. A regular `insert_many` call cannot provide this guarantee.

```rust
// Pseudocode. Check which operations your SDK supports in an atomic batch.
let inventory = tables::open::<Inventory>().await?;
let orders = tables::open::<CheckoutOrder>().await?;

let result = tables::atomic_batch([
    inventory
        .update_if("book", ge("available", 2), decrement("available", 2))
        .require_match(),
    orders.insert(new_order),
]).await?;
```

Here `require_match()` means the stock update must affect a row. The service checks that at least two units remain and deducts two in one atomic operation. If stock is insufficient or the SKU is missing, the entire batch rolls back. If your decision depends on a prior read, use a protected read in an interactive transaction or an equivalent check to avoid committing against stale stock.

| Test | Expected result |
| --- | --- |
| Submit one valid order | Three units remain and one order exists. |
| Repeat the same order number | The unique constraint fails and the second stock change rolls back. |
| Request more than the remaining stock | The entire batch fails. No order succeeds without a stock deduction. |
| Reset stock to two. Submit two concurrent orders for two units each with different order numbers. | One order succeeds and stock reaches zero. The failed order leaves no record, index entry, unique key or reference. |
| Insert the order first, then require a deduction for a missing SKU | The update matches zero rows. The entire batch rolls back, including the insert. |
| Reference a missing customer | The batch fails without leaving a dangling reference. |
| Lose the commit response | Keep the outcome unconfirmed and look up the order number before retrying. |

When an order exists, compare its customer, items and other key request fields with the original request. A single lookup that finds nothing can race with a commit still in progress. A safe retry here reuses the same order number, relies on the unique constraint and rolls back the whole batch on conflict. If the application can delete or reuse order numbers, provide another way to verify the original operation. Only APIs that explicitly support replay can return the original result.

Call the payment provider outside the transaction. Use the order or payment operation ID as the provider's idempotency key and store a verifiable payment state in Tables. A short-lived standard KV marker can save work. After expiry or a disconnect, reconcile the order and payment records with the provider's result. A local transaction cannot make the external charge atomic.

### 3. Count events and create expiring markers

```rust
// Pseudocode.
let state = kv::standard();
let count = state.incr("metrics/export_started", 1).await?;
let created = state.set_if_absent(
    "jobs/run-42/worker", &worker_id, ttl_seconds(300)
).await?;
```

If two requests each add one to a missing counter, the final count is two. The service performs the increment atomically. If two workers try to create the same marker, only one succeeds. A worker can create it again after it expires. This example chooses 300 seconds for the job.

A worker can outlive its marker. A TTL alone cannot prevent that worker from acting after a new worker takes over. For effects that must happen only once, check the current operation ID and state before acting.

| Operation | Result |
| --- | --- |
| Store JSON `null` | `get_entry` returns an entry with `value=null` and a version. |
| Read a missing or expired key | `get_entry` reports no entry. |
| Update version `a` successfully | The service returns version `b`. |
| Write again using `a` | The condition fails and `b` remains current. |
| Write the same value or change the TTL | The service returns a new version. |

### 4. Stream large snapshots and follow pagination

Save the full JSON output of a computation, then process the reports still available under `reports/`.

```rust
// Pseudocode. Stream the JSON encoder's output rather than building one large array.
let objects = kv::object();
objects.write_stream("reports/run-42.json", encoded_rows, ttl_seconds(3600)).await?;

let mut cursor = None;
loop {
    let page = objects.list("reports/", cursor).await?;
    for candidate in page.items {
        // Skip expired or deleted keys. Propagate access errors, timeouts and other failures.
        if let Some(stream) = objects.read_stream(&candidate.key).await? {
            consume_with_backpressure(stream, &mut consumer).await?;
        }
    }
    match page.next_cursor {
        Some(next) => cursor = Some(next),
        None => break,
    }
}
```

The names `cursor` and `next_cursor` are illustrative. Listing returns candidate keys without downloading their values or checking each expiry time. Use `read_stream` to process each report or `objects.stat(key)` for metadata on one key.

Suppose both keys on the first page have expired and still appear in the list. Both reads report missing entries. Follow the cursor anyway to reach valid reports on the second page. Stop only at the explicit end signal. Pages may reflect changes made while you iterate.

If a write disconnects, a subsequent missing key is inconclusive. The write may have succeeded before the key expired or someone deleted it. Keep the outcome unconfirmed or provide application-level verification. Use Files when you need to recover the original publication receipt.

### 5. Edit JSON documents by path

Start with this document in the `drafts` collection.

```json
{"status":"draft","customer":{"id":"c-1","name":"Lin"},"total":199.9,"notes":"first","vendor.code":"A17"}
```

Define a text projection on `status` and a composite projection on `["customer","id"]` (text) and `["total"]` (number). The number here illustrates JSON comparisons. For exact currency calculations, use a decimal representation.

```rust
// Pseudocode. Choose set or remove explicitly for each patch.
let drafts = documents::open("drafts").await?;
let Some(old) = drafts.get(document_id).await? else {
    return document_not_found();
};
let saved = drafts.patch(
    document_id,
    set_fields({"notes": "second"}),
    expected_version(old.version),
).await?;
```

The service returns a new version with updated notes and preserves the other top-level fields. It keeps the document and query results consistent. Changes to `notes` or `customer.name` leave both projections alone. A change to `customer.id` or `total` updates the composite projection. The application only sends the patch.

| Operation | Result |
| --- | --- |
| Set `notes=null` | The field exists with a null value. |
| Remove `notes` | The field is absent. |
| Set `customer={"name":"Qin"}` | The entire object is replaced, so `id` disappears. |
| Use `set_path` to set `["customer","name"]` to `"Qin"` | Only the name changes. The ID stays intact. |
| Use `remove_path` on `["customer","name"]` | Only the name disappears. The ID stays intact. |
| Patch a missing document ID | The service reports a missing document without creating one. |
| Supply a stale version | The entire patch fails with a conflict. |

To edit only the nested name, specify the path. Include the expected version if the edit depends on what you last saw.

```rust
// Pseudocode. Reuse the version returned by the previous save.
drafts.patch(
    document_id,
    set_path(["customer", "name"], "Qin"),
    expected_version(saved.version),
).await?;
```

On conflict, compare the current document with the intended change before deciding how to proceed.

Use `["vendor.code"]` for the literal key containing a dot and `["customer","id"]` for a nested key. A string such as `"199.90"` has a different type from the number `199.9`. To match an item where both `sku=A` and `quantity>2`, use a supported same-element predicate. Two separate existence tests can match different array elements.

<a id="file-upload"></a>

### 6. Recover concurrent uploads to the same path

Assume `branding/logo.svg` is at version `v10`. The version numbers below are labels for this example. Real versions are opaque.

```rust
// Pseudocode. The handle identifies a durable operation across requests.
let upload = files::create_upload("branding/logo.svg", metadata).await?;
// Give only the scoped transfer capability to an authorized client.
transfer_to_authorized_target(upload.transfer, content).await?;
let published = files::complete_upload(upload.handle).await?;
```

```mermaid
sequenceDiagram
    participant A as Upload A
    participant B as Upload B
    participant P as Cell Files
    A->>P: Start A against v10
    B->>P: Start B against v10
    B->>P: Complete B after transferring bytes
    Note over P: Publish v11 and record B's result
    P--xB: Success response lost
    A->>P: Complete A
    P-->>A: Conflict, current version v11
    B->>P: Confirm B using the original ID
    P-->>B: Original success at v11
    Note over P: A separate upload publishes v12
    B->>P: Confirm B again
    P-->>B: Original result v11, path stays at v12
```

| Status of the original upload | Action |
| --- | --- |
| Confirmed success | Accept the original receipt. Use `stat` separately to check the current path version. |
| In progress or unconfirmed | Keep the ID, show the current status and check again. |
| Confirmed uncommitted and resumable | Continue using the same ID and conditions. |
| Conflict | Report it. If you decide to overwrite, inspect the current state and explicitly start a new operation. |
| Canceled or expired | Start a new upload only if the user still wants to publish. |

A completed byte transfer, a visible object or a single missing result cannot establish the outcome of publication. The original operation may still be committing. Keep the upload ID until you can verify the outcome. Reuse it only for the original target and intent.

Store the durable ID separately from credentials. Each status or completion request checks the Space and operation ownership. A WIT handle can expire at the end of a request, so use the stable operation ID for recovery across requests. If cancellation wins the race, publication stops. Canceling after publication leaves the result intact. Keep temporary URLs out of logs. Resume interrupted transfers only while the returned capability is valid and the storage service supports resumption at that point.

<a id="config-local-cloud-example"></a>

### 7. Resolve configuration locally and in the cloud

The `checkout` Cell in Space `shop` reads a payment endpoint, a token, a welcome banner, a promotion label and a timeout. Follow the [checkout example](#resources-live) to run locally. To reproduce the cloud behavior, use test settings in your own Space.

<a id="checkout-config"></a>

#### Prepare a local project

Once the CLI and build dependencies are available, create a private `.env` file in the project.

```dotenv
PAYMENT_URL=http://127.0.0.1:18090/mock-payment
PAYMENT_TOKEN=local-test-token
WELCOME_BANNER=
TIMEOUT_MS=1000

# Leave PROMO_LABEL unset.
```

This example assumes a local mock on port `18090`. Choose an available port for your test. The token is synthetic. A `.env` file carries no Variable or Secret metadata, so treat the entire file as private. Keep it out of source control and packages. Obtain real secrets from an authorized source. Where configuration includes a kind, preserve it rather than guessing from the key.

The project only needs its settings in `cell.json`. You can omit the configuration keys.

```json
{
  "name": "checkout"
}
```

Check that every value in `.env` is safe for this application to read, then select it explicitly from the project directory.

```sh
cell dev --env-file .env
```

Cell injects the complete local string snapshot into an isolated WASI environment. You can run without a cloud account, Space or credentials. Missing values and local failures never trigger a cloud lookup. The checkout example only validates payment settings. If you want to test a payment request, use the local mock configured above. Without an explicit file selection, older projects retain their existing declaration filters.

#### Configure the Space and the Cell

Use the Cell management interface to save shared settings for the Space and overrides for the Cell.

| Key | Kind | Space `shop` | Cell `checkout` |
| --- | --- | --- | --- |
| `PAYMENT_URL` | Variable | `https://payments.example.com` | Unset |
| `PAYMENT_TOKEN` | Secret | Set, hidden | Override set, hidden |
| `WELCOME_BANNER` | Variable | `Welcome to our store` | Explicit empty string |
| `TIMEOUT_MS` | Variable | `5000` | Unset |
| `PROMO_LABEL` | Variable | Unset | Unset |

The host resolves the configuration before injecting it into the isolated WASI environment for `checkout`. A Cell value wins, even when empty. An absent key inherits its Space value. Only when both sources lack the key does `config::get` use the code default.

Application code can read the effective Secret. The management interface masks it for display. When saving, preserve the existing value or supply a replacement. Never submit the mask itself.

#### Read both environments with one function

The following function reads the current instance's environment. The application requires a nonempty endpoint and token. Errors identify keys without exposing their values.

```rust
use cell_sdk::config;

struct CheckoutConfig {
    payment_url: String,
    payment_token: String,
    banner: String,
    promo_label: String,
    timeout_ms: u64,
}

fn read_config() -> Result<CheckoutConfig, &'static str> {
    let payment_url = config::require("PAYMENT_URL")
        .map_err(|_| "Missing PAYMENT_URL")?;
    let payment_token = config::require("PAYMENT_TOKEN")
        .map_err(|_| "Missing PAYMENT_TOKEN")?;

    // require checks for presence. This application also rejects empty values.
    if payment_url.is_empty() {
        return Err("PAYMENT_URL must not be empty");
    }
    if payment_token.is_empty() {
        return Err("PAYMENT_TOKEN must not be empty");
    }

    let timeout_ms = config::get("TIMEOUT_MS", "3000")
        .parse::<u64>()
        .map_err(|_| "TIMEOUT_MS must be an integer")?;

    Ok(CheckoutConfig {
        payment_url,
        payment_token,
        banner: config::get("WELCOME_BANNER", "Welcome"),
        promo_label: config::get("PROMO_LABEL", "No current offers"),
        timeout_ms,
    })
}
```

Call `read_config` while handling a request. A payment integration would pass the URL and token to its payment client and return only display values to the user. Keep the token out of logs and responses. The same Wasm artifact can run in both environments without embedded Space IDs, Cell IDs or configuration service addresses. `config::get` returns a `String` directly. Handle errors from `require` and numeric parsing in the application.

#### Check the initial results

| Field | Local development | Cloud `checkout` |
| --- | --- | --- |
| `payment_url` | Local mock URL | Space payment URL |
| `payment_token` | Synthetic test value | Cell Secret |
| `banner` | Empty string | Empty string |
| `promo_label` | `No current offers` | `No current offers` |
| `timeout_ms` | `1000` | `5000` |

Defaults apply only to missing keys in a successfully loaded environment. They never write back to `.env`, the Space or the Cell. The host reports authorization, decryption, loading and environment setup failures directly.

#### Test each change independently

Start each row from the initial settings. Read the effective environment after a full refresh. The same missing, empty and default rules apply locally after reloading `.env`.

| Change | Result |
| --- | --- |
| Save an empty Cell banner | `get` returns an empty string, overriding both the shared value and the default. |
| Remove the Cell banner override | `get` inherits `Welcome to our store`. |
| Remove the banner from both sources | `get` returns `Welcome`. |
| Remove only the Cell token override | `require` returns the shared Space Secret. |
| Remove the token from both sources | The function returns `Missing PAYMENT_TOKEN`. |
| Save an empty Cell token | `require` returns an empty string and the application rejects it. |
| Remove the timeout from both sources | `get` returns `"3000"` and the application parses it as the integer `3000`. |
| Save an empty timeout or `abc` | `get` returns the stored string and parsing fails. |
| Save `null` as the banner text | `get` returns the four characters `null`. Configuration values are strings. |
| Set `PROMO_LABEL` to `Weekend offer` | After a full refresh, the application reads the new value without a new key declaration or artifact. |
| Loading, authorization or decryption fails | The host reports the failure even for keys with defaults. |

#### Rotate related settings together

Suppose only `checkout` needs a new payment endpoint and token. Save both overrides atomically in one Cell batch while leaving the shared Space settings intact.

```text
Target: Cell shop/checkout
  PAYMENT_URL:   create the override only if the Cell has no override yet
  PAYMENT_TOKEN: replace the Cell Secret using an authorized input and expected version s1
Result: commit both changes and return the saved versions, or fail the entire batch
```

Use the opaque version returned by the service in place of `s1`. A conflict, denied operation or encryption failure leaves the original settings intact. Supply the Secret through a controlled input. Keep it out of agent context, echoed requests and test evidence. Check which source is effective before changing it. Updating a shared key leaves a Cell override in place.

Request R1 starts with loaded snapshot L1. A successful save confirms persistence. After the full snapshot loads and the host switches to L2, new request R2 uses the new endpoint and token while R1 keeps both old values. In shared mode the host switches pools and drains the old instances. Track saved and loaded versions separately for each instance. No application rebuild is necessary.

Management tools distinguish leaving a setting unchanged, omitting it from an update, saving an empty string and deleting an override. Use an explicit delete to restore inheritance. Submit strings only. JSON null is invalid. Compare `cell resource config list` with the effective values seen by the request, keeping secrets masked.

<a id="evolution"></a>

### 8. Evolve a table while older code still runs

The `tasks` table has a `title` field. New code needs a `summary` field with the same meaning and an optional `priority`.

```text
inspect("tasks") -> current definition S1 and dependencies
plan(source=S1,
     rename title -> summary,
     add optional priority) -> structured plan P
Review compatibility views, constraints, indexes and work on existing data.
apply(P) -> operation E, used to check progress and effective definition S2
Read and write summary through the current view and title through supported older views.
```

Use supported SDK or WIT management operations, or the authorized Cell API. The service assigns field IDs. An explicit rename preserves field identity. Omitting `title` from a model leaves the stored field intact. If someone changes S1 to S1b, the plan conflicts. Inspect the current definition and generate a fresh plan.

A new required field needs a valid default and a backfill for existing data. Account for writes through older views during the compatibility period. To retire `summary`, first end support for affected views, resolve dependencies on indexes, unique keys and references, then remove residual values as planned.

**Retired field IDs and names remain reserved within the same logical table.** After renaming `tasks.title` to `summary`, both names belong to one field. Even after retirement and cleanup you cannot assign either name to another field. Choose a fresh name such as `display_title` for a different meaning. Other tables can still use `title`.

Rolling back application code can cause a structured conflict when an older model tries to reopen `tasks` with a retired field. The error identifies the field. Inspect the current definition and adapt the model. Restarting or clearing a cache cannot restore a retired field or removed data.

If `apply` disconnects, look up operation E or use the supplied recovery identifier before starting another job. Keep definition versions (S1, S2), record versions (d1, d2) and loaded configuration snapshots (L1, L2) separate from SDK, WIT and build versions.

### 9. Use the Cell API during local development

Start `cell dev` in the project, then use `cell resource` in a second terminal to prepare data, inspect models and test conflicts or recovery. These commands use the same local data as the application. They require neither cloud login nor an application request. The [checkout example](#resources-live) reads counters and stock through both the CLI and the SDK.

```text
Local tool -> Cell API
  Current development session, resource type Tables, name orders
  Open or create from the model. Use open only for inspection.
Cell API -> tool
  Check the session and permissions.
  Return a resource handle or definition differences, an error category if needed,
  and a correlation ID.
Tool -> write a test order, query it and try a stale version.
Cell -> read the same order through cell_sdk and compare results and error categories.
```

This illustrates the flow. See the [resource reference](#resources-live) for actual requests, streams and errors. Local tools use the current development session. Access to a cloud Space requires an authorized Cell identity.

A stale write returns a conflict with available version information. A Viewer who tries to read a document body through the management interface receives a permission error. A commit timeout leaves the outcome unconfirmed until verified. Preserve these distinctions in clients. Streams support backpressure and cancellation so a tool can forward a file without buffering it in full. Coding agents can use the same interface.

### Run the nine checkout scenarios

The scenarios below use the `v0.12.0` source and a matching CLI. For exact calls, use the [SDK, commands and parameters](#resources-live) and `examples/checkout/src/` in that kit.

Start a [local session](#resources-live) in a fresh copy of the example. Open another terminal in the same directory. Use dedicated test data because changes persist in the project. See `_cell/openapi.json` for the HTTP contract. You can deploy the same source to an isolated Space.

| Scenario | What to run and verify |
| --- | --- |
| 1. Choose resources | `cell invoke -X POST /orders/seed` creates a customer, an order and three line items in one transaction. Repeating the call still leaves one order with three lines. In `tables.rs`, `Ref::<Customer>::from_record(&customer)?` builds a reference from a table record. The service checks the target table, Space and record's existence. |
| 2. Reserve stock | Prepare stock and submit an order with the commands below. Repeating the order number returns 409 and stock stays at three. If stock is insufficient, the inserted order rolls back. `/order` and `/order/transaction` show two ways to commit a document order and its stock change together. |
| 3. Counters and markers | `cell invoke -X POST /views` increments the counter by one. `cell invoke -X POST /offers` uses `SetOptions` to create a marker conditionally. Repeat within 60 seconds to get 412. |
| 4. Capacity KV snapshots | Run `cell invoke -X POST /snapshots` and wait at least one second. Run `cell invoke -X POST /snapshots/next` to get the first page. Pass each non-null `next` value unchanged as `after`, even if `items` is empty. Stop when `next` is null. Try `/stream` for streaming. |
| 5. Document edits | Run `cell invoke -X POST /drafts` and pass the returned `id` and `version` to `/drafts/edit` as `id` and `if_version`. The city becomes null, the postal code stays intact and the `old` field disappears. Reusing the old version returns 412. |
| 6. File receipts | Save a fresh UUID. Send it as `upload_id` to `/receipts` to upload a sample receipt. Include a known `if_version` for replacements. If you lose the completion response, use the same ID with `/receipts/recover`. Recovering an earlier receipt leaves newer files intact. Retain the ID while the outcome is unconfirmed. |
| 7. Configuration | Use a [dedicated local file](#checkout-config) or the management commands above. `cell invoke /` returns only display values. Test missing keys, explicit empty strings and restoring inheritance. The example validates payment settings without charging anyone. |
| 8. Schema changes | Run `cell invoke -X POST /tasks/plan` and review the proposed rename and field addition. Only if the status is `planned` and you accept the changes, pass the saved `submission_id` and `expected_version` to `/tasks/apply`. Query `/tasks/status` with the original `submission_id`. Planning again returns `ready` and the retained task data. |
| 9. Cross-check results | Run `cell resource` in the same project to access local data. Check stock and both pagination modes with the commands below. For deployed data, use `--cloud --space <SPACE>` and an authorized member session. |

The examples use POST for writes. Supply parameters as a JSON object with `--body-json`. Run the following after scenario 1.

```sh
cell invoke -X POST /inventory
cell resource tables insert --input - <<'JSON'
{"name":"inventory","values":{"sku":"demo","qty":5}}
JSON
cell invoke -X POST /orders/reserve --body-json '{"order_no":"web-0042"}'
cell resource tables get --input - <<'JSON'
{"name":"inventory","key":{"sku":"demo"}}
JSON
cell invoke -X POST /orders/report --body-json '{"page_index":0}'
cell invoke -X POST /orders/report --body-json '{"page_index":1,"no_total":true}'
```

In the report, `orders` filters orders using a four-column index and joins customers. The `lines` query joins line items to customers through orders. Standard pagination returns three rows across two pages with a page size of two. Without totals, the second page has one row and `has_more` is false. The service enforces the unique order number and deducts stock. If the response is lost, use the original order number and request details to verify the outcome.

<a id="resource-interfaces"></a>

## Resource access through cell_sdk, WIT and the Cell API

| Interface | Use it for | What you work with |
| --- | --- | --- |
| `cell_sdk` | Rust application code running in a Cell | Typed models, resource handles, application values and operation results |
| Versioned asynchronous WIT | Component bindings between a guest and its host, including other guest languages | Values, errors, handles, asynchronous results and stream lifetimes |
| Cell API | Local scripts, debugging tools, test data and integration tests | Authorized resource operations without running the application's Wasm entry point |

The SDK and Cell API share models, queries, constraints, transaction rules, TTL behavior and upload recovery semantics. Web, CLI and development tools use the current member's role. For instance, a Viewer can inspect a table definition but cannot read order contents. Deployed code uses resources in its Space. Changing the deployer's role affects that person's subsequent management actions.

### Resource names, versions and operation IDs

Check the handbook and public types for your version to see which queries and transaction combinations are supported. Use the runtime context and resource lists to identify the environment, Space and available resources. Inspect definitions for active views, indexes and dependencies. Look up progress and recovery information by operation ID. Inspection requires the corresponding permissions and leaves missing resources uncreated.

Open tables and collections by name. Rust can derive the table name from the [model declaration](#table-model). The service reuses compatible resources. It creates a missing resource only when you choose open-or-create and provide a sufficient model definition. On incompatibility, review the structured differences and explicitly plan the change. The service manages internal table, collection and field IDs. If a resource is deleted and recreated under the same name, old handles cannot silently access the replacement.

| Identifier | How to use it |
| --- | --- |
| Current Space and Cell | The SDK uses the trusted runtime context. Tools can select only authorized targets. Supplying an ID grants no access. |
| Table or collection name, key or path | Choose a logical name in your application. Prefixes alone create neither containers nor permission boundaries. |
| Record or document ID | Use the result of a write or an address the model supports. Keep it distinct from the resource ID. |
| Service version | Pass this opaque value back unchanged when specifying an expected version. |
| Definition or view version | Identifies the model and compatibility view, independently of record, code and configuration versions. |
| Upload or schema operation ID | Check the original operation's progress or result separately from the current resource version. |

Cell resolves shared Space configuration and Cell overrides as strings. It injects a complete snapshot into the WASI instance. `config::get(key, default)` and `config::require(key)` read the instance environment without per-key network calls, dedicated WIT configuration operations or duplicate declarations in `cell.json`. A missing key selects the default for `get`. An empty value stays empty. Distinguish an unset key, an omitted update, an explicit empty string and a deletion. The Variable or Secret kind determines sensitivity and permissions.

### WIT and stream lifetimes

Guests using WIT bindings directly follow the same resource rules as the Rust SDK. Represent exact decimals as decimal strings and document paths as segments. The file `crates/cell-sdk/wit/resources.wit` defines the asynchronous calls and stream interfaces for `cell:platform@1.0.0`.

Ordinary resource handles depend on the current host context. To recover an upload or schema change across requests, use its stable operation ID. The service rechecks the Space and ownership. Releasing a stream or transaction at the end of a request is separate from canceling a durable upload. Cancellation affects only the resources owned by that request. For large transfers use the stream interfaces to preserve backpressure, deadlines, close semantics and errors. A whole-body interface must hold the body in memory.

Use structured filters, projections, ordering, joins and pagination. Management lists and standard Tables pages return exact totals. For [Tables queries without totals](#tables-query-example), follow `has_more`. For keys and paths, follow the continuation information returned by the list operation. Distinguish an empty page from the end of the list, a failure or an incomplete result. A sequence of pages may reflect concurrent changes.

<a id="local-resource-development"></a>

### Local configuration and storage with cell dev

The host supplies local or deployed resources to the same `cell_sdk` calls. You can run `cell dev` without a cloud account, Space, Cell or cloud credentials. Application code needs no environment switch or separate storage endpoint.

| Facility | Local default |
| --- | --- |
| Wasm, SDK and WIT | Run locally with the same application interfaces and error semantics. |
| Variables and Secrets | Cell loads a complete snapshot of local string values into WASI. Read by key without duplicate declarations. |
| Standard KV, Tables and Documents | Cell sets up local SQLite storage. |
| Capacity KV and Files | Cell uses local directories. Capacity KV checks individual key expiry to the second and lists candidates. Files supports publication and recovery. |
| Cell API | The local development session can access the same resources without invoking the Wasm application. |

For a project without `env` or `secrets` declarations, prepare a dedicated `.env` file and select it with `--env-file .env`.

```text
# Example for a fresh development project.
PAYMENT_URL=https://pay.example.com
PAYMENT_TOKEN=<supply-from-a-local-secret-source>
```

Keep `.env` private and exclude it from commits and build artifacts. A key's name alone does not determine sensitivity. For projects with declarations, see the [local filtering and override rules](#environment).

The [checkout configuration walkthrough](#config-local-cloud-example) uses one SDK function locally and in the cloud. It covers inheritance, overrides, restoring inheritance, missing values, defaults, empty strings and parsing errors.

Cell stores project data in `.cell/resources/`. A matching cloud Space or Cell name and a configured cloud CLI profile leave this data isolated. A missing, failed or unsupported local operation never falls back to cloud storage. Cell handles local persistence and recovery without a separate PostgreSQL or S3 setup. Deployments do not upload or sync local data automatically.

The first downloads of the CLI, SDK and build dependencies may require network access. After caching them and replacing external HTTP dependencies with local mocks, you can run `cell dev` and local resource commands offline. Verify cloud performance and concurrency separately in the target environment.

### Local Cell API

[`cell resource`](#resources-live) discovers the project's loopback development session and uses the identity and data managed by `cell dev`. If the CLI asks you to start a development session, check that `--manifest-dir` points to the running project.

The Cell API lets authorized tools prepare data, inspect and evolve models, run queries, perform supported atomic operations and test upload recovery. Guests use the fixed runtime context. Tools use the caller's authorized context. Supplying a Space ID, Cell ID, arbitrary endpoint or authorization header cannot expand either context's permissions.

Direct upload URLs from the SDK or Cell API authorize only that transfer. Save the upload ID separately so you can check its status and confirm the original result.

### Errors, retries and atomicity

Branch on machine-readable categories. The table describes their meanings. Consult the public types for exact enum names and use message text only for diagnostics.

| Outcome | What to do |
| --- | --- |
| Missing or expired | Distinguish this from a stored null. Decide whether to create a value or report the absence. |
| Access denied | Check the Space, target and resource ownership. For management tools, check the member's current permissions. |
| Incompatible model or invalid view | Inspect the current state. Plan a schema change or adapt the application. |
| Version precondition failed | Read the latest value and decide whether to merge or resubmit. Avoid unconditional overwrites. |
| Unique key or reference conflict | Check the business key and relationships separately from version conflicts. |
| Confirmed rollback or no effect | Retry only if the operation permits it and time remains. |
| Unconfirmed commit | Check the original operation ID or unique business key. The outcome may still be pending. |

The SDK, WIT and Cell API preserve stable error categories, safe explanations, relevant fields or versions and correlation IDs. SDK errors express HTTP precondition semantics directly. Retry reads and safe replays within a shared time budget. A network failure alone cannot justify replaying a create, increment or commit.

Check the supported operations for each atomic boundary. Configuration batches, single-key KV operations, single-document patches, supported Tables and Documents transactions, and file publication each have their own scope. Ordinary bulk operations offer no implicit transaction. External payments and large uploads fall outside a general database transaction. Keep interactive transactions short. Local cancellation alone cannot prove that a remote transaction rolled back.

<a id="versioned-delete"></a>

#### Delete the current value or a specific version

Both KV types, Tables records, Documents and Files paths support `delete(target)`. This removes the value current at execution time and succeeds if the target is already absent. Capacity KV supports only this form. Standard KV, Tables, Documents and Files also support `delete_if_version(target, version)`. Obtain the version from a read or the target's metadata.

```rust
// Pseudocode. Delete only the version read by this request.
if let Some(entry) = state.get_entry::<Job>("jobs/42").await? {
    state.delete_if_version("jobs/42", entry.version).await?;
}
```

- If the target changed, expired, disappeared or was recreated, the old version conflicts and current data stays intact.
- If a regular delete loses its response, avoid automatic retries. Another job may already have reused `jobs/42`.
- A conditional delete can be retried within a limit using the original version. A conflict on retry does not establish that the first delete failed. If you cannot verify the original outcome, report it as unconfirmed. Deleting a newer version requires a fresh decision.

<a id="resource-code-generation"></a>

### Implement and verify against your release

In the public kit, inspect `crates/cell-sdk/src/config.rs`, `crates/cell-sdk/src/resources.rs` and `crates/cell-sdk/wit/resources.wit`. Compare the [checkout example](#resources-live) with your release's types, model declarations and arguments. Use the pseudocode to identify application constraints, then compile and send real requests against the available interfaces.

Read configuration strings with `config::get(key, default)` or `config::require(key)`. Treat missing keys and empty strings separately. Parse numbers, booleans and JSON in application code without duplicating key lists in `env` and `secrets`. Follow each data resource's own rules for null and missing values.

Identify the source of truth, unique keys, references, sort order and transaction scope. Translate the examples into tests for successful requests, conflicts and recovery from unknown outcomes. Use the same scenarios across SDK or WIT calls and Cell API tools. Where relevant, test these cases:

- Prepare data locally through the CLI and read it from a Cell.
- Share data within a Space and isolate identically named resources across Spaces.
- Submit a stale version and check that concurrent changes survive.
- Replace a document field and compare the result with a targeted path edit.
- Recover an upload's original receipt after a newer version reaches the same path.

Record the version, entry point and result of each test. Evaluate concurrency and performance against the deployed service as well as the local setup.

<a id="troubleshooting"></a>

## Verification and troubleshooting

Run `cargo test` in your project. Use `cell dev` and `cell invoke` to test HTTP behavior, environment overrides and authentication. If you publish self-description files, check anonymous access, MCP discovery and invocation, and agreement between the description and the HTTP API. Test hiding and recovery where applicable. Before shipping an artifact, run `cell pack` and inspect its code, configuration and version-controlled description files. Check that it contains no secrets.

| Symptom | What to check |
| --- | --- |
| The first run fails | Look at the CLI diagnostics for configuration fields, required values or Rust compilation errors. |
| Changes have no effect | Check the rebuild output. A failed build leaves the previous service running. |
| `401 UNAUTHORIZED` | Use the curl configuration from the current development session or check whether the project should be `public`. |
| `404 CELL_NOT_FOUND` | Use the Space and Cell URL printed by the CLI. For an application-generated `404`, check the handler's routes. |
| `404` under `/_cell/` | Verify the documented path and `self_description.hidden`. Reserved paths bypass the application handler. |
| Self-description or MCP returns `503` | Check for missing, invalid or unavailable resources and broken references in the current revision. You can continue debugging locally, but `pack` requires a complete, valid set. |
| Tool discovery reports an unsupported operation | Read the operation's mapping diagnostics. Call HTTP directly using OpenAPI or adjust the endpoint if needed. Other supported tools remain available. |
| `409 CELL_VERSION_CHANGED` | The version changed before your application code ran. Check the current interface and permissions, then send the request again. |
| `413 PAYLOAD_TOO_LARGE` or `502 RESPONSE_TOO_LARGE` | Check the effective `limits.max_body_bytes` for buffered data and `limits.max_stream_bytes` for forwarded downloads. |
| An HTTP download stops after a successful status | Check the request ID, bytes received, elapsed time, upstream connection and [stream limits](#stream-response). A transfer failure after headers ends the body without appending a JSON error. |
| `429 TOO_MANY_REQUESTS` | Check concurrent requests against `limits.max_concurrency`. |
| `429 CPU_RATE_LIMIT` | The Owner's compute usage reached the [per-minute CPU budget](#hosted-http-limits). Retry in the next UTC minute. |
| `429 LARGE_TRANSFER_LIMIT` | The Owner's large transfer slots are occupied. Check [hosted HTTP limits](#hosted-http-limits) and wait for an active transfer to finish. |
| `429 EGRESS_QUOTA_EXCEEDED` | The Owner's remaining monthly allowance cannot cover this transfer. Check usage and pending reservations with `cell me` as the Owner. |
| `503 USAGE_UNAVAILABLE` | Cell could not confirm the account's available quota. Check for side effects before retrying a write. |
| `502 EXECUTION_FAILED` | A `data.reason` of `memory_growth_denied` indicates failed Wasm memory growth. Other causes include a panic or an interrupted stream while collecting an MCP result. |
| `504 EXECUTION_TIMEOUT` | Check `data.reason`. The value `cpu_budget_exceeded` means the computation budget ran out. The value `wall_timeout` means the execution time limit elapsed. An MCP call can report `stream_timeout` while collecting the response. |

Before response headers are sent, runtime errors include `x-cell-error` and `x-request-id` headers and a JSON body with `name`, `message` and `data`. Use the error code and request ID for diagnostics. Keep secrets out of logs and bug reports.
