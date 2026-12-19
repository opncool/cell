/** UUIDs and timestamps are sent as strings. Workspace permissions are app-scoped. */
export type UUID = string
export type MemberRole = "editor" | "viewer"
export type Role = "owner" | MemberRole
export interface Pos<Field extends string = string> {
  page_index?: number
  page_size?: number
  order_by?: `${Field}.${"asc" | "desc"}`[]
}
export interface Paged<T> {
  items: T[]
  page_index: number
  page_size: number
  total_items: number
  total_pages: number
}
export interface Transfer {
  id: UUID
  account_id: UUID
  created_at: string
  expires_at: string
  status: "pending" | "expired"
}
export interface Workspace {
  workspace_id: UUID
  name: string
  description: string | null
  status: "pending" | "active" | "frozen"
  role: Role
  owner_account_id: UUID
  owner_joined_at: string
  joined_at: string
  created_at: string
  updated_at: string
  version: number
  transfer: Transfer | null
}
export interface Member {
  workspace_id: UUID
  account_id: UUID
  display_name?: string | null
  role: Role
  joined_at: string
}
export interface Invite {
  id: UUID
  workspace_id: UUID
  role: MemberRole
  created_at: string
  created_by: UUID
  expires_at: string
}
export interface InviteHistory extends Invite {
  status: "pending" | "used" | "expired" | "revoked"
  creator_name: string | null
  used_at: string | null
  used_by: UUID | null
  used_by_name: string | null
  revoked_at: string | null
}
export interface Preview {
  workspace_id: UUID
  workspace_name: string
  invite_id: UUID
  created_by: UUID
  role: MemberRole
  status: "active" | "used" | "expired" | "revoked"
  expires_at: string
}
export interface CellError extends Error {
  status?: number
  code?: string
  requestId?: string
  operationId?: UUID
  workspaceId?: UUID
  workspaces?: Pick<Workspace, "workspace_id" | "name" | "status" | "version">[]
}

type Operation = { operation_id?: UUID }
type Receipt<T> = Promise<T & { operation_id: UUID }>
/** Supply the version of the workspace the user reviewed. */
type Revision = Operation & { expected_version: number }
type Change = Pick<Workspace, "workspace_id" | "version">
type Profile = { name: string, description?: string | null }
type InviteField = "id" | "role" | "created_at" | "expires_at" | "status" | "creator_name"

export interface Workspaces {
  list(options?: Pos<"name" | "created_at" | "updated_at" | "workspace_id">): Promise<Paged<Workspace>>
  get(id: UUID): Promise<Workspace>
  create(options: Profile & Operation & { workspace_id?: UUID }): Receipt<Workspace>
  update(id: UUID, options: Profile & Revision): Receipt<Workspace>
  members(id: UUID, options?: Pos<"account_id" | "role" | "joined_at">): Promise<Paged<Member>>
  inviteHistory(id: UUID, options?: Pos<InviteField>): Promise<Paged<InviteHistory>>
  invite(id: UUID, options: Revision & { role: MemberRole, expires_in_secs?: number }): Receipt<Change & { invite: Invite, secret: string }>
  revokeInvite(id: UUID, inviteId: UUID, options: Revision): Receipt<Change>
  preview(secret: string): Promise<Preview>
  accept(secret: string, options?: Operation): Receipt<{ workspace: Workspace, joined: boolean }>
  changeRole(id: UUID, accountId: UUID, role: MemberRole, options: Revision): Receipt<Change & Member>
  remove(id: UUID, accountId: UUID, options: Revision): Receipt<Change>
  leave(id: UUID, options: Revision): Receipt<Change>
  transfer(id: UUID, accountId: UUID, options: Revision): Receipt<Workspace>
  acceptTransfer(id: UUID, offerId: UUID, options: Revision): Receipt<Workspace>
  cancelTransfer(id: UUID, offerId: UUID, options: Revision): Receipt<Workspace>
  delete(id: UUID, options: Revision & { confirm: true }): Receipt<Change & { status: "deleted" }>
}
export interface Account {
  id: UUID
  display_name?: string
  [key: string]: unknown
}
export interface SessionClient {
  workspaces: Workspaces
  auth(action: "account"): Promise<{ account: Account, [key: string]: unknown }>
  auth<T = unknown>(action: "account" | "sessions" | "profile" | "workspace" | "unbind" | "revoke", data?: object): Promise<T>
  request<T = unknown>(cell: string, path: string, options?: {
    method?: "GET" | "POST" | "PUT" | "PATCH" | "DELETE"
    data?: unknown
    workspace?: UUID
  }): Promise<T>
  logout(): Promise<unknown>
}
export interface MiniProgramClient extends SessionClient {
  login(): Promise<Account>
}
export type WebClient = SessionClient & {
  auth(action: "start", data?: object): Promise<{ authorization_url: string }>
  auth(action: "complete", data: { state: string, code: string }): Promise<{ account: Account }>
}
interface Config {
  space: string
  applicationId: UUID
  bindingId?: UUID
  api?: string
  runtime?: string
}
interface IdSource { randomUUID?: () => UUID }
interface MiniProgramAPI {
  login(options: { timeout: number, success: (payload: { code: string }) => void, fail: () => void }): unknown
  request(options: {
    url: string
    method: string
    header: Record<string, string>
    data: unknown
    timeout: number
    success: (payload: { statusCode: number, data: unknown, header?: Record<string, string> }) => void
    fail: () => void
  }): unknown
}
export function miniProgram(config: Config & IdSource, wx: MiniProgramAPI): MiniProgramClient
export function webHandler(config: Config & {
  origin: string
  redirectUri: string
  additionalApplicationIds?: UUID[]
}, transport?: typeof fetch): (request: Request) => Promise<Response>
export function webClient(path: string, transport?: typeof fetch): WebClient
export function workspaceClient(
  auth: (action: "workspace", data: Record<string, unknown>) => Promise<unknown>,
  ids?: IdSource,
): Workspaces
