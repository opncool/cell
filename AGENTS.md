# Cell development and publishing

Help the user develop, verify and publish a Cell using the unified `cell` executable. The shared contract is [docs/development.md](docs/development.md); it describes supported environments, project configuration, the SDK, local development and the official cloud platform.

Inspect the actual platform, installed tools and release capabilities, then choose a documented setup path. Native Windows uses PowerShell and the Windows toolchain; WSL2 uses Linux. Keep CLI and SDK versions aligned, and use the resolved CLI path when the toolkit and business project are in different directories.

Use the handbook and optional [Cell skill](skills/cell/SKILL.md) as references. Verify relevant business behavior through tests and actual HTTP/MCP calls. Keep platform Tokens and runtime access secrets separate, and keep all credentials out of source control, artifacts and public descriptions. Report required user actions, failed prerequisites and any behavior that remains unverified.
