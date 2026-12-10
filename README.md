# Cell

Cell 是面向开发者与 AI Agent 的开发套件. 使用 Rust 与 WebAssembly 开发独立、无状态的 HTTP/MCP 服务, 通过同一个 `cell` 程序完成初始化、本地验证、打包、官方云端发布与资源管理.

当前版本为 `v0.6.0`. 下载文件和各平台验证结果见对应 [Release](https://github.com/opncool/cell/releases), 文件校验值见 `SHA256SUMS`. `bin/cell` 和 `bin/cell.ps1` 会按套件 `VERSION` 下载并校验对应版本的程序; 已有同版本程序可通过 `CELL_BIN` 指定路径.

## 使用 Coding Agent 上手

让 Coding Agent 参考 [AGENTS.md](AGENTS.md)、[开发手册](docs/development.md)或独立 [Cell skill](skills/cell/SKILL.md) 检查环境、准备工具并运行 `hello` 示例. 确认示例的 HTTP/MCP 接口正常工作后, 再创建或修改业务项目.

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

按 CLI 输出调用服务, 修改源码观察更新, 以 `Ctrl-C` 结束会话. 其他可运行示例为 `fanout` 和 `city-guide`. 环境准备、项目结构、配置、机密变量声明、SDK 用法和故障排查见[开发手册](docs/development.md).

## 发布与管理

在业务项目中完成验证和打包, 登录后即可发布到官方云平台:

```sh
cell pack --output hello.tar.gz
cell login
cell space create alpha
cell deploy --space alpha --cell hello hello.tar.gz
```

`alpha` 和 `hello` 为示例名称. 运行 `cell login` 后, 在浏览器中登录并确认授权. CLI 会自动创建独立会话, 使用与网页端相同的账号权限. 本地开发不需要云端凭据. 机密、权限、预建资源、版本查询、回滚和部署后 HTTP/MCP 验证见[官方云平台章节](docs/development.md#官方云平台发布与管理).

| 路径 | 用途 |
| --- | --- |
| [docs/development.md](docs/development.md) | 开发与平台操作手册 |
| [schema/cell.schema.json](schema/cell.schema.json) | 项目配置 Schema |
| [crates/cell-sdk](crates/cell-sdk) | Rust 异步 HTTP SDK |
| [bin/cell](bin/cell) | POSIX CLI 下载与校验入口 |
| [bin/cell.ps1](bin/cell.ps1) | Windows PowerShell 入口 |
| [examples/](examples/) | 可运行 SDK 示例 |
| [skills/cell/](skills/cell/SKILL.md) | 可独立安装的开发、发布与管理 skill |

将整个 `skills/cell/` 目录复制或软链接到 Agent 的 Skills 目录, 保持目录结构完整.

## License

SDK、文档、示例、脚本和预编译 CLI 采用 `MIT OR Apache-2.0`, 详见 [LICENSE-MIT](LICENSE-MIT) 与 [LICENSE-APACHE](LICENSE-APACHE). 开发工具实现以预编译程序交付, 下载归档携带许可证与第三方通知. 平台后端源码和运维配置不属于本套件.
