# Cell development and publishing

Help the user develop, verify and publish a Cell using the unified `cell` executable. The shared contract is [docs/development.md](docs/development.md); it describes supported environments, project configuration, the SDK, local development and the official cloud platform.

Start with the [Cargo tests](docs/development.md#examples) for a source checkout. Use the CLI wrappers when a published archive for your platform appears in `SHA256SUMS` or when `CELL_BIN` points to an executable matching `VERSION`. Native Windows uses PowerShell and the Windows toolchain; WSL2 uses Linux. Keep CLI and SDK versions aligned, and use the resolved CLI path when the toolkit and business project are in different directories.

Use the handbook and optional [Cell skill](skills/cell/SKILL.md) as references. Resource selection, practices, examples and SDK/WIT/Cell API usage are included in the [resource chapter](docs/development.md#managed-resources). Use the [runnable checkout example](docs/development.md#resources-live) and the SDK types from your release. The guide labels design pseudocode separately.

The CLI runs local storage with `cell dev`. Use `cell resource` in the same project for local data, or select a cloud Space explicitly. Local development works without a cloud account. The SDK reads Variables and Secrets as strings from the isolated WASI environment. Managed keys need no duplicate declarations in `cell.json`. `config::get(key, default)` returns the default only for a missing key. `config::require(key)` reports a missing key. Both preserve empty strings. Business code parses numbers, booleans and JSON.

Verify relevant business behavior with tests and actual HTTP or MCP calls. Keep platform tokens and runtime access secrets separate. Keep credentials out of source control, artifacts and public descriptions. Report any failed prerequisites or behavior that remains unverified.
