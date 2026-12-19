import { test } from "node:test"
import assert from "node:assert/strict"
import { miniProgram, webHandler, webClient, workspaceClient } from "./identity.mjs"
const binding = "998a9312-55b1-415f-9230-037c82315e37"
const session = binding + "." + "a".repeat(43)
const config = { space: "folio", origin: "https://reader.example", applicationId: binding,
  redirectUri: "https://reader.example/auth/callback" }

test("mini program coalesces login, scopes its session and clears on rejection", async () => {
  let logins = 0
  const wx = {
    login: args => { ++logins; args.success({ code: "one-time" }) },
    request: ({ url, header, data, success }) => {
      let result
      if (url.endsWith("/start")) result = { binding_id: binding, binding: "proof", state: "state" }
      else if (url.endsWith("/complete")) {
        assert.equal(data.binding_id, binding)
        assert.equal(data.code, "one-time")
        result = { session_token: session, account: { id: 1 } }
      } else {
        assert.equal(header["X-Cell-Session"], session)
        if (url.endsWith("/account")) return success({ statusCode: 401 })
        if (!url.endsWith("/revoke")) {
          assert.equal(url, "https://folio.run.cell.cool/books/family")
          assert.equal(header["X-Cell-Workspace"], binding)
        }
        result = { status: "confirmed", revoked: true }
      }
      success({ statusCode: 200, data: result })
    },
  }
  const client = miniProgram(config, wx)
  const [a, b] = await Promise.all([client.login(), client.login()])
  assert.deepEqual(a, b)
  assert.equal(logins, 1)
  await client.request("books", "/family", { workspace: binding })
  for (const path of ["/..", "//evil.example/", "/%2e%2e", "/a\\b"]) {
    await assert.rejects(client.request("books", path))
  }
  await assert.rejects(client.auth("account"), { status: 401 })
  await assert.rejects(client.request("notes", "/"), { status: 401 })
  await client.login()
  await client.logout()
  await assert.rejects(client.auth("account"), { status: 401 })
})

test("Web server requires a trusted POST and binds the callback to HttpOnly cookies", async () => {
  const handle = webHandler(config, async (url, options) => {
    assert.equal(options.redirect, "error")
    if (url.endsWith("/start"))
      return Response.json({ authorization_url: "https://accounts.example", binding: "nonce", state: "state", binding_id: binding })
    if (url.endsWith("/complete")) {
      assert.equal(JSON.parse(options.body).binding, "nonce")
      return Response.json({ session_token: session, account: { id: 1 }, session: { expires_at: new Date(Date.now() + 60000) } })
    }
    assert.equal(options.headers["x-cell-session"], session)
    return Response.json({ ok: true })
  })
  const post = (action, data, cookie = "", origin = config.origin) =>
    handle(new Request(config.origin, { method: "POST", headers: { origin, cookie, "x-cell-intent": "app" },
      body: JSON.stringify({ action, data }) }))
  assert.equal((await post("start", {}, "", "https://other.example")).status, 403)
  const start = await post("start")
  const flow = start.headers.get("set-cookie").split(";")[0]
  assert.equal((await post("complete", { state: "wrong" }, flow)).status, 403)
  const result = await post("complete", { state: "state", code: "code" }, flow)
  assert.deepEqual(await result.json(), { account: { id: 1 } })
  const cookie = result.headers.getSetCookie().find(v => v.includes(session))
  assert.match(cookie, /^__Host-cell_app_.*; Secure; HttpOnly; Path=\/; SameSite=Lax/)
  assert.equal((await post("account", {}, cookie.split(";")[0])).status, 200)
  assert.equal((await post("account", {})).status, 401)
})

test("pending logout clears local sessions without confirming a remote revoke", async () => {
  const pending = { status: "pending", revoked: false, operation_id: binding }
  const client = miniProgram(config, {
    login: ({ success }) => success({ code: "once" }),
    request: ({ url, success }) => success(url.endsWith("/revoke")
      ? { statusCode: 202, data: pending }
      : { statusCode: 200, data: { binding_id: binding, session_token: session } }),
  })
  await client.login()
  await assert.rejects(client.logout(), { code: "OPERATION_PENDING", operationId: binding })
  await assert.rejects(client.auth("account"), { status: 401 })
  const handle = webHandler(config, async () => Response.json(pending, { status: 202 }))
  const res = await handle(new Request(config.origin, {
    method: "POST", body: JSON.stringify({ action: "revoke" }),
    headers: { origin: config.origin, "x-cell-intent": "app", cookie: "__Host-cell_app_folio_" + binding + "=" + session },
  }))
  assert.equal(res.status, 202)
  assert.deepEqual(await res.json(), { code: "OPERATION_PENDING", operation_id: binding })
  assert.match(res.headers.get("set-cookie"), /Max-Age=0/)
})

