//! Concurrent outbound HTTP fan-out & proxy example using WASI 0.3 (`p3`) async.
//!
//! # Statelessness Audit (`ephemeral` & `shared` Safe)
//!
//! Contains **ZERO** request-scoped global or `static` mutable state. Reads proxy configuration
//! per request from `std::env::var` and executes concurrent outbound fan-outs natively via
//! `cell_sdk::http::send_all(...).await`, so the exact same `.wasm` can switch between
//! `ephemeral` and `shared` modes purely via `cell.json`.

use cell_sdk::http::{self, OutboundRequest};
use cell_sdk::{Request, Response};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
struct FanoutInput {
    urls: Vec<String>,
    #[serde(default)]
    use_proxy: bool,
    #[serde(default)]
    timeout_ms: Option<u64>,
}

#[derive(Deserialize)]
struct FetchInput {
    url: String,
    #[serde(default)]
    timeout_ms: Option<u64>,
}

#[derive(Serialize)]
struct ProxyPayload<'a> {
    target_url: &'a str,
}

#[derive(Serialize)]
struct ItemResult {
    url: String,
    ok: bool,
    status: Option<u16>,
    body: Option<String>,
    error_kind: Option<String>,
    error: Option<String>,
}

#[derive(Serialize)]
struct FanoutOutput {
    count: usize,
    proxy_used: bool,
    results: Vec<ItemResult>,
}

#[derive(Serialize)]
struct ErrorBody<'a> {
    error: &'a str,
}

async fn handle(req: Request) -> Response {
    match req.path() {
        "/fanout" => handle_fanout(&req).await,
        "/fetch" => handle_fetch(&req).await,
        "/download" => handle_download(&req).await,
        _ => Response::json(
            404,
            &ErrorBody {
                error: "use POST /fanout, POST /fetch or GET /download",
            },
        ),
    }
}

async fn handle_fanout(req: &Request) -> Response {
    let input: FanoutInput = match req.json() {
        Ok(parsed) => parsed,
        Err(_) => {
            return Response::json(
                400,
                &ErrorBody {
                    error: "invalid JSON body; expected { \"urls\": [...] }",
                },
            );
        }
    };

    let proxy_base = std::env::var("PROXY_BASE_URL")
        .ok()
        .filter(|s| !s.trim().is_empty());
    let proxy_token = std::env::var("PROXY_TOKEN")
        .ok()
        .filter(|s| !s.trim().is_empty());
    let proxy_used = input.use_proxy && proxy_base.is_some();

    let mut outbound = Vec::with_capacity(input.urls.len());
    for target in &input.urls {
        let mut out_req = if let (true, Some(base)) = (input.use_proxy, proxy_base.as_deref()) {
            let proxy_url = format!("{}/fetch", base.trim_end_matches('/'));
            let mut r = OutboundRequest::post(proxy_url)
                .json(&ProxyPayload { target_url: target })
                .unwrap_or_else(|_| OutboundRequest::post(base));
            if let Some(token) = proxy_token.as_deref() {
                r = r.header("x-proxy-token", token.as_bytes().to_vec());
            }
            r
        } else {
            let mut r = OutboundRequest::get(target.clone());
            if let Some(token) = proxy_token.as_deref() {
                r = r.header("x-upstream-token", token.as_bytes().to_vec());
            }
            r
        };

        if let Some(timeout_ms) = input.timeout_ms {
            out_req = out_req.timeout_ms(timeout_ms);
        }
        outbound.push(out_req);
    }

    let responses = http::send_all(outbound).await;
    let mut results = Vec::with_capacity(responses.len());
    for (url, res) in input.urls.into_iter().zip(responses) {
        results.push(format_item_result(url, res));
    }

    Response::json(
        200,
        &FanoutOutput {
            count: results.len(),
            proxy_used,
            results,
        },
    )
}

