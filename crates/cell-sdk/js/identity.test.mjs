import { test } from "node:test"
import assert from "node:assert/strict"
import { miniProgram, webHandler } from "./identity.mjs"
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