test("mini program keeps the account after a rejected business call, clears explicit revokes", async () => {
  const client = miniProgram(config, {
    login: ({ success }) => success({ code: "once" }),
    request: ({ url, success }) => {
      if (url.endsWith("/family"))
        return success({ statusCode: 401, header: { "x-request-id": "business" } })
      if (url.endsWith("/revoke"))
        return success({ statusCode: 200, data: { status: "confirmed", revoked: true } })
      success({ statusCode: 200, data: { binding_id: binding, session_token: session, account: { id: 1 } } })
    },
  })
  await client.login()
  await assert.rejects(client.request("books", "/family", { workspace: binding }),
    { status: 401, requestId: "business" })
  assert.equal((await client.auth("account")).account.id, 1)
  assert.equal((await client.auth("revoke")).revoked, true)
  await assert.rejects(client.auth("account"), { status: 401 })
})

test("logout detaches unfinished login and revokes only its late result", async () => {
  const waiting = []
  const revoked = []
  let count = 0
  const client = miniProgram(config, {
    login: ({ success }) => success({ code: String(++count) }),
    request: ({ url, header, success }) => {
      if (url.endsWith("/complete")) return waiting.push(success)
      if (url.endsWith("/revoke")) revoked.push(header["X-Cell-Session"])
      success({ statusCode: 200, data: {
        binding_id: binding, status: "confirmed", revoked: true, used: header["X-Cell-Session"],
      } })
    },
  })
  const old = client.login()
  await new Promise(resolve => setImmediate(resolve))
  await client.logout()
  const fresh = client.login()
  await new Promise(resolve => setImmediate(resolve))
  assert.equal(waiting.length, 2)
  const next = binding + "." + "b".repeat(43)
  waiting[1]({ statusCode: 200, data: { session_token: next } })
  await fresh
  waiting[0]({ statusCode: 200, data: { session_token: session } })
  await assert.rejects(old, /cancelled/)
  assert.deepEqual(revoked, [session])
  assert.equal((await client.auth("account")).used, next)
})

test("Web flow limits applications, pins the selected instance, validates rotated session binding", async () => {
  const other = "f1791d78-c06e-455a-82b8-242c829811c4"
  const key = "__Host-cell_app_folio_" + binding + "_" + binding + "=" + session
  const handle = webHandler({ ...config, bindingId: binding, additionalApplicationIds: [other] },
    async (url, options) => {
      assert.equal(options.headers["x-cell-session"], session)
      if (url.endsWith("/family")) return Response.json({}, { status: 401 })
      assert.equal(JSON.parse(options.body).application_id, other)
      if (url.endsWith("/start"))
        return Response.json({ authorization_url: "https://accounts.example", binding: "proof", state: "state", binding_id: binding })
      return Response.json({ session_token: other + "." + "a".repeat(43), session: { expires_at: new Date(Date.now() + 60000) } })
    })
  const post = (body, cookie = key) => handle(new Request(config.origin, {
    method: "POST", headers: { origin: config.origin, cookie, "x-cell-intent": "app" },
    body: JSON.stringify(body),
  }))
  const rejected = await post({ action: "request", method: "GET", cell: "books", path: "/family" })
  assert.equal(rejected.status, 401)
  assert.equal(rejected.headers.has("set-cookie"), false)
  const start = { action: "start", data: { intent: "bind", application_id: other } }
  assert.equal((await post({ action: "start", data: { application_id: "unknown" } })).status, 400)
  assert.equal((await post(start, "")).status, 401)
  const flow = (await post(start)).headers.get("set-cookie").split(";")[0]
  const callback = await post({ action: "complete", data: { code: "code", state: "state", application_id: binding } }, key + "; " + flow)
  assert.equal(callback.status, 502)
  assert.equal(callback.headers.getSetCookie().length, 1)
  assert.match(callback.headers.get("set-cookie"), /_flow=;.*Max-Age=0/)
})

