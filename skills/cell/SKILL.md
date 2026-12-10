---
name: cell
description: >-
  使用 Cell 开发、验证、打包和发布无状态 Rust WebAssembly HTTP/MCP 服务,
  并通过统一 cell CLI、公开 API 或平台 MCP 管理官方云端资源.
---

# Cell 开发与发布

围绕用户目标交付可构建、可运行并通过真实业务调用验证的 Cell. 使用同一 `cell` 程序完成本地开发与官方云端发布, 配套维护与实际接口一致的 OpenAPI 和调用 Skill.

先定位业务项目、`cell.json`、所需环境与同版本 SDK/CLI. CLI 可来自开发套件包装器、`CELL_BIN` 或 `PATH`; 使用解析后的实际路径, 使业务项目与开发套件目录可以分开. 按实际操作系统、架构、工具链和发行物选择准备方式; 原生 Windows 使用 PowerShell 与 Windows 工具链, WSL2 使用 Linux 入口. 通过构建和实际 HTTP 结果判断环境是否可用.

使用方法见随包[开发手册](references/development.md), 内容由项目主手册生成. 平台 scopes、分页、错误和 MCP 工具见 [API 参考](references/api-and-mcp.md). 按任务读取需要的部分, 通过实际 CLI 帮助与发行说明核对可用能力. 本套件对应 `v0.6.0`, 可下载程序与验证范围以实际 Release 为准.

业务组织与实现方式由任务决定. 新项目可通过 `cell init` 建立, 以 `cell dev` 和 `cell invoke` 验证 HTTP/MCP, `cell pack` 生成便携制品. 采用 `cell.json` 声明配置与机密名称, 逐请求读取配置, 请求私有数据不进入跨请求可变状态. 机密不进入源码、制品、公开描述、响应或日志.

随业务实现维护 `_cell/openapi.json`、`_cell/SKILL.md` 与所需随包资源, 将整个公开资源目录随源码入库. OpenAPI 表达真实接受范围、默认值和响应; 调用 Skill 帮助消费方判断用途、准备输入并理解结果. 从代码、类型、测试与实际调用取得依据, 明确尚未验证的部分. 描述随接口变化一同更新, 对动态行为和未知输入保留其真实能力空间; 构建与打包不调用模型补齐描述.

`cell login` 会打开浏览器. 登录账号并确认授权后, CLI 自动建立独立会话, 无需创建或复制 API Token. CLI 与 Web 使用相同账号和当前 Space 角色. 通过 `CELL_API_URL` 配置平台地址, 通过 `CELL_CONFIG` 选择 CLI 配置文件. 本地开发不要求云端凭据. CLI 会话凭据与受保护业务调用的 `X-Cell-Access-Secret` 分别使用.

按用户授权和实际资源状态准备 Space、Cell 及必要机密, 使用 `cell deploy` 流式上传 `cell pack` 产物. 需要首次上线前配置机密时可预建 Cell; 优先通过 stdin 传入机密值. 记录只返回一次的业务调用凭据, 核对发布版本、URL、`missing_secrets` 和实际运行结果. Platform MCP 提供轻量资源与诊断操作, 二进制制品通过 CLI 或发布 HTTP 接口上传.

以业务测试、真实本地及正式 HTTP/MCP 调用和必要的打包结果判断交付, 覆盖本次涉及的配置、权限、公开描述与失败行为. 根据需要使用版本查询、回滚、凭据轮换、Space 停用恢复、审计与日志完成运维任务; 重试前结合幂等性和当前状态判断. 平台日志查询依赖实际配置的日志后端. 报告生效版本、已验证结果及未解决依赖.
