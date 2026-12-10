<!-- Generated from docs/development.md by scripts/dev/sync-developer-docs.py. Edit the source handbook. -->

# Cell 开发手册

Cell 是面向开发者与 AI Agent 的开发套件, 用 Rust 和 WebAssembly 开发独立、无状态的 HTTP/MCP 服务, 也可连接官方云平台发布和管理服务. `cell` 统一提供项目初始化 (`init`)、本地开发 (`dev`)、请求与 MCP 验证 (`invoke`)、打包 (`pack`)、配置 Schema (`schema`) 和官方云平台的发布与管理. 开发与打包需要 Rust/Cargo; 仅使用平台管理与已打包制品发布时不需要 Rust 工具链.

开发套件与 SDK 从 [opncool/cell](https://github.com/opncool/cell) 获取, CLI 从同仓 [Releases](https://github.com/opncool/cell/releases) 下载. 本手册适用于 `v0.6.0`. 可下载的程序和已验证的平台以对应 Release 说明为准. `bin/cell` 和 `bin/cell.ps1` 会按套件 `VERSION` 下载并校验对应版本的程序; 已有同版本程序可通过 `CELL_BIN` 指定路径.

## 开发环境与平台

开发者和 Coding Agent 使用同一套项目、SDK 与验证契约. Agent 先确认操作系统、CPU 架构和已有工具,
按当前环境准备依赖, 用实际构建与 HTTP 响应确认成功. 需要人工安装、重启或授权的步骤说明具体原因和完成条件.

| 环境 | CLI 入口与发行目标 | 宿主编译工具 |
| --- | --- | --- |
| macOS Apple Silicon | `bin/cell`, `darwin-aarch64` | [Xcode Command Line Tools](https://developer.apple.com/xcode/resources/) |
| Linux x64 | `bin/cell`, `linux-x86_64` | 本发行版的 C/C++ 编译与链接工具 |
| Windows x64 原生 | `bin/cell.ps1`, `windows-x86_64` | MSVC Rust 工具链, [Microsoft C++ Build Tools](https://learn.microsoft.com/windows/dev-environment/rust/setup) 的 C++ 桌面开发工作负载与 Windows SDK |
| Windows WSL2 x64 | WSL2 内使用 Linux 入口与 `linux-x86_64` | Linux Rust 工具链与该发行版编译工具 |

发行目标为 macOS ARM64、Linux x64 和原生 Windows x64. WSL2 使用 Linux 入口和 Linux 工具链. 当前首版的各平台验证状态以对应发行记录为准; 历史版本的实机验收不替代本次候选的验证. 不同架构的程序不能混用; 可下载目标由 Release 与 `SHA256SUMS` 决定.

共同依赖:

- [Git](https://git-scm.com/downloads), 用于取得开发套件和 SDK Git 依赖. Linux 编译工具与 Shell 依赖从所在发行版的软件源取得.
- [rustup 与 Rust/Cargo](https://www.rust-lang.org/tools/install), 项目通过 `rust-toolchain.toml` 锁定 `1.99.0` 和 `wasm32-wasip2`. 编译过程中的宿主宏和测试也需要表中的编译工具.
- macOS/Linux/WSL2 下载入口使用 POSIX Shell、curl、tar 和 shasum/sha256sum; `make setup` 需要 Make.
- Windows 原生入口使用 Windows PowerShell 5.1 或 PowerShell 7 及系统 .NET 能力, 无需 Make 或 Bash. 终端显示的 HTTP 调用使用 `curl.exe`.
- 获取 CLI、工具链、SDK 和 Cargo 依赖时需要访问 GitHub Releases、Rust 分发服务及 Cargo registry; 缺少网络时可使用已下载的同版本 CLI 和已有依赖缓存.

Python 仅用于维护开发套件文档与验证入口, 运行 `cell init/dev/invoke/pack` 不需要 Python. 业务 API 凭据通过后文的环境与机密声明提供.

### Windows 原生 PowerShell

安装 [Rust 的 Windows MSVC 工具链](https://www.rust-lang.org/tools/install) 及上述 C++/SDK 依赖后, 在仓库根目录执行:

```powershell
rustup component add rustfmt clippy
rustup target add wasm32-wasip2
.\bin\cell.ps1 --ensure
.\bin\cell.ps1 dev --manifest-dir examples/hello
```

PowerShell 包装器校验 ZIP 的 SHA-256、程序身份和版本, 在本地缓存对应 digest 的程序及许可通知,
并保留参数、输出和退出码. 环境覆盖项与 Shell 入口相同: `CELL_BIN`、`CELL_VERSION`、`CELL_CACHE_DIR` 和 `CELL_DOWNLOAD_BASE_URL`. 安装覆盖项只使用上述 Cell 名称.
使用已有同版本 `cell.exe` 时可通过 `$env:CELL_BIN` 指定路径; 无对应制品时包装器会明确报错.

如果当前会话的脚本执行策略阻止运行, 可在审阅本仓脚本后仅为这次进程指定策略:

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\bin\cell.ps1 dev --manifest-dir examples/hello
```

组织强制的执行策略由该环境的管理规则处理. 此命令不修改持久的机器或用户策略.
PowerShell 中环境变量使用 `$env:NAME = 'value'`, 调用包含空格的程序路径使用 `& 'path'`.

### Windows WSL2

按 [Microsoft WSL 安装说明](https://learn.microsoft.com/windows/wsl/install) 准备 WSL2 Linux 发行版.
PowerShell 的 `wsl --list --verbose` 可查看发行版是否使用版本 2, `wsl` 可进入 Linux Shell.
随后在 WSL2 内安装 Linux Rust 工具链, 将项目放在 Linux 用户目录中, 按下文 Linux 命令克隆并开发.
构建、CLI、Cargo 依赖和项目路径保持在同一个开发环境内; WSL2 使用 Linux 程序, 原生 PowerShell 使用 Windows 程序.
在 WSL2 启动开发会话后, Windows 可通过 `http://localhost:<实际端口>` 访问服务; 受保护业务接口仍需要相应凭据. 跨系统 localhost 访问与无凭据请求返回 `401` 由相应平台验收确认.

### 上手完成的判断

能够构建 hello、按 CLI 输出调用本地 HTTP 并收到预期响应, 修改源码后得到新结果,
配置错误能定位并修复恢复, `pack` 得到代码、项目配置与 `_cell/` 资源一致的制品, `Ctrl-C` 能停止会话并清理运行资料.
维护者按平台记录实际验证结果; 尚未运行的路径保留为待验证.

## 跑通示例

需要 Rust `1.99.0` 和 `wasm32-wasip2` 编译目标. 在克隆的 Cell 仓库根目录执行:

```sh
git clone https://github.com/opncool/cell.git
cd cell
make setup
./bin/cell dev --manifest-dir examples/hello
```

CLI 自动编译, 在本机回环地址启动服务, 并输出实际 URL 与可直接复制的 curl 命令. 默认使用空闲端口, 默认 space 为 `local`, cell 名称取自项目配置或 Cargo 包名.

`hello` 默认需要鉴权. 复制 CLI 输出的 `curl --config '…/curl.conf' 'http://…/local/hello/'` 命令即可调用; 将 URL 的末尾改为 `/local/hello/hello` 或 `/local/hello/echo` 可以体验对应路由. curl 配置由工具创建, 私有测试密钥不会打印在终端. 缺少该配置的请求返回 `401`.

默认监视源码、Cargo 配置、`cell.json` 和 `.env`. 自描述交付同时监视 `_cell/` 资源目录; 修改后按同一代次更新服务与资源. 构建失败时继续提供上一版可用服务及其描述, 修复后自动恢复更新. 首次配置或构建失败会明确退出. `Ctrl-C` 结束本地会话并清理其运行资料.

三个示例分别演示:

| 项目 | 内容 | 调用方式 |
| --- | --- | --- |
| `examples/hello` | 最小异步路由、请求上下文、非敏感环境配置 | `/hello`、`/echo`、`/status/418` |
| `examples/fanout` | 并发出站 HTTP | `POST /fanout`, JSON 为 `{"urls":["https://example.com"]}` |
| `examples/city-guide` | 多路公网 API 聚合与降级 | `/search?city=Tokyo&sort=distance_asc&limit=5` |

切换项目时修改 `--manifest-dir`. 城市向导使用公开 API, 默认无需业务 API Key; 访问公开 API 的耗时和可用性取决于网络与上游服务.

## 创建独立项目

业务项目可以放在任意目录. 使用 `cell init` 可一键生成符合当前开发契约的最小独立工程 (包含 `Cargo.toml`、`rust-toolchain.toml`、`cell.json`、`src/lib.rs` 含单元测试、`_cell/openapi.json`、`_cell/SKILL.md` 和 `.gitignore`), 不调用模型, 存在冲突文件时默认保护不误覆盖:

```sh
export CELL_REPO="/path/to/cell"
"$CELL_REPO/bin/cell" init my-cell
cd my-cell
cargo test
"$CELL_REPO/bin/cell" dev
```

`CELL_REPO` 只用于定位开发套件中的 CLI 包装器. 也可使用已安装到 `PATH` 的同版本 `cell` CLI. SDK 标签与 CLI 版本保持一致. 包装器按 `VERSION` 和 `SHA256SUMS` 下载、验证对应平台的开发程序, 下载归档附带许可证与第三方通知. 已有同版本程序可通过 `CELL_BIN` 指定; `CELL_CACHE_DIR` 可指定缓存目录. 下载或校验失败会明确退出, 不执行未验证的程序.

PowerShell 的对应入口:

```powershell
$env:CELL_REPO = (Get-Location).Path
$Cell = Join-Path $env:CELL_REPO 'bin/cell.ps1'
& $Cell init ..\my-cell
Set-Location ..\my-cell
cargo test
& $Cell dev
```

如需手工创建或调整独立项目, `Cargo.toml` 关键结构如下:

```toml
[package]
name = "my-cell"
version = "0.1.0"
edition = "2024"

[lib]
crate-type = ["cdylib"]

[dependencies]
cell-sdk = { git = "https://github.com/opncool/cell.git", tag = "v0.6.0" }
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

在业务项目加入 `rust-toolchain.toml`:

```toml
[toolchain]
channel = "1.99.0"
targets = ["wasm32-wasip2"]
```

`src/lib.rs`:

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

在同一目录创建 `cell.json`:

```json
{
  "env": {
    "GREETING": "hello"
  }
}
```

启动本地开发:

```sh
"$CELL_REPO/bin/cell" dev
```

无需先编译, 也无需手工管理本地调用密钥. 在另一个终端运行 `"$CELL_REPO/bin/cell" invoke /hello` (或按 CLI 输出的 curl 命令调用), 应收到配置中的 greeting.

业务可先在描述缺失时调试. 完成开发交付前, 由本地开发 Agent 按下文的自描述契约生成并核对 OpenAPI 与调用 Skill, 与源码一起入库.

## 单 Cell 自描述

每个 cell 交付自己的接口描述, 供 AI 与其他调用方直接理解和调用. 业务项目保留通用 HTTP handler, 无需为描述接入新的路由 DSL 或业务专用 MCP 服务. 本地开发 Agent 负责根据实际接口生成并维护以下源文件:

```text
_cell/
  openapi.json
  SKILL.md
  references/                   # 按需提供的随包资源
  scripts/                      # 按需提供的随包脚本
```

`_cell/` 是该 cell 自描述资源的唯一源目录, 整体入库和交付. `_cell/SKILL.md` 是唯一调用 Skill 主文件, 使用带 `name`、`description` 的 Markdown frontmatter; Skill 身份取自 `name`, 源目录 `_cell` 只承担资源容器职责, 不需要与 Skill 名称相同. 目录可按任务需要附带资源, 所有内容均按公开资源维护, 真实机密不进入其中. 本地构建、打包和运行不读取旧 `api/` 或 Cell 调用 `skills/<skill-name>/` 布局.

这里的调用 Skill 面向接口使用者, 描述用途、输入准备、调用与结果含义, 使用无真实机密的示例; 指导开发与发布的统一 `skills/cell/` Skill 提供实现任务所需的领域知识. 运行时将 `_cell/` 内的全部资源 (包括 `SKILL.md`、`openapi.json` 及随包资源) 按归档根目录结构生成确定性 `/_cell/skill.zip`, 保留相对引用与脚本执行位, 并通过 `/.well-known/agent-skills/index.json` (Agent Skills Discovery v0.2.0) 暴露名称、描述、相对归档地址与 SHA-256 摘要, 供标准客户端 (如 `npx skills add <cell-base>` 或 `npx skills add <cell-base>/_cell/skill.zip`) 直接安装.

### 正式地址与权限

以调用方给出的 cell 入口 `/{space}/{cell}` 为基址:

| 地址 | 用途 |
| --- | --- |
| `/_cell/SKILL.md` | 源文件 `_cell/SKILL.md`, 该 cell 的调用 Skill 主文件 |
| `/_cell/openapi.json` | 源文件 `_cell/openapi.json`, 该 cell 的 OpenAPI JSON |
| `/_cell/skill.zip` | 运行时生成的确定性 Skill ZIP 归档, 根目录直接包含 `SKILL.md`、`openapi.json` 及随包资源, 不创建对应本地文件 |
| `/_cell/mcp` | 共享 adapter 提供的 MCP Streamable HTTP 虚拟入口, 不创建对应本地文件 |
| `/_cell/<relative-path>` | 源目录 `_cell/` 下的其他公开资源, 如 `_cell/references/usage.md` |
| `/.well-known/agent-skills/index.json` | 运行时生成的 Agent Skills Discovery v0.2.0 索引, 指向 `../../_cell/skill.zip` 并附 SHA-256 摘要 |

正式 URL 均附加在当前 cell 基址后, 静态资源与 `_cell/` 源目录一一对应, `mcp`、`skill.zip` 与 `/.well-known/agent-skills/index.json` 由运行时提供. 描述不硬编码本机端口、部署域名或其他环境的 cell 地址; 调用方使用用户给出的目标入口. Skill 内按标准相对路径引用随包资源, 正式主文件的 URL 与归档内路径均可自然解析到对应资源. `SKILL.md`、`openapi.json` 按各自格式校验, `_cell/mcp` 与 `_cell/skill.zip` 为虚拟入口, 源目录不得提供同名静态文件. `/_cell` 及 `/_cell/` 子树、以及 `/.well-known/agent-skills` 及 `/.well-known/agent-skills/` 子树由平台保留 (不影响 `/.well-known/` 下的其他业务路径), 包括未知路径和未支持方法, 均不交给业务 handler.

静态描述、Skill 归档、Discovery 索引、MCP 初始化和工具发现公开访问, private cell 也无需提供调用凭据来发现或安装接口 Skill. 这些请求不执行业务、不创建 Wasm 实例, 不依赖业务环境机密. 实际 `tools/call` 每次采用与目标 HTTP 业务相同的身份范围、鉴权、资源限制与执行语义; private cell 需要有效的 `X-Cell-Access-Secret`, public cell 可匿名调用. 凭据放在 MCP HTTP 请求头中, 不放入工具参数, 不写进公开描述和示例. 匿名发现不授予业务调用权限.

`cell.json` 可设置:

```json
{
  "self_description": {
    "hidden": true
  }
}
```

`self_description.hidden` 默认 `false`. 设为 `true` 后, `/_cell` 与 `/.well-known/agent-skills` 保留子树对新请求统一返回 404, 包括带有效调用凭据的 MCP 请求; 原 HTTP 业务接口继续按原权限使用. 隐藏控制访问, 描述资源仍是必需的入库与打包产物.

### OpenAPI 与通用 MCP 映射

接口描述使用 OpenAPI 3.1.2 JSON, 顶层明确填写 `"servers": [{"url":".."}]`, 从正式 `/_cell/openapi.json` 地址相对解析到当前 cell 的业务根. 缺省 servers 会使原生 OpenAPI 客户端错误地使用域名根, 因此校验拒绝省略; 其他服务器地址或操作级覆盖不会被 adapter 静默忽略, 无法映射到当前 cell 时明确报告不支持. 引用使用本文件内 `#/...` JSON Pointer, 校验和运行均不拉取外部引用.

每个操作提供非空且在该 cell 的描述内唯一的 `operationId`, 用作 MCP 工具名. 描述应反映代码实际接受的参数、缺省与空值、枚举/单位、归一化、响应和错误; 对业务尚未确定或动态决定的内容如实说明. 例如业务接受 `limit=51` 后归一化为 50, 就不能用 `maximum: 50` 把这个请求误描述为非法.

adapter 从同一份 OpenAPI 生成工具定义和调用映射, 不另行维护 MCP 定义文件. 工具参数按来源分组以避免同名参数碰撞:

| 工具参数 | 对应 HTTP 输入 |
| --- | --- |
| `path` | 路径参数对象 |
| `query` | Query 参数对象 |
| `headers` | 普通业务请求头参数对象 |
| `body` | 请求体值, JSON 保留其值类型, 文本使用字符串 |
| `contentType` | 请求体媒体类型选择; 多种内容同时可用时可显式选 `text/plain`, 省略优先 JSON |

例如 `POST /search` 的 JSON 体 `{"city":"Tokyo"}` 对应 `arguments: {"body":{"city":"Tokyo"}}`; `GET /search?city=Tokyo` 对应 `arguments: {"query":{"city":"Tokyo"}}`. 平台鉴权凭据和可信上下文不由这些参数声明或覆写. 首版覆盖 path/query/header、JSON/文本 body. 工具结果的 `structuredContent` 包含业务 `status`、以名称映射到值数组的 `headers` 与 `body`; JSON 结果保留值类型, 文本结果为字符串, 二进制结果以 `{"encoding":"base64","data":"..."}` 表达. 可映射操作保留原 HTTP 参数含义, 不增加额外业务限制. `tools/list` 的 `unsupported` 列表以 operationId、method、path、reason 明确报告不支持操作, 其他可映射工具仍可使用; 文档整体无效则明确报错, 不伪装成有效的空工具集.

### MCP 协议与客户端

入口采用 Streamable HTTP, 每个请求通过独立 POST 返回 JSON. 支持当前 `2026-07-28` 协议及 `2025-11-25` 初始化协议, 不创建跨请求 MCP session. 协议以 [官方版本约定](https://modelcontextprotocol.io/specification/2026-07-28/basic/versioning) 和 [HTTP 传输约定](https://modelcontextprotocol.io/specification/2026-07-28/basic/transports/streamable-http) 为依据.

当前协议通过 `server/discover` 公开发现版本、能力与服务身份, 不要求先初始化. 每个请求在 `params._meta` 提供 `io.modelcontextprotocol/protocolVersion` 和 `io.modelcontextprotocol/clientCapabilities`; `io.modelcontextprotocol/clientInfo` 可选, 提供时包含 name 与 version. HTTP 请求设置 `MCP-Protocol-Version`、`Mcp-Method`, 分别与 body 中协议版本和 method 一致. `tools/call` 另设 `Mcp-Name` 对应 `params.name`, `resources/read` 对应 `params.uri`. name 或 URI 含非 ASCII、首尾空白或 Base64 sentinel 时, 按协议使用 `=?base64?<UTF-8 Base64>?=` 头值. 工具 Schema 含 `x-mcp-header` 注解时, 按协议镜像对应 `Mcp-Param-*` 并核对请求体.

例如公开发现请求的 HTTP 头包含:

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

`2025-11-25` 客户端以 `initialize` 携带 protocolVersion、capabilities 与 clientInfo, 取得协商版本后发送 initialized 通知; 后续请求的 HTTP 头设置 `MCP-Protocol-Version: 2025-11-25`. 每次工具调用仍单独携带业务凭据. 当前协议的必需头缺失/不匹配返回 HTTP 400 和 `-32020`; 不支持版本返回 HTTP 400 和 `-32022`, 包含 supported/requested; 未实现方法返回 HTTP 404 和 `-32601`. 请求 ID 为字符串或整数, 不使用 null. 工具输入形状错误与业务执行错误分别遵循 MCP 错误和 `isError` 语义.

### 开发、打包与版本一致性

接口新建、变更、删除或调用行为变化时, 本地开发 Agent 同步维护描述并用实际业务结果核对. 选择源码分析、类型、已有测试和实际调用等依据的方式由任务决定; 有副作用的验证沿用任务授权和测试环境边界. 构建、`pack` 和运行时不调用模型, 不需要生成描述用的模型凭据.

`dev` 允许 OpenAPI 或调用 Skill 缺失、无效时继续调试业务, 对应自描述能力返回明确 503. `pack` 要求资源完整, 确定性检查 JSON/Skill 格式、可解析引用和操作标识等, 失败时指出资源或位置并结束. 结构校验不能证明任意 handler 的全部语义; 开发交付仍需核对描述、HTTP 与可映射 MCP 操作的真实行为一致. 仅某操作不支持 MCP 映射不等同于整个 OpenAPI 无效.

代码、配置和描述作为同一代次切换, 只修改描述也会触发更新. 构建失败继续服务旧代次时, 使用旧代码及旧描述快照; 运行时不直接读取工作目录中尚未生效的新资源. 回滚恢复对应代次的完整资源. 当前代次资源缺失、损坏或无法使用时明确报告 503, 不用旧描述代替新代码的描述, 也不回退业务 handler. 本次采用首版统一交付契约, 不为旧 cell 缺少资源设计兼容旁路.

## 项目配置

`cell.json` 是唯一项目配置文件, 位于业务 `Cargo.toml` 同目录. 文件可省略, `{}` 使用全部默认值. 字段可按需填写; JSON Schema 随开发套件提供于 `schema/cell.schema.json`, 也可通过 `cell schema` 查看.

| 字段 | 含义与默认行为 |
| --- | --- |
| `name` | cell 名称, 默认使用 Cargo 包名 |
| `auth` | `private` 为默认值; `public` 允许匿名调用 |
| `cors` | 默认 `false`; 可设 `true` 或指定允许来源、方法和请求头的对象 |
| `env` | 非敏感环境变量及其字符串默认值 |
| `secrets` | 必需机密环境变量的名称数组; 不填写值 |
| `limits` | 可选的请求资源配额 |
| `execution` | 默认 `{"mode":"ephemeral"}`; 可信长 I/O 服务可选择 `shared` |
| `self_description` | 默认 `{"hidden":false}`; 公开该 cell 自描述, 设为隐藏时整个保留子树返回 404 |
| `$schema` | 可选的编辑器 Schema 引用 |

名称与 space 使用 `1..=128` 个 `[A-Za-z0-9._-]` 字符, 且不能为 `.` 或 `..`. 配置未知字段、非法变量名、重复机密名称和 `env`/`secrets` 重叠会被拒绝, 错误指出字段而不输出机密值.

非敏感配置示例:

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

启动 `dev` 时, `secrets` 中每个变量都必须由本地环境提供非空值. `pack` 只保留名称声明, 不需要提供机密值. 示例中的域名和变量是接入业务上游时的占位示例, 不影响前面的最小 cell.

### 环境变量与机密

业务代码每次请求通过 `std::env::var` 读取配置. 本地 `dev` 只注入 `env` 和 `secrets` 声明的变量, 不继承整个宿主机环境. 生产运行环境还可提供平台显式共享的变量, 具体值由部署方确定. 本地同名值优先级为:

`cell.json 的 env 默认值` < `项目 .env` < `启动 CLI 的进程环境`

例如, `cell.json` 已声明 `GREETING` 时, 可在项目 `.env` 写入 `GREETING=hello locally`, 或在当前终端设置 `GREETING` 覆盖它. 业务凭据通过声明在 `secrets` 中的名称从 `.env` 或进程环境读取. `.env` 与宿主进程环境中未声明的变量都会安全忽略, 不注入业务, 因此多个项目可以使用含有其他服务变量的环境文件.

项目配置中的变量名符合 `[A-Za-z_][A-Za-z0-9_]*`. `CELL_` 前缀由运行环境保留,
其中 `CELL_SPACE_SECRET` 可显式声明, 其他保留变量不能在 `env` 或 `secrets` 中声明.
需要 Space 级访问能力的业务应将 `CELL_SPACE_SECRET` 放入 `secrets`, 由本地环境或
私有部署配置提供; 获得此值意味着获得对应 Space 权限. 未声明的变量不会注入业务.
运行环境提供 `CELL_SPACE`, 并在配置了 cell 调用密钥时提供 `CELL_SECRET`; 不将这些值写入响应或日志.

`cell dev` 自动将 `/.env` 和 `/.cell/` 加入项目 `.gitignore`. `.env`、业务凭据、私有 curl 配置不得提交代码仓, 机密值不得出现在打包制品、错误响应或日志中. 本地调用鉴权由 CLI 管理, 与业务 `secrets` 变量分开.

### 执行模式与配额

| 配置 | 默认值 | 意义 |
| --- | --- | --- |
| `limits.max_concurrency` | `64` | cell 的请求并发上限 |
| `limits.cpu_ms` | `200` | 纯计算预算; 等待出站网络期间不扣减 |
| `limits.wall_ms` | `10000` | 单次请求总耗时上限 |
| `limits.memory_mib` | `32` | 单实例内存上限 |
| `limits.max_body_bytes` | `4194304` | 请求与响应报文大小上限 |

配额取正整数. `ephemeral` 为每请求独立执行的默认模式. 自有、可信且经过验证的长 I/O 服务可选择 `shared`, 业务仍保持无状态:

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

上述三个 shared 参数分别允许 `1..=1024`、`1..=1000000`、`100..=3600000`, 省略时使用示例中的默认值. 修改 `cell.json` 后, 本地 dev 会话自动应用配置. 两种模式下的业务结果都需要通过实际请求验证.

## 开发命令

```sh
# 在任意目录一键初始化独立 cell 工程 (默认保护已有冲突文件, 可选 --force 覆盖)
cell init my-cell
cell init my-cell --auth public

# 在业务 crate 根目录, 自动构建并监视更新
cell dev

# 从其他目录选择业务项目
cell dev --manifest-dir /path/to/my-cell

# 按需固定本地路由身份或回环监听地址
cell dev --space local --cell my-cell --bind 127.0.0.1:8080

# 单次构建后运行, 不监视后续变化
cell dev --no-watch

# 选择另一个本地环境文件
cell dev --env-file /path/to/local.env

# 本地 mock 位于回环地址时显式允许访问
cell dev --outbound-allow-cidr 127.0.0.1/32

# 自动对接当前本地 dev 会话调用 HTTP (自动处理本地鉴权且不打印密钥)
cell invoke /hello -q name=cell
cell invoke /echo --body-json '{"message":"hello"}'
cell invoke /hello --json

# 显式指定目标 cell 基址 (可通过 CELL_ACCESS_SECRET 或 --secret-env 提供凭据)
cell invoke /hello --url http://127.0.0.1:18080/local/my-cell

# 通过 _cell/mcp 验证工具发现与调用
cell invoke --mcp-discover
cell invoke --mcp-list
cell invoke --mcp hello --args '{"query":{"name":"cell"}}'

# 自动构建并生成开发制品
cell pack
cell pack --manifest-dir /path/to/my-cell --output /path/to/my-cell.tar.gz

# 查看或导出项目配置 Schema
cell schema
cell schema --output cell.schema.json
```

开发套件未安装到 `PATH` 时, 将这里的 `cell` 替换为 `"$CELL_REPO/bin/cell"`. `--manifest-dir` 默认当前目录, `--cell` 可覆盖本次 cell 名称. `dev` 默认监听回环地址, 显式 `--bind` 可选择用于局域网预览的监听地址. 默认 `.env` 可缺省, 显式选择的环境文件应存在. `--env-file` 的相对路径以业务项目目录为基准; `--output` 的相对路径以执行命令时的工作目录为基准.

`invoke` 的显式远程调用凭据使用 `CELL_ACCESS_SECRET`.

`invoke` 展示状态码、耗时、`x-cell-error` (平台错误标识) 与 `x-request-id`, 并格式化 JSON 响应; `--json` 输出结构化结果便于脚本或 Agent 判断. 网络失败、平台错误 (`x-cell-error`) 或 MCP 协议/工具错误 (`isError`) 时退出码为非 0; 普通业务非 2xx 默认返回 0, 加 `--fail` 时返回非 0.

`pack` 默认输出业务项目 `.cell/artifacts/<name>.tar.gz`, 包含 `cell.json`、`module.wasm` 和完整的 `_cell/` 公开资源目录. 其中保留机密变量名, 不读取或装入本地机密值. 这是业务开发制品; 单独导出可安装调用 Skill 时才按 frontmatter 名称封装目录. 制品是独立于当前 dev 会话的开发输出, 不调用模型补齐描述.

## 官方云平台发布与管理

Cell 的官方云平台官网为 [cell.cool](https://cell.cool/), 控制面 API 默认为 `https://api.cell.cool`. 使用统一 `cell` 程序完成本地开发、打包、云端发布与线上管理. 客户端通过公开 HTTP API 使用平台, 平台的账号、配额、制品存储和部署由服务端负责.

### 登录与配置

执行 `cell login` 会打开网页. 登录账号并确认后, 发起请求的 CLI 自动建立独立会话, 无需创建或复制 API Token, 也不需要选择权限范围. 无法自动打开浏览器时使用 `--no-browser` 并打开提示的授权链接. 取消、超时和失败不会报告登录成功.

```sh
cell login
cell me
cell space list
cell space use alpha
cell space current
cell logout
```

CLI 与 Web 使用相同账号和当前 Space 角色: Owner 管理成员、邀请和整个 Space 启停, Editor 管理其中资源, Viewer 只读资源. 每个账号都可以管理自己的会话和注销. 角色变更、成员移除和会话撤销由服务端实时判断. `cell session list/revoke` 与 Web 账号安全页管理本人 CLI 会话; `logout` 撤销当前 CLI 会话并清理本机记录, 浏览器会话独立. 远端不可达时仍清除本机记录并明确提示撤销未确认, 可在 Web 本人会话列表完成撤销.

| 设置 | 显式参数 | 环境变量 |
| --- | --- | --- |
| 控制面地址 | `--api-url` | `CELL_API_URL` |
| 本次操作 Space | `--space` | `CELL_SPACE` |
| CLI 配置文件 | `--config` | `CELL_CONFIG` |

平台地址依次取非空参数、环境变量、保存值, 默认 `https://api.cell.cool`. 当前 Space 依次取显式参数、`CELL_SPACE`、`cell space use` 保存的值; `current` 显示实际目标及来源. 默认值按平台和账号隔离, 保存稳定 Space ID. 已不可访问的保存目标要求重新选择, 不会自动切到同名新 Space. 显式名称会先解析为可访问的稳定 ID, 一次命令固定目标. Web 每个标签页以 URL 的 Space ID 为准; Web 和 CLI 各自记住选择.

配置文件选择 `--config` 或 `CELL_CONFIG`, 默认 `$XDG_CONFIG_HOME/cell/config.json`. 未设置 XDG 时, macOS/Linux 使用 `$HOME/.config/cell/config.json`; 原生 Windows 优先 `%APPDATA%/cell/config.json`, 再选 `%USERPROFILE%/.config/cell/config.json` 或 `HOME` 对应路径. CLI 会话凭据按平台和账号保存, Unix 文件权限为 `0600`; 不将其放入业务仓库或制品. 本地 `init/dev/invoke/pack/schema` 不读取云端身份或 Space. `CELL_ACCESS_SECRET` 仅用于受保护业务调用, 与管理会话独立.

### Space 协作与账号生命周期

Owner 使用 `cell invite create --space alpha --role editor` 生成单人链接, 手工发送给对方. 默认有效期 1 天, 可设置有效期并撤销; 对方登录并确认接受后加入 Space, 首次成功加入后链接失效. 预览和已经是成员的账号不会消耗有效链接. `member list/update/remove/leave` 管理成员角色或本人退出, 不支持所有权转让.

Web 后台提供 Space 首页、Cell 详情、Space 设置和账号设置, 复用相同权限与 API. 发布制品由 CLI 完成; Web 支持预建资源、历史版本激活、配置、机密、日志、配额和审计, 不提供制品上传、源码编辑或云端构建.

Owner 可在 Space Settings → General 重命名 Space. 名称同时决定运行域名前缀, 界面在提交前预览新地址; 修改后调用方需更新 HTTP/MCP 地址. Space ID、成员、Cell、发布版本和凭据保持, 无需重新部署. 路由同步临时失败会重试; 管理链接与 CLI 保存的默认 Space 按原 ID 继续定位.

`cell account delete --yes` 申请注销, 首次申请起保留 7 天恢复期. 原管理会话失效, 自有 Space 暂停; 重新登录只可查看状态和取消注销. 取消后保留原账号 ID, 需正常重登并由 Owner 手动恢复 Space. 截止后清理自有 Space 并退出他人的 Space, 保留他人共享资源及其仍使用的制品. 必要清理成功前保留名称, 完成后允许复用, 同名新 Space 使用新 ID, 不继承旧数据和权限. 最终注销后重新注册创建新账号 ID.

### 从本地制品发布

本地先通过业务测试和实际 HTTP/MCP 调用验证; 结束开发会话后打包. 以下 `alpha`、`hello` 为示例名称:

```sh
cell pack --output hello.tar.gz
cell space create alpha
cell deploy --space alpha --cell hello hello.tar.gz
cell cell get --space alpha hello
```

`deploy` 将 `cell pack` 的 `.tar.gz` 直接流式上传, 创建不可变版本, 默认切换生效版本; 平台不接收源码构建任务. 输出包含版本、业务 URL、MCP 地址及 `missing_secrets` 提示. `--no-activate` 只上传并验证版本, 暂不切换流量; `--idempotency-key` 可关联同一次发布的安全重试; `--source-meta` 可传不含机密的 JSON 元信息.

Space 与 Cell 使用 DNS 安全的小写名称, 需要当前成员角色允许并有可用配额. 新建 Cell 或主动轮换时只返回一次调用凭据; Space 凭据通过 `secret rotate --space alpha` 获取, 交由目标环境的机密管理机制保存. 默认 private Cell 的业务调用需要 `X-Cell-Access-Secret`; 公开描述和 MCP 发现可匿名使用, 工具执行继续按业务鉴权检查.

需要首次上线前配置机密时, 可先创建 Cell:

```sh
cell cell create --space alpha hello
printf '%s' "$API_KEY" | cell env set --space alpha --cell hello API_KEY --value-stdin
cell deploy --space alpha --cell hello hello.tar.gz
```

`API_KEY` 由当前进程的机密来源提供. Space 共享变量省略 `--cell`, Cell 级变量覆盖同名 Space 变量. `env list` 仅显示元信息, 不回显明文; `--public` 表示普通配置, 存储仍加密. 代码发版与机密更新分别生效, 轮换机密无需重新打包代码.

### 管理命令

| 命令 | 作用 |
| --- | --- |
| `login/logout/status/me` | 网页授权、独立会话退出、查看账号与状态 |
| `session list/revoke` / `account get/delete/cancel-deletion` | 本人会话、账号与注销恢复 |
| `member list/update/remove/leave` / `invite create/list/revoke/preview/accept` | Space 协作 |
| `space list/create/get/use/current` | 创建、选择 Space 和查询资源配额 |
| `space suspend/resume/audit/rotate-secret` | 停服、恢复、查询操作审计与轮换 Space 凭据 |
| `cell list/create/get/update/delete` | 管理托管 Cell, 调整访问、CORS、自描述隐藏和启用状态 |
| `deploy` / `releases list/activate` / `rollback` | 发布、查看版本与激活不可变历史版本 |
| `env list/set/delete` | 管理 Space 或 Cell 的配置及机密 |
| `secret rotate` | 轮换 Space 或 Cell 的业务调用凭据 |
| `logs` | 按时间、`request_id` 和游标查询运行日志, 依赖平台日志后端 |

```sh
cell releases list --space alpha --cell hello
cell rollback --space alpha --cell hello --version 1
cell --json space list --page-index 0 --page-size 20 --order-by name.asc
```

云端命令的 `--json` 输出原始结构化成功结果, 失败通过 stderr 和非零退出码报告, 包含服务端机器错误码和可关联的 `x-request-id`. 资源列表使用 `page_index`、`page_size` 与有序 `order_by` (`<column>.<asc|desc>`, 多项逗号分隔或重复参数), 返回 `items/page_index/page_size/total_pages/total_items`; 允许的排序字段由对应接口决定. 同项配置或 Cell 设置被修改时返回 `RESOURCE_MODIFIED`, 重新读取后再决定提交. 配置不回显机密; 切换历史版本不回滚当前机密. 日志使用独立时间窗口与游标, 空结果与日志后端不可用分别反馈. CLI 子命令帮助提供完整参数.

部署后按返回的正式地址验证业务 HTTP、`/_cell/openapi.json`、`/_cell/skill.zip` 与 `/_cell/mcp`, 再按用户授权完成后续操作. 官方云平台的轻量资源操作也提供 [Platform MCP](https://api.cell.cool/mcp), 服务名为 `cell`: `initialize` 响应的 `serverInfo.name` 与 `server/discover` 响应的 `_meta["io.modelcontextprotocol/serverInfo"].name` 使用同一名称, `version` 为 API 包版本. 制品上传通过 `cell deploy` 或发布 HTTP 接口完成.

## 业务运行契约

- 入口为 `async fn handle(req: Request) -> Response` 或其他实现 `IntoResponse` 的返回类型, 通过 `cell_sdk::export!(handle)` 导出; 编译目标为 `wasm32-wasip2`, crate 类型为 `cdylib`.
- 业务按 `/{space}/{cell}/{path}` 访问. `req.path()` 已剥离 space/cell 前缀, 空路径规范化为 `/`; Query 参数保持原值. `req.space()`、`req.cell()` 和 `req.request_id()` 提供可信请求上下文.
- `/_cell` 及 `/_cell/` 子树由平台承载自描述, 不作为业务路由使用, 详见前文单 Cell 自描述契约.
- 请求级、用户级与机密数据只保留在请求处理范围内, 不进入跨请求可变全局状态. 配置和凭据逐请求读取, 使相同代码可在两种执行模式下保持一致行为.
- 使用 SDK 的异步出站与等待能力. 依赖原生系统线程或 Socket 的库不能直接用于该 Wasm 目标; 阻塞休眠与无法由运行环境驱动的永不就绪 Future 不适用于此异步入口.
- 出站 HTTP/HTTPS 默认允许公网访问; 本机回环、私网和云元数据受访问边界限制. 为上游设置超时, 对失败进行业务降级; 本地 mock 按需使用命令中的回环放行参数.
- 私有调用凭据通过 `X-Cell-Access-Secret` 提交, 由请求接入层校验后剥离, 业务不读取入站凭据. `req.space()` 与 `req.cell()` 表示目标业务路由, 不表示调用者身份. 业务错误自行返回 HTTP 状态和响应体, 不伪造保留的 `x-cell-error` 响应头.

### 常用 SDK

| API | 用途 |
| --- | --- |
| `Request` | `method()`、`path()`、`query()`、`query_param()`、`headers()`、`body()`、`text()`、`json::<T>()` |
| `Response` | `new()`、`text()`、`bytes()`、`json()`、`with_status()`、`with_header()`、`with_body()` |
| `http::OutboundRequest` | `get/post/put/patch/delete(url)`、`header()`、`body()`、`json()`、`timeout_ms()` |
| `http::send(req).await` | 单次异步出站 HTTP |
| `http::send_all(reqs).await` | 并发出站, 按输入顺序返回结果 |
| `sleep_ms(ms).await` | 异步等待 |

业务示例:

```rust
use cell_sdk::http::{self, OutboundRequest};

let requests = vec![
    OutboundRequest::get("https://example.com/a").timeout_ms(3000),
    OutboundRequest::get("https://example.com/b").timeout_ms(3000),
];
let results = http::send_all(requests).await;
```

原生单元测试使用 `futures::executor::block_on` 驱动 handler, 覆盖路由、输入校验与业务降级. 非 Wasm 目标的出站请求返回 `unsupported_target`, 真实出站行为需要在 `cell dev` 中验证.

## 验证与排错

在业务项目运行 `cargo test`, 并通过 `cell dev` 与 `cell invoke` 实测核心 HTTP 行为、环境覆盖与鉴权边界. 新增自描述交付还需核对匿名读取、MCP 发现与调用、描述和 HTTP 的一致性, 涉及隐藏或失败恢复时验证对应行为. 需要交付开发制品时运行 `cell pack`, 核对输出包含预期代码、配置与入库描述资源, 且没有机密值.

| 现象 | 检查点 |
| --- | --- |
| 首次启动失败 | CLI 报告的配置字段、必需变量或 Rust 构建错误 |
| 修改后仍返回旧行为 | 终端中的重建结果; 构建失败会保留上一版服务 |
| `401 UNAUTHORIZED` | 采用当前 dev 会话输出的 curl 配置, 或确认项目是否应为 `public` |
| `404 CELL_NOT_FOUND` | 使用 CLI 输出的 space/cell URL; 业务自己的 `404` 由 handler 路由决定 |
| `/_cell/` 下返回 `404` | 检查正式路径及 `self_description.hidden`; 保留路径不进入业务 handler |
| 自描述或 MCP 返回 `503` | 描述缺失、格式/引用错误或当前代次资源不可用; 本地业务调试可继续, `pack` 必须修复完整资源 |
| 工具发现报告不支持某操作 | 查看该操作的映射诊断, 按原 OpenAPI 直接调用 HTTP 或调整实际需要的接口; 其他可映射工具继续可用 |
| `413 PAYLOAD_TOO_LARGE` / `502 RESPONSE_TOO_LARGE` | 报文大小与 `limits.max_body_bytes` |
| `429 TOO_MANY_REQUESTS` | cell 的并发量与 `limits.max_concurrency` |
| `502 EXECUTION_FAILED` | 业务 panic、内存超限或不受支持的异步操作 |
| `504 EXECUTION_TIMEOUT` | 纯计算预算、慢上游请求与总耗时配额 |

运行环境产生的错误带 `x-cell-error` 和 `x-request-id`, 响应为 `{ "name", "message", "data" }`. 诊断时使用错误码与请求 ID, 保持机密值不进入日志和反馈材料.
