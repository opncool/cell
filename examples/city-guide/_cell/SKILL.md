---
name: city-guide-cell
description: Call the Cell live city guide to find museums and parks for a city, filter and rank indexed places, and inspect available weather, FX, and landmark enrichment.
---

# City guide cell

Use the cell base URL supplied by the user or current task. The interface is at `<cell-base>/_cell/openapi.json` and MCP is at `<cell-base>/_cell/mcp`. The example defaults to private: send an available scoped `X-Cells-Access-Secret` in the HTTP transport header for business or tool calls. Descriptions and MCP discovery are public. Credentials are not tool arguments, and this example name does not identify a deployment host.

Search through `POST /search` using `city_guide_search_json`, for example `{"body":{"city":"Tokyo","category":"museum","sort":"distance_asc","limit":5}}`. The equivalent GET operation is `city_guide_search_query` with query strings, such as `{"query":{"city":"Tokyo","category":"museum","sort":"distance_asc","limit":"5"}}`. POST ignores query fields; GET ignores the request body. POST accepts an empty body or an object, ignores unknown fields, and permits null optional fields.

| Input | Meaning and defaults |
| --- | --- |
| `city` | City to geocode; absent/null defaults to Tokyo. A non-null value is trimmed and must remain nonempty. |
| `q` | Optional place keyword used in upstream search and local matching. Trimmed empty is absent. |
| `district` | Optional substring filter over district, locality, city and street, with ASCII case folding. Trimmed empty is absent. |
| `max_distance_km` | Optional finite nonnegative distance from city center, in kilometres. |
| `category` | Trimmed `all`, `museum` or `park`; absent/null/empty/whitespace defaults to `all`. |
| `sort` | Trimmed `relevance`, `distance_asc` or `name_asc`; absent/null/empty/whitespace defaults to `relevance`. |
| `limit` | Unsigned integer, default 10; the effective value is clamped to 1..50. Input 0 is accepted as 1 and input 51 is accepted as 50. |
| `offset` | Unsigned integer, default 0, applied after filtering and sorting. |

GET uses raw strings for all query fields. Empty or whitespace-only numeric values mean absent; nonempty values are trimmed before parsing. POST numeric fields use JSON numbers, and null means absent. Category/sort are case sensitive after trimming. Duplicate query fields use the first value. Invalid input returns business 400; a geocoding search with no city returns 404; `/search` accepts only GET and POST and otherwise returns 405.

The cell contacts live geocoding, weather, FX, places and landmark services. Geocoding must succeed, and places must succeed for the requested category; otherwise search returns business 502 with upstream details. Weather, FX, landmarks and one of the two categories in an `all` search may fail while usable results still return 200. Check `upstreams` and the presence of optional `weather`, `fx` and landmark data before describing enrichment as available. The API does not guarantee complete venue coverage or a fixed result count.

Results deduplicate nearby records, enrich places with their nearest available landmark, apply filters/ranking, and then apply offset/limit. `total` is the filtered count before pagination, `returned` is `items.length`, and `limit` is the effective clamped value. Empty `items` is a successful empty search when required upstreams succeeded. Non-ASCII place names already matched by the upstream are retained even when an ASCII-style keyword check would not match them locally.

`GET /health` (`city_guide_health`) and `GET /` (`city_guide_root`) return local configuration/context without contacting upstreams; they do not establish upstream readiness. Health routes do not restrict the method. The gateway's `x-cells-error` distinguishes platform failures from business errors, and `x-request-id` correlates diagnostics.
