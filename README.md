# Cell SDK

Build a Rust service once and call it over HTTP or as an MCP tool. Cell runs your code as a stateless WebAssembly component. The CLI starts a local runtime, watches your files, and packages the same project for [Cell Cloud](https://cell.cool/).

## Test the SDK from source

Install Git, [rustup](https://rustup.rs/) and your platform's [build tools](docs/development.md#platforms). These tests use the SDK in this checkout. You can run them without the Cell CLI or a cloud account.

```sh
git clone https://github.com/opncool/cell-sdk.git
cd cell-sdk
cargo test -p cell-sdk
cargo test --manifest-path examples/hello/Cargo.toml
```

To use this checkout in a project next to the `cell-sdk` directory, add the following under `[dependencies]` in your project's `Cargo.toml`.

```toml
cell-sdk = { path = "../cell-sdk/crates/cell-sdk" }
```

## Share documents across teams

[Team Docs](examples/team-docs/README.md) walks through creating two workspaces, inviting a member, switching teams and transferring ownership. Its Wasm handler checks the signed-in user's role and stores each team's document and plan separately. The [JavaScript client](crates/cell-sdk/js/README.md) and [developer guide](docs/development.md#application-workspaces) explain how to use these operations in your own app.

## Run the greeting service with the CLI

The [shell](bin/cell) and [PowerShell](bin/cell.ps1) launchers download the [CLI release](https://github.com/opncool/cell-sdk/releases) matching [VERSION](VERSION) and verify your archive against [SHA256SUMS](SHA256SUMS). To use a matching local executable, set `CELL_BIN` to its absolute path.

On Apple Silicon, x64 Linux, or WSL2, run these commands from the repository root.

```sh
make setup
./bin/cell dev --manifest-dir examples/hello
```

Leave the server running. In a second terminal, open the same repository and call the greeting over HTTP and MCP.

```sh
./bin/cell invoke --manifest-dir examples/hello /hello --expect-status 200
./bin/cell invoke --manifest-dir examples/hello --mcp hello_message --expect-status 200
```

Both calls return `hello from cell`. Edit [the handler](examples/hello/src/lib.rs), save it, and try the calls again. Press Ctrl+C in the first terminal to stop the server.

On native Windows, use the MSVC toolchain and PowerShell. From the repository root, run the following commands and use `.\bin\cell.ps1` in place of `./bin/cell` above.

```powershell
rustup component add rustfmt clippy
rustup target add wasm32-wasip2
.\bin\cell.ps1 dev --manifest-dir examples/hello
```

## Build your own service

- [Your first Cell](docs/development.md#first-cell) walks you through creating a project, describing its API, and testing both interfaces.
- [Checkout](docs/development.md#resources-live) shows how to count views, track inventory, and place orders. `cell dev` keeps local data in `.cell/resources/` across restarts. Your local records and `.env` stay on your machine.
- [Configuration and storage](docs/development.md#managed-resources) covers Variables, Secrets, KV, Tables, Documents, and Files. The [Rust SDK](crates/cell-sdk) and [configuration schema](schema/cell.schema.json) describe the interfaces.
- [Folio](docs/development.md#application-identity) shows how to sign in users and share records across a household.
- [HTTP streaming](docs/development.md#stream-response) shows how to inspect upstream headers and forward large downloads. Try the [fanout example](examples/fanout) and check the [hosted limits](docs/development.md#hosted-http-limits) before deployment.
- [More examples](examples/) cover parallel requests and a city guide.

## Deploy to Cell Cloud

From your project directory, use a `cell` executable on your `PATH`. Choose an available Space name in place of `alpha`.

```sh
cell pack --output hello.tar.gz
cell login
cell space create alpha
cell deploy --space alpha --cell hello hello.tar.gz
```

Approve the CLI session in your browser. Deploying to an existing Cell activates the new version. The [first deployment guide](docs/development.md#first-cloud) covers private calls and verification. See [cloud management](docs/development.md#cloud) for secrets, permissions, release history, and rollback.

## Work with a coding agent

Give your agent the [first service guide](docs/development.md#first-cell) or the [documentation index](https://cell.cool/llms.txt). For an agent that supports skills, copy or symlink the entire [Cell skill directory](skills/cell/) into its skills directory. Keep its references together. See [AGENTS.md](AGENTS.md) for repository guidance.

## License

The SDK, examples, documentation, scripts, and CLI releases are licensed under [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE). CLI archives include licenses and third-party notices.
