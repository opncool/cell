---
name: team-docs
description: Read and update a team's shared document or check its byte quota in a deployed Team Docs Cell.
---

Use the deployment chosen by the user and the application's signed-in transport.
Select the intended workspace explicitly. Pass the session and workspace through
the transport headers `X-Cell-Session` and `X-Cell-Workspace`. Keep the session
out of arguments, logs and output.

Call `GET /plan` to check the selected workspace and its UTF-8 byte quota.
Read `GET /document` before editing. A missing document has null text.
An owner or editor can replace the entire document with `PUT /document` and
a JSON object containing only `text`. An owner can delete the document with
`DELETE /document` when the user asks to remove it. A change of membership
does not remove the document. If access fails, check membership and the
selected team before continuing.

Every member, including a viewer, can check their own reading position with
`GET /progress`. Save it with `PUT /progress` and `{"offset":7}`. Zero resets it.
