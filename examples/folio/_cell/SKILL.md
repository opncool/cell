---
name: folio
description: Read, replace and delete a reader’s private note, reading progress, bookshelf, or shared family reading list on a deployed Folio Cell.
---

# Folio

Use the deployment base supplied by the reader. Read the API description at
`<base>/_cell/openapi.json`. The root shows whether the request has an authenticated reader.
Use the application's scoped session in the transport header `X-Cell-Session`.
For a family shelf, also select the family through `X-Cell-Workspace`.
Keep credentials out of arguments, URLs and output.

Read `/note`, `/progress`, `/shelf` or `/family` with GET. A missing entry has null text.
PUT replaces the entire entry with the supplied JSON text field, up to 8192 UTF-8 bytes.
DELETE removes the selected entry. Only a family owner or editor can change the shared entry.
Private entries follow the signed-in reader within the same Space and Realm.
Switching families leaves the reader's private entries unchanged.
