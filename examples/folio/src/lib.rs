//! Private notes and shelves, with a separate shared family shelf.
use cell_sdk::{Request, Response, resources};
use serde_json::{Value, json};

async fn handle(req: Request) -> Response {
    if req.path() == "/" {
        return Response::json(200, &json!({"signed_in":req.user().is_some()}));
    }
    let Some(user) = req.user() else {
        return Response::text(401, "Sign in to open your shelf");
    };
    let handle = match req.path() {
        "/note" | "/shelf" | "/progress" => resources::user().map(|account| account.kv()),
        "/family" => match user.workspace {
            Some((_, role))
                if req.method().as_str() == "GET" || matches!(role, "owner" | "editor") =>
            {
                resources::workspace().map(|family| family.kv())
            }
            _ => return Response::text(403, "Family access required"),
        },
        _ => return Response::text(404, "Not found"),
    };
    let kv = match handle {
        Ok(kv) => kv,
        Err(e) => return resource_error(e),
    };
    let key = format!("folio{}", req.path());
    let result = match req.method().as_str() {
        "GET" => kv.get::<String>(&key).await.map(|v| json!({"text":v})),
        "PUT" => {
            let Ok(body) = serde_json::from_slice::<Value>(req.body()) else {
                return Response::text(400, "Expected JSON");
            };
            let Some(text) = body["text"].as_str().filter(|v| v.len() <= 8192) else {
                return Response::text(400, "Expected up to 8192 bytes of text");
            };
            kv.set(&key, text).await.map(|_| json!({"saved":true}))
        }
        "DELETE" => kv.delete(&key).await.map(|_| json!({"deleted":true})),
        _ => return Response::text(405, "Use GET, PUT or DELETE"),
    };
    match result {
        Ok(value) => Response::json(200, &value),
        Err(e) => resource_error(e),
    }
}

fn resource_error(e: resources::Error) -> Response {
    Response::json(
        if e.status == 0 { 502 } else { e.status },
        &json!({"name":e.name,"request_id":e.request_id}),
    )
}
cell_sdk::export!(handle);
