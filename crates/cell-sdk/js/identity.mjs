// Pin both origins at initialization. Never accept a destination URL from a page.
function origin(value) {
  if (typeof value !== "string" ||
      !/^(?:https:\/\/[a-z0-9.-]+|http:\/\/(?:localhost|127\.0\.0\.1))(?::[0-9]{1,5})?$/.test(value))
    throw new Error("Invalid origin")
  return value
}
function name(value) {
  if (typeof value !== "string" || !/^[a-z0-9][a-z0-9-]{0,62}$/.test(value) || value.includes("--") || value.endsWith("-"))
    throw new Error("Invalid name")
  return value
}
function pathOf(cell, path) {
  if (typeof path !== "string" || !/^\/(?:[A-Za-z0-9_-]+(?:\/[A-Za-z0-9_-]+)*)?$/.test(path))
    throw new Error("Invalid path")
  return name(cell) + path
}
function endpoints({ api = "https://api.cell.cool", runtime, space }) {
  name(space)
  const host = origin(runtime ?? ("https://" + space + ".run.cell.cool"))
  return {
    auth: origin(api) + "/applications/" + name(space) + "/auth/",
    cell: host + (host.startsWith("http:") ? "/" + space : "") + "/",
  }
}
function fail(status, body, requestId) {
  const error = new Error("Cell request failed")
  error.status = status
  error.code = body?.error?.name || body?.name
  error.requestId = requestId
  error.operationId = body?.data?.operation_id
  if (error.code === "OWNERSHIP_BLOCKED") error.spaces = body?.data?.spaces
  throw error
}
function checkReceipt(status, body, revoke) {
  if (status === 202 || body?.status === "pending" || body?.phase === "pending") {
    const error = new Error("Operation awaiting confirmation")
    error.code = "OPERATION_PENDING"
    error.operationId = body?.operation_id
    error.status = 202
    throw error
  }
  if (revoke && (body?.status !== "confirmed" || body.revoked !== true)) fail(502)
}
const operations = ["account", "sessions", "profile", "workspace", "unbind", "revoke"]
const credential = /^[a-f0-9]{8}-(?:[a-f0-9]{4}-){3}[a-f0-9]{12}\.[a-zA-Z0-9_-]{32,512}$/
function scoped(token, binding) {
  return typeof token === "string" && credential.test(token) &&
    (binding == null || token.startsWith(binding + "."))
}
function currentLogout(action, data) {
  return action === "revoke" && !data.session_id && !data.application_id
}

export function miniProgram(config, wx) {
  const url = endpoints(config)
  const target = { application_id: config.applicationId, binding_id: config.bindingId }
  let session, loginPromise, generation = 0
  function send(destination, data, method = "POST", token, workspace, action) {
    const header = { "content-type": "application/json" }
    if (token) header["X-Cell-Session"] = token
    if (workspace) header["X-Cell-Workspace"] = workspace
    return new Promise((resolve, reject) => wx.request({
      url: destination, method, header, data, timeout: 15000,
      success: ({ statusCode, data, header }) => resolve({ statusCode, data, header }),
      fail: () => reject(new Error("Cell unavailable")),
    })).then(({ statusCode, data, header }) => {
      if (statusCode >= 200 && statusCode < 300) {
        if (action) checkReceipt(statusCode, data, action === "revoke" || action === "unbind")
        return data
      }
      if (statusCode === 401 && action && session === token) session = undefined
      fail(statusCode, data, header?.["x-request-id"] ?? header?.["X-Request-Id"])
    })
  }
  function auth(action, data, token) {
    return send(url.auth + action, data, "POST", token, undefined, action)
  }
  function requireSession() {
    if (!session) fail(401)
    return session
  }
  async function exchange(current) {
    const start = await auth("start", target)
    if (!start?.binding_id || (target.binding_id && start.binding_id !== target.binding_id)) fail(502)
    const code = await new Promise((resolve, reject) => wx.login({
      timeout: 10000, success: v => v.code ? resolve(v.code) : reject(new Error("Login cancelled")),
      fail: () => reject(new Error("Login unavailable")),
    }))
    const { account, session_token } = await auth("complete", {
      ...target, binding_id: start.binding_id, state: start.state, binding: start.binding, code,
    })
    if (!scoped(session_token, start.binding_id)) fail(502)
    if (current !== generation) {
      await auth("revoke", {}, session_token)
      throw new Error("Login cancelled")
    }
    session = session_token
    return account
  }
  async function logout(data = {}) {
    generation++
    loginPromise = undefined
    const old = session
    session = undefined
    if (old) return auth("revoke", data, old)
  }
  return {
    login() {
      if (!loginPromise) {
        const attempt = exchange(generation).finally(() => {
          if (loginPromise === attempt) loginPromise = undefined
        })
        loginPromise = attempt
      }
      return loginPromise
    },
    async auth(action, data = {}) {
      if (!operations.includes(action)) throw new Error("Unknown action")
      const token = requireSession()
      if (currentLogout(action, data)) return logout(data)
      const result = await auth(action, data, token)
      if (action === "workspace" && data.action === "close" && session === token) session = undefined
      return result
    },
    async request(cell, path, { method = "GET", data, workspace } = {}) {
      return send(url.cell + pathOf(cell, path), data, method, requireSession(), workspace)
    },
    logout: () => logout(),
  }
}

