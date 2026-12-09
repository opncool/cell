# Cell

Cell 是面向开发者与 AI Agent 的公开开发套件. 使用 Rust 与 WebAssembly 开发独立、无状态的 HTTP/MCP 服务, 通过同一个 `cell` 程序完成初始化、本地验证、打包、官方云端发布与资源管理.

本开发套件对应 `v0.6.0`. 可下载程序与平台验证范围以对应 [Release](https://github.com/opncool/cell/releases) 说明和 `SHA256SUMS` 为准. 包装器按套件 `VERSION` 获取并验证同版本程序; 已有程序可用 `CELL_BIN` 指定路径.

## 使用 Coding Agent 上手

让 Coding Agent 按 [AGENTS.md](AGENTS.md)、[开发手册](docs/development.md)或独立 [Cell skill](skills/cell/SKILL.md) 检查当前环境、准备工具并运行 hello. 以实际 HTTP/MCP 结果确认成功后, 创建或修改业务项目.

## 跑通本地示例

仓库锁定 Rust `1.99.0` 和 `wasm32-wasip2` 编译目标. macOS Apple Silicon、Linux x64 或 WSL2:

```sh
git clone https://github.com/opncool/cell.git
cd cell
make setup
./bin/cell dev --manifest-dir examples/hello
```

原生 Windows x64 使用 Windows Rust 工具链、MSVC C++ 构建工具与 PowerShell:

```powershell
git clone https://github.com/opncool/cell.git
Set-Location cell
rustup component add rustfmt clippy
rustup target add wasm32-wasip2
.\bin\cell.ps1 dev --manifest-dir examples/hello
```

按 CLI 输出调用服务, 修改源码观察更新, 以 `Ctrl-C` 结束会话. 其他可运行示例为 `fanout` 和 `city-guide`. 环境准备、项目结构、配置、机密声明、SDK 与排错依据统一见[主手册](docs/development.md).

## 发布与管理

在业务项目中验证并打包, 准备平台 Token 后使用同一程序发布:

```sh
cell pack --output hello.tar.gz
cell login
cell space create alpha
cell deploy --space alpha --cell hello hello.tar.gz
```

`alpha` 和 `hello` 为示例名称. `cell login` 校验由 `CELL_TOKEN` 提供的已有平台 Token, 本地开发不要求云端凭据. 机密、权限、预建资源、版本查询、回滚和部署后 HTTP/MCP 验证见[官方云平台章节](docs/development.md#官方云平台发布与管理).

| 路径 | 用途 |
| --- | --- |
| [docs/development.md](docs/development.md) | 唯一开发与平台操作手册 |
| [schema/cell.schema.json](schema/cell.schema.json) | 项目配置 Schema |
| [crates/cell-sdk](crates/cell-sdk) | Rust 异步 HTTP SDK |
| [bin/cell](bin/cell) | POSIX CLI 下载与校验入口 |
| [bin/cell.ps1](bin/cell.ps1) | Windows PowerShell 入口 |
| [examples/](examples/) | 可运行 SDK 示例 |
| [skills/cell/](skills/cell/SKILL.md) | 可独立安装的开发、发布与管理 skill |

将 `skills/cell/` 复制或软链接到 Agent 的 Skills 目录, 保留随包相对资源. 主手册与 skill 参考同源, 本套件通过 `python3 scripts/dev/sync-developer-docs.py --check` 检查同步.

## License

SDK、文档、示例、脚本和预编译 CLI 采用 `MIT OR Apache-2.0`, 详见 [LICENSE-MIT](LICENSE-MIT) 与 [LICENSE-APACHE](LICENSE-APACHE). 开发工具实现以预编译程序交付, 下载归档携带许可证与第三方通知. 平台后端源码和运维配置不属于本公开开发套件.
