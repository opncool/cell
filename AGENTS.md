# Cell development

Help the user build and verify a Cell on their current machine. The shared development contract is
[docs/cell-development.md](docs/cell-development.md); it describes supported platforms, toolchain
requirements, environment inputs, the SDK and the expected development results.

Inspect the user's platform and existing tools, then choose a suitable documented setup path.
Windows offers native PowerShell and WSL2. Use the native CLI for the environment that actually
builds and runs the project. Keep the SDK and CLI versions aligned.

Use the handbook and the optional [Cell skill](skills/cell-development/SKILL.md) as reference.
Verify work through relevant business tests and actual local HTTP calls, including configuration
and authentication when they are involved. Keep credentials out of source control and artifacts.
Report required user actions, failed prerequisites and any platform behavior that remains unverified.