// Web adapter for a trusted same-origin server. mount behind POST, without CORS.
// The browser sends X-Cell-Intent: app and never receives the upstream credential.
export function webHandler(config, transport = fetch) {
  const url = endpoints(config)
  const site = origin(config.origin)
  const applications = new Set([name(config.applicationId), ...(config.additionalApplicationIds ?? []).map(name)])
  const key = "__Host-cell_app_" + name(config.space) + "_" + name(config.applicationId)
    + (config.bindingId ? "_" + name(config.bindingId) : "")
  const flow = key + "_flow"
  const settings = "; Secure; HttpOnly; Path=/; SameSite=Lax; Max-Age="
  const target = { application_id: config.applicationId, binding_id: config.bindingId,
    redirect_uri: config.redirectUri }
  if (!target.redirect_uri.startsWith(site + "/")) throw new Error("Invalid redirect URI")
  return async function handle(request) {
    const out = new Headers({ "cache-control": "no-store" })
    const respond = (data, status = 200) => Response.json(data, { headers: out, status })
    if (request.method !== "POST" || request.headers.get("origin") !== site ||
        request.headers.get("x-cell-intent") !== "app") return respond({}, 403)
    const cookies = (request.headers.get("cookie") || "").split(";").map(s => s.trim())
    function read(name) {
      const found = cookies.filter(s => s.startsWith(name + "="))
      if (found.length !== 1) return ""
      return found[0].slice(name.length + 1)
    }
    function set(name, value, ttl) { out.append("set-cookie", name + "=" + value + settings + ttl) }
    try {
      const { action, data = {}, cell, path, method, workspace } = await request.json()
      const token = read(key)
      if (!data || typeof data !== "object" || Array.isArray(data)) return respond({}, 400)
      async function send(destination, payload, authenticated, verb = "POST") {
        const headers = { "content-type": "application/json", origin: site }
        if (authenticated) {
          if (!scoped(token, target.binding_id)) fail(401)
          headers["x-cell-session"] = token
          if (workspace) headers["x-cell-workspace"] = workspace
        }
        const res = await transport(destination, {
          method: verb, headers, body: verb === "GET" ? undefined : JSON.stringify(payload),
          redirect: "error", signal: AbortSignal.timeout(15000),
        })
        const body = await res.json().catch(() => ({}))
        const requestId = res.headers.get("x-request-id")
        if (requestId) out.set("x-request-id", requestId)
        if (!res.ok) {
          if (authenticated && action !== "request" && action !== "complete" && res.status === 401) set(key, "", 0)
          fail(res.status, body, requestId)
        }
        if (action !== "request") checkReceipt(res.status, body, action === "revoke" || action === "unbind")
        return body
      }
      if (action === "start") {
        const { intent = "login", application_id = target.application_id, replace_id } = data
        if (!applications.has(application_id) || !["login", "bind", "reauthenticate", "replace"].includes(intent) ||
            (intent === "replace") !== Boolean(replace_id)) return respond({}, 400)
        const r = await send(url.auth + "start", { ...target, application_id, intent, replace_id }, intent !== "login")
        if (!r?.state || !r.binding || !r.binding_id || !r.authorization_url ||
            (target.binding_id && r.binding_id !== target.binding_id)) fail(502)
        set(flow, encodeURIComponent(JSON.stringify([r.state, r.binding, r.binding_id, application_id, intent])), 300)
        return respond({ authorization_url: r.authorization_url })
      }
      if (action === "complete") {
        const pending = read(flow)
        if (!pending) return respond({}, 403)
        const [state, binding, binding_id, application_id, intent] = JSON.parse(decodeURIComponent(pending))
        if (!state || state !== data.state || !applications.has(application_id) ||
            (target.binding_id && binding_id !== target.binding_id)) return respond({}, 403)
        set(flow, "", 0)
        const r = await send(url.auth + "complete", {
          ...target, application_id, binding_id, state, binding, code: data.code,
        }, intent !== "login")
        const ttl = Math.floor((Date.parse(r.session?.expires_at) - Date.now()) / 1000)
        if (!scoped(r.session_token, binding_id) || !(ttl > 0)) fail(502)
        set(key, r.session_token, ttl)
        return respond({ account: r.account })
      }
      if (action === "request" && ["GET", "PUT", "POST", "DELETE", "PATCH"].includes(method))
        return respond(await send(url.cell + pathOf(cell, path), data, true, method))
      if (!operations.includes(action)) return respond({}, 400)
      if (currentLogout(action, data)) {
        set(key, "", 0)
        set(flow, "", 0)
      }
      const result = await send(url.auth + action, data, true)
      if (action === "workspace" && data.action === "close") {
        set(key, "", 0)
        set(flow, "", 0)
      }
      return respond(result)
    } catch (error) {
      return respond({ code: error.code, operation_id: error.operationId, spaces: error.spaces }, error.status || (error instanceof SyntaxError ? 400 : 502))
    }
  }
}