test("workspace creation exposes stable IDs on a lost reply without retrying", async () => {
  const sent = []
  const teams = workspaceClient(async (action, data) => {
    assert.equal(action, "workspace")
    sent.push(data)
    if (sent.length === 1) throw new Error("No reply")
    return { workspace_id: data.workspace_id, version: 1, name: data.name }
  })
  const input = { name: "Team", description: "Winter release" }
  const error = await teams.create(input).catch(e => e)
  assert.equal(sent.length, 1)
  assert.equal(error.workspaceId, sent[0].workspace_id)
  assert.equal(error.operationId, sent[0].operation_id)
  assert.notEqual(error.operationId, error.workspaceId)
  const result = await teams.create({ ...input, workspace_id: error.workspaceId, operation_id: error.operationId })
  assert.deepEqual(sent[0], sent[1])
  assert.ok(!("expected_version" in sent[0]))
  assert.equal(result.workspace_id, error.workspaceId)
  assert.equal(result.operation_id, error.operationId)
  assert.notEqual((await teams.create(input)).workspace_id, result.workspace_id)
})

test("workspace actions use explicit scopes, roles and version guards", async () => {
  const id = crypto.randomUUID(), actor = crypto.randomUUID(), offer = crypto.randomUUID()
  const sent = []
  const teams = workspaceClient(async (_, body) => { sent.push(body); return {} })
  const guard = { expected_version: 4 }
  await teams.get(id)
  await teams.update(id, { ...guard, name: "Renamed", description: null })
  await teams.invite(id, { ...guard, role: "editor", expires_in_secs: 3600 })
  await teams.revokeInvite(id, offer, guard)
  await teams.changeRole(id, actor, "viewer", guard)
  await teams.remove(id, actor, guard)
  await teams.transfer(id, actor, guard)
  await teams.cancelTransfer(id, offer, guard)
  await teams.acceptTransfer(id, offer, guard)
  await teams.leave(id, guard)
  await teams.delete(id, { ...guard, confirm: true })
  assert.deepEqual(sent.map(d => d.action), [
    "get", "update", "invite", "revoke", "change", "remove", "transfer",
    "cancel_transfer", "accept_transfer", "leave", "delete",
  ])
  assert.ok(sent.every(d => d.workspace_id === id))
  assert.ok(!sent[0].operation_id)
  assert.equal(new Set(sent.slice(1).map(d => d.operation_id)).size, 10)
  assert.equal(sent[1].description, null)
  assert.equal(sent[2].expires_in_secs, 3600)
  assert.equal(sent[3].invite_id, offer)
  assert.equal(sent[4].role, "viewer")
  assert.ok(sent.slice(1).every(d => d.expected_version === guard.expected_version))
  assert.equal(sent[6].account_id, actor)
  assert.equal(sent[8].offer_id, offer)
  assert.equal(sent.at(-1).confirm, true)
  await teams.preview("one-time")
  await teams.accept("one-time")
  assert.equal(sent.at(-1).secret, "one-time")
  assert.ok(!("expected_version" in sent.at(-1)))
  assert.equal(sent.at(-2).action, "preview")
  const count = sent.length
  for (const invalid of [
    teams.changeRole(id, actor, "owner", guard), teams.invite(id, { ...guard, role: "owner" }),
    teams.invite(id, { ...guard, role: "viewer", expires_in_secs: 0 }),
    teams.get(""), teams.create({ name: "Invalid", operation_id: "wrong" }),
    teams.update(id, { name: "Missing version" }), teams.invite(id, { role: "editor" }),
    teams.revokeInvite(id, offer), teams.changeRole(id, actor, "viewer"), teams.remove(id, actor),
    teams.transfer(id, actor), teams.acceptTransfer(id, offer, { expected_version: 1.5 }),
    teams.cancelTransfer(id, offer), teams.leave(id), teams.delete(id, { confirm: true }),
    teams.delete(id, guard), teams.delete(id, { ...guard, confirm: "true" }),
  ]) await assert.rejects(invalid)
  assert.equal(sent.length, count)
})

