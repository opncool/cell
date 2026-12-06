---
name: http-fanout-cell
description: Call the Cell HTTP fanout example to fetch authorized HTTP targets concurrently or fetch one target and inspect its upstream status, text, or failure.
---

# HTTP fanout cell

Use the cell base URL supplied by the user or current task. Read `<cell-base>/_cell/openapi.json` for the interface and use `<cell-base>/_cell/mcp` for MCP. The example defaults to private; actual business or tool calls need an available scoped `X-Cells-Access-Secret` in the HTTP transport header. Descriptions and MCP discovery are public. Do not place credentials in tool arguments or fabricate a deployment host.

`POST /fanout` fetches the ordered `urls` concurrently. Its MCP tool is `fanout_urls`; an example argument is `{"body":{"urls":["https://example.com"],"timeout_ms":3000}}`. An empty list is accepted and returns zero results. The response `results` retain input order, including duplicate targets.

`use_proxy` defaults to false. When true and `PROXY_BASE_URL` is configured, requests go to that proxy's `/fetch` as POST JSON `target_url`; when no proxy base exists, fetching remains direct. A configured `PROXY_TOKEN` is attached to the proxy or direct targets. Use destinations within the user's authorization; calls create real outbound network traffic. Runtime destination policy and execution budgets still apply.

`POST /fetch` accepts a JSON `url` and optional unsigned `timeout_ms`; its tool is `fetch_url_json`, for example `{"body":{"url":"https://example.com","timeout_ms":3000}}`. `GET /fetch?url=...` maps to `fetch_url_query` with `{"query":{"url":"https://example.com"}}`. This endpoint performs a direct upstream GET without proxy routing or the fanout token. A valid FetchInput JSON body takes precedence over query fields; absent or invalid JSON falls back to query extraction. Query timeout parsing does not trim whitespace and ignores invalid values. Query percent escapes are decoded, while `+` remains a literal plus sign.

The handler dispatches by path and does not enforce GET/POST; the methods above are conventional calls. Unknown JSON fields are ignored. Malformed fanout JSON or missing/incompatible required fields returns business 400. A fetch with neither a valid JSON input nor usable query URL also returns 400. Unknown business paths return 404.

Business HTTP 200 reports that results were collected, not that the upstream requests succeeded. Inspect each result's `ok`, `status`, `body`, `error_kind` and `error`: an upstream non-2xx keeps its status/body with `ok=false`; network, timeout, invalid-target or destination-policy failures have null status/body and an error. `body` is UTF-8 text decoded with replacement, not a parsed upstream JSON object. `count` equals the result count and `proxy_used` indicates the selected proxy path. Use `x-cells-error` and `x-request-id` to identify and correlate platform failures.
