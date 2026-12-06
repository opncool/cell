---
name: hello-cell
description: Call the Cell hello example to read a greeting, inspect safe request context, echo a payload, or inspect a requested HTTP status.
---

# Hello cell

Use the cell base URL supplied by the user or current task, including its space and cell segments. The authoritative interface is `<cell-base>/_cell/openapi.json`; MCP is at `<cell-base>/_cell/mcp`. Do not infer a deployment host from this example's name.

The example defaults to private. Read this Skill, OpenAPI and MCP discovery anonymously; send an available scoped `X-Cells-Access-Secret` in the HTTP transport header for actual private business or tool calls. Credentials are not tool arguments. A public deployment permits anonymous calls.

The example provides these conventional operations:

| HTTP | MCP tool | Meaning |
| --- | --- | --- |
| `GET /` | `hello_root` | Read the greeting at the cell root |
| `GET /hello` | `hello_message` | Read the same greeting and trusted request context |
| `GET /echo` | `hello_echo_get` | Inspect method, raw query, headers and safe demo context |
| `POST /echo` | `hello_echo_post` | Echo request bytes as text alongside request context |
| `GET /status/{code}` | `hello_status` | Return the requested status, or 400 when its suffix is invalid |

The business handler dispatches by path and does not reject other methods; these are the conventional methods described for callers. Unknown business paths return 404. Platform-reserved `/_cell/` paths are handled separately by Cell.

For example, call `hello_echo_post` with `{"body":{"message":"hello"}}`. Its response `body` is serialized request text, so JSON input is echoed as JSON text rather than returned as a parsed object. Direct HTTP also accepts raw text. Query values are echoed without business interpretation; they cannot select environment variables. Only `GREETING` and `DEFAULT_LOCALE` are exposed in `env`, while platform authentication credentials are stripped before the guest receives headers.

Call `hello_status` with `{"path":{"code":"418"}}` to inspect the demonstration error response. The suffix accepts numeric strings in 100..599; a nonnumeric or out-of-range string produces 400. Some HTTP statuses do not carry a response body. A non-2xx response from this operation can be its intended result. Use `x-cells-error` to distinguish gateway errors from the example's business responses, and preserve `x-request-id` when diagnosing a failure.
