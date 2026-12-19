import assert from "node:assert/strict"
import { test } from "node:test"
import { teamDocs } from "./client.mjs"

test("switching teams cannot redirect an open document or a pending save", async () => {
  const client = { request: async (cell, path, options) => ({ cell, path, ...options }) }
  assert.throws(() => teamDocs(client), /Select a workspace/)
  const studio = teamDocs(client, "north")
  const pending = studio.save("New draft")
  const store = teamDocs(client, "south")
  assert.equal((await store.read()).workspace, "south")
  assert.deepEqual(await pending, {
    cell: "team-docs", path: "/document", method: "PUT", data: { text: "New draft" }, workspace: "north",
  })
  assert.equal((await studio.read()).workspace, "north")
  assert.equal((await studio.plan()).path, "/plan")
  assert.equal((await studio.progress()).workspace, "north")
  assert.deepEqual(await store.saveProgress(7), {
    cell: "team-docs", path: "/progress", method: "PUT", data: { offset: 7 }, workspace: "south",
  })
  assert.equal((await store.clear()).method, "DELETE")
})

test("loss of membership never falls back to a personal or different team scope", async () => {
  const scopes = []
  const doc = teamDocs({ request: async (_, path, { workspace }) => {
    scopes.push(workspace)
    throw Object.assign(new Error("Membership removed"), { status: 403 })
  } }, "north")
  await assert.rejects(doc.read(), { status: 403 })
  assert.deepEqual(scopes, ["north"])
})
