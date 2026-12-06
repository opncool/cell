# Cell

用 Rust 和 WebAssembly 开发独立、无状态的 HTTP cell. 一个 `cell.json` 管理项目配置. `cell` 提供 `init / dev / invoke / pack / schema`, 一键初始化项目、自动构建运行并随修改更新、便捷调用验证, 并生成可交付的开发制品.

## 使用 Coding Agent 上手

可以让 Coding Agent 按本仓 [AGENTS.md](AGENTS.md) 和 [开发手册](docs/cell-development.md) 检查当前电脑、准备依赖, 运行 hello 并通过实际 HTTP 请求验证, 再创建自己的项目. 手册记录平台、工具来源和成功标准; Agent 根据实际环境选择准备方式, 遇到需要人工处理的权限或安装步骤时说明具体动作.

开发路径包含 macOS ARM64、Linux x64、Windows x64 原生 PowerShell 和 Windows WSL2 x64.
开发套件和 CLI 使用 `VERSION` 指定的同一版本. 包装器从对应版本 Release 下载当前平台的程序, 并按 `SHA256SUMS` 校验; 也可通过 `CELL_BIN` 指定同版本本地程序. WSL2 复用 Linux x64 制品, 专门的 WSL2 实机验收仍待完成. 可下载的平台以对应版本 Release 和 `SHA256SUMS` 为准.

## 跑通本地示例

需要 Rust `1.99.0`; 仓库锁定工具链和 `wasm32-wasip2` 编译目标.

macOS、Linux 或 WSL2 的 Shell:

```sh
git clone https://github.com/opncool/cell.git
cd cell
make setup
./bin/cell dev --manifest-dir examples/hello
```

Windows 原生 PowerShell 使用 Windows Rust 工具链和 MSVC C++ 构建工具, 启动入口为:

```powershell
git clone https://github.com/opncool/cell.git
Set-Location cell
rustup component add rustfmt clippy
rustup target add wasm32-wasip2
.\bin\cell.ps1 dev --manifest-dir examples/hello
```

Windows 下载需要该版本已有 `windows-x86_64.zip` 制品; 原生安装、脚本执行策略、WSL2 准备与未覆盖架构见 [开发环境](docs/cell-development.md#开发环境与平台).

复制终端输出的 curl 命令即可调用 hello. CLI 自动选择空闲回环端口, 管理默认 private 调用凭据, 并监视源码和配置更新. 修改后构建失败时, 上一版服务继续响应; `Ctrl-C` 结束会话.

尝试 `examples/fanout` 可体验并发 HTTP, `examples/city-guide` 可体验不需要 API Key 的公网城市向导. 选择示例只需修改 `--manifest-dir`.

## 开发自己的 cell

[开发手册](docs/cell-development.md) 是项目配置、环境变量、SDK、本地运行、打包与验证的统一说明. 它包含可直接构建的独立项目示例, SDK 与 CLI 当前版本为 `v0.5.0`.

| 路径 | 用途 |
| --- | --- |
| [docs/cell-development.md](docs/cell-development.md) | 完整开发手册 |
| [schema/cell.schema.json](schema/cell.schema.json) | `cell.json` 编辑器 Schema |
| [crates/cell-sdk](crates/cell-sdk) | Rust 异步 HTTP SDK |
| [bin/cell](bin/cell) | 自动下载与校验当前平台 CLI 的包装器 |
| [bin/cell.ps1](bin/cell.ps1) | Windows 原生 PowerShell 下载与启动入口 |
| [examples/](examples/) | hello、fanout、city-guide 三个可运行项目 |
| [skills/cell-development](skills/cell-development) | 可独立安装的 Coding Agent Skill |

## Coding Agent Skill

将 `skills/cell-development/` 复制或软链接到 Agent 的 Skills 目录. 随包开发手册由同一份主手册生成, 安装后可独立读取. 本仓库使用 `python3 scripts/sync-developer-docs.py --check` 检查同步, 修改主手册后以 `--write` 更新随包副本.

## License

SDK、文档、示例、脚本和 Cell 预编译程序采用 `MIT OR Apache-2.0` 双许可证, 详见 [LICENSE-MIT](LICENSE-MIT) 与 [LICENSE-APACHE](LICENSE-APACHE). 此仓库提供 SDK 源码与开发资料; 开发工具实现以预编译程序交付. 下载归档附带许可证和 `THIRD-PARTY-NOTICES.txt`, 第三方组件按各自的许可证提供.