test("workspace paging preserves field order, scope and exact page counts", async () => {
  const requests = []
  const teams = workspaceClient(async (_, data) => {
    requests.push(data)
    return { items: [], page_index: data.page_index, page_size: data.page_size, total_items: 0, total_pages: 0 }
  })
  await teams.list({ page_size: 5, page_index: 1, order_by: ["name.asc", "workspace_id.desc"] })
  await teams.members(binding, { order_by: ["role.desc"] })
  await teams.inviteHistory(binding, { order_by: ["status.asc", "expires_at.desc"] })
  assert.deepEqual(requests[0], { action: "list", page_index: 1, page_size: 5, order_by: ["name.asc", "workspace_id.desc"] })
  assert.deepEqual(requests[2], {
    action: "invite_history", workspace_id: binding, page_index: 0, page_size: 20,
    order_by: ["status.asc", "expires_at.desc"],
  })
  for (const params of [{ page_index: 2 ** 53 }, { page_size: 101 }, { page_size: -1 }, { order_by: "name.asc" },
    { order_by: ["id.asc"] }, { order_by: ["role.desc"] }, { order_by: ["name.asc", "name.desc"] }, { order_by: ["name.other"] }])
    await assert.rejects(teams.list(params))
  assert.equal(requests.length, 3)
  for (const total_items of [2 ** 53, 1]) {
    const broken = workspaceClient(async () => ({
      items: [], page_index: 0, page_size: 20, total_items, total_pages: Math.ceil(total_items / 20),
    }))
    await assert.rejects(broken.list())
  }
})

const blockers = [{ workspace_id: binding, name: "Studio", status: "active", version: 1 }]

test("Mini Program workspace calls reuse the app session and optional UUID source", async () => {
  const ids = [crypto.randomUUID(), crypto.randomUUID()]
  const client = miniProgram({ ...config, randomUUID: () => ids.shift() }, {
    login: ({ success }) => success({ code: "once" }),
    request({ url, success, header, data }) {
      if (url.endsWith("/workspace")) {
        assert.equal(header["X-Cell-Session"], session)
        if (data.action === "create") return success({ statusCode: 200, data: { workspace_id: data.workspace_id } })
        return success({ statusCode: 409, data: {
          name: "OWNERSHIP_BLOCKED", data: { workspaces: blockers },
        } })
      }
      success({ statusCode: 200, data: { binding_id: binding, session_token: session } })
    },
  })
  const [workspace_id, operation_id] = ids
  await client.login()
  assert.deepEqual(await client.workspaces.create({ name: "Studio" }), { workspace_id, operation_id })
  await assert.rejects(client.auth("workspace", { action: "close", operation_id: crypto.randomUUID(), confirm: true }), {
    workspaces: blockers,
  })
})

test("Web workspace client uses the same-origin handler and retains safe ownership blockers", async () => {
  const key = "__Host-cell_app_folio_" + binding + "=" + session
  const handle = webHandler(config, async (url, options) => {
    assert.equal(options.headers["x-cell-session"], session)
    if (url.endsWith("/document")) {
      assert.equal(options.headers["x-cell-workspace"], binding)
      return Response.json({ text: "Shared" })
    }
    const op = JSON.parse(options.body)
    if (op.action === "invite") {
      assert.equal(op.role, "editor")
      assert.equal(op.expected_version, 1)
      return Response.json({
        workspace_id: op.workspace_id, version: 2,
        invite: { workspace_id: op.workspace_id, created_by: binding }, secret: "once",
      })
    }
    return Response.json({ name: "OWNERSHIP_BLOCKED", data: {
      workspaces: blockers,
    } }, { status: 409, headers: { "x-request-id": "check" } })
  })
  const client = webClient("/api/auth", (path, options) => {
    assert.equal(path, "/api/auth")
    assert.equal(options.redirect, "error")
    assert.equal(options.credentials, "same-origin")
    return handle(new Request(config.origin + path, {
      ...options, headers: { ...options.headers, origin: config.origin, cookie: key },
    }))
  })
  for (const path of ["//elsewhere.example", "/../path", "/bad\\path", "https://reader.example/"])
    assert.throws(() => webClient(path))
  const invite = await client.workspaces.invite(binding, { role: "editor", expected_version: 1 })
  assert.equal(invite.version, 2)
  assert.equal(invite.invite.workspace_id, binding)
  assert.equal(invite.secret, "once")
  assert.deepEqual(await client.request("team-docs", "/document", { workspace: binding }), { text: "Shared" })
  await assert.rejects(client.auth("workspace", { action: "close", operation_id: crypto.randomUUID(), confirm: true }), {
    code: "OWNERSHIP_BLOCKED", status: 409, requestId: "check",
    workspaces: blockers,
  })
})