async fn handle_fetch(req: &Request) -> Response {
    let (url, timeout_ms) = if let Ok(input) = req.json::<FetchInput>() {
        (input.url, input.timeout_ms)
    } else if let Some(url) = extract_query_param(req.query(), "url") {
        let timeout_ms =
            extract_query_param(req.query(), "timeout_ms").and_then(|raw| raw.parse::<u64>().ok());
        (url, timeout_ms)
    } else {
        return Response::json(
            400,
            &ErrorBody {
                error: "provide JSON {\"url\":\"...\"} or query ?url=...",
            },
        );
    };

    let mut out_req = OutboundRequest::get(url.clone());
    if let Some(ms) = timeout_ms {
        out_req = out_req.timeout_ms(ms);
    }
    let res = http::send(out_req).await;
    Response::json(200, &format_item_result(url, res))
}

async fn handle_download(req: &Request) -> Response {
    let Some(url) = extract_query_param(req.query(), "url") else {
        return Response::text(400, "provide ?url=...");
    };
    let mut request = OutboundRequest::get(url);
    if let Some(ms) = extract_query_param(req.query(), "timeout_ms").and_then(|v| v.parse().ok()) {
        request = request.timeout_ms(ms);
    }
    match http::send_stream(request).await {
        Ok(upstream) if upstream.status() == 200 => upstream
            .forward(&["content-length", "content-encoding", "etag"])
            .with_header("content-type", "application/octet-stream")
            .with_header("content-disposition", "attachment"),
        Err(http::HttpError::Timeout(_)) => Response::text(504, "upstream timed out"),
        _ => Response::text(502, "download unavailable"),
    }
}

fn format_item_result(
    url: String,
    res: Result<http::OutboundResponse, http::HttpError>,
) -> ItemResult {
    match res {
        Ok(resp) => {
            let ok = resp.is_success();
            let status = resp.status();
            let body = String::from_utf8(resp.into_body())
                .unwrap_or_else(|err| String::from_utf8_lossy(err.as_bytes()).into_owned());
            ItemResult {
                url,
                ok,
                status: Some(status),
                body: Some(body),
                error_kind: None,
                error: None,
            }
        }
        Err(err) => ItemResult {
            url,
            ok: false,
            status: None,
            body: None,
            error_kind: Some(err.kind().to_owned()),
            error: Some(err.to_string()),
        },
    }
}

fn extract_query_param(query: Option<&str>, key: &str) -> Option<String> {
    let query = query?;
    for pair in query.split('&') {
        let (k, v) = pair.split_once('=')?;
        if k == key {
            return Some(percent_decode(v));
        }
    }
    None
}

fn percent_decode(raw: &str) -> String {
    let bytes = raw.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let (Some(hi), Some(lo)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2]))
        {
            out.push((hi << 4) | lo);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

cell_sdk::export!(handle);

#[cfg(test)]
mod tests {
    use super::*;
    use cell_sdk::{Headers, Method};

    #[test]
    fn validates_fanout_fetch_and_unknown_routes() {
        let bad_fanout = futures::executor::block_on(handle(Request::new(
            Method::Post,
            "/fanout",
            None,
            None,
            Headers::new(),
            b"not-json".to_vec(),
        )));
        assert_eq!(bad_fanout.status(), 400);

        let bad_fetch = futures::executor::block_on(handle(Request::new(
            Method::Get,
            "/fetch",
            None,
            None,
            Headers::new(),
            Vec::new(),
        )));
        assert_eq!(bad_fetch.status(), 400);

        let bad_download = futures::executor::block_on(handle(Request::new(
            Method::Get,
            "/download",
            None,
            None,
            Headers::new(),
            Vec::new(),
        )));
        assert_eq!(bad_download.status(), 400);

        let not_found = futures::executor::block_on(handle(Request::new(
            Method::Get,
            "/unknown",
            None,
            None,
            Headers::new(),
            Vec::new(),
        )));
        assert_eq!(not_found.status(), 404);
    }
}
