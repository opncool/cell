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
  error.code = body?.name
  error.requestId = requestId
  error.operationId = body?.data?.operation_id
  if (error.code === "OWNERSHIP_BLOCKED") error.workspaces = body?.data?.workspaces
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
  const client = {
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
  client.workspaces = workspaceClient(client.auth, config)
  return client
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
      return respond({ code: error.code, operation_id: error.operationId, workspaces: error.workspaces }, error.status || (error instanceof SyntaxError ? 400 : 502))
    }
  }
}

// Browser companion to webHandler. Post only to the application's own origin.
// The browser supplies the HttpOnly cookies and the server checks origin and intent.
export function webClient(path, transport = fetch) {
  if (typeof path !== "string" || !/^\/[A-Za-z0-9_-]+(?:\/[A-Za-z0-9_-]+)*$/.test(path))
    throw new Error("Expected a same-origin handler path")
  async function send(body) {
    const res = await transport(path, {
      method: "POST", credentials: "same-origin", redirect: "error",
      headers: { "content-type": "application/json", "x-cell-intent": "app" },
      body: JSON.stringify(body), signal: AbortSignal.timeout(15000),
    })
    const result = await res.json()
    if (res.status === 202 && result?.code === "OPERATION_PENDING")
      checkReceipt(res.status, result)
    if (!res.ok) fail(res.status, { name: result?.code, data: result }, res.headers.get("x-request-id"))
    return result
  }
  const auth = (action, data = {}) => send({ action, data })
  return {
    auth, workspaces: workspaceClient(auth),
    request: (cell, path, { method = "GET", data, workspace } = {}) =>
      send({ action: "request", cell, path, method, data, workspace }),
    logout: () => auth("revoke"),
  }
}

const uuid = /^[a-f0-9]{8}-(?:[a-f0-9]{4}-){3}[a-f0-9]{12}$/i
function id(value) {
  if (typeof value !== "string" || !uuid.test(value) || value === "00000000-0000-0000-0000-000000000000")
    throw new TypeError("Expected a nonzero UUID")
  return value
}
function integer(value, min = 0, max = Number.MAX_SAFE_INTEGER) {
  if (!Number.isSafeInteger(value) || value < min || value > max) throw new RangeError("Invalid integer")
  return value
}
function assignable(role) {
  if (role !== "editor" && role !== "viewer") throw new TypeError("Expected editor or viewer")
  return role
}
const orders = {
  list: ["name", "created_at", "updated_at", "workspace_id"],
  members: ["account_id", "role", "joined_at"],
  invite_history: ["id", "role", "status", "creator_name", "created_at", "expires_at"],
}

// Both adapters reuse auth("workspace", command). The selected workspace is
// always an explicit argument so overlapping requests cannot change teams.
export function workspaceClient(auth, { randomUUID = () => {
  if (!globalThis.crypto?.randomUUID) throw new Error("Provide a secure randomUUID function or explicit IDs")
  return globalThis.crypto.randomUUID()
} } = {}) {
  const read = (action, data) => auth("workspace", { action, ...data })
  async function page(action, data, { page_index = 0, page_size = 20, order_by = [] } = {}) {
    const seen = new Set()
    integer(page_index)
    integer(page_size, 1, 100)
    if (!Array.isArray(order_by)) throw new TypeError("Expected an order_by array")
    for (const item of order_by) {
      const field = typeof item === "string" && /^(\w+)\.(asc|desc)$/.exec(item)?.[1]
      if (!orders[action].includes(field) || seen.has(field)) throw new TypeError("Invalid order_by")
      seen.add(field)
    }
    const result = await read(action, { ...data, page_index, page_size, order_by })
    if (!Array.isArray(result?.items) || result.page_index !== page_index ||
        result.page_size !== page_size || integer(result.total_pages) !== Math.ceil(integer(result.total_items) / page_size) ||
        result.items.length !== Math.max(0, Math.min(page_size, result.total_items - page_index * page_size)))
      throw new Error("Invalid workspace page")
    return result
  }
  async function write(action, data, { operation_id = randomUUID() } = {}) {
    id(operation_id)
    try {
      const result = await read(action, { ...data, operation_id })
      return { ...result, operation_id }
    } catch (error) {
      // A lost reply is not a reason to send another write with a fresh ID.
      if (error instanceof Error && Object.isExtensible(error)) {
        error.operationId ??= operation_id
        error.workspaceId ??= data.workspace_id
      }
      throw error
    }
  }
  function versioned(action, data, options) {
    const expected_version = integer(options?.expected_version, 1)
    return write(action, { ...data, expected_version }, options)
  }
  return {
    list: options => page("list", {}, options),
    async get(workspaceId) {
      return read("get", { workspace_id: id(workspaceId) })
    },
    async create({ name, description, workspace_id = randomUUID(), operation_id }) {
      return write("create", { name, description, workspace_id: id(workspace_id) }, { operation_id })
    },
    async update(workspaceId, { name, description, ...options }) {
      return versioned("update", { workspace_id: id(workspaceId), name, description }, options)
    },
    async members(workspaceId, options) {
      return page("members", { workspace_id: id(workspaceId) }, options)
    },
    async inviteHistory(workspaceId, options) {
      return page("invite_history", { workspace_id: id(workspaceId) }, options)
    },
    async invite(workspaceId, { role, expires_in_secs, ...options }) {
      if (expires_in_secs !== undefined) integer(expires_in_secs, 1, 604800)
      return versioned("invite", { workspace_id: id(workspaceId), role: assignable(role), expires_in_secs }, options)
    },
    async revokeInvite(workspaceId, inviteId, options) {
      return versioned("revoke", { workspace_id: id(workspaceId), invite_id: id(inviteId) }, options)
    },
    preview: secret => read("preview", { secret }),
    accept: (secret, options) => write("accept", { secret }, options),
    async changeRole(workspaceId, accountId, role, options) {
      return versioned("change", { workspace_id: id(workspaceId), account_id: id(accountId), role: assignable(role) }, options)
    },
    async remove(workspaceId, accountId, options) {
      return versioned("remove", { workspace_id: id(workspaceId), account_id: id(accountId) }, options)
    },
    async leave(workspaceId, options) {
      return versioned("leave", { workspace_id: id(workspaceId) }, options)
    },
    async transfer(workspaceId, accountId, options) {
      return versioned("transfer", { workspace_id: id(workspaceId), account_id: id(accountId) }, options)
    },
    async acceptTransfer(workspaceId, offerId, options) {
      return versioned("accept_transfer", { workspace_id: id(workspaceId), offer_id: id(offerId) }, options)
    },
    async cancelTransfer(workspaceId, offerId, options) {
      return versioned("cancel_transfer", { workspace_id: id(workspaceId), offer_id: id(offerId) }, options)
    },
    async delete(workspaceId, options) {
      if (options?.confirm !== true) throw new TypeError("Workspace deletion requires confirm: true")
      return versioned("delete", { workspace_id: id(workspaceId), confirm: true }, options)
    },
  }
}
