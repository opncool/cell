//! Run with cell dev. There are no platform or environment selectors in this component.
mod recipes;
mod tables;

use cell_sdk::{
    Request, Response, config,
    resources::{self, Model},
};
use serde_json::{Value, json};

fn settings() -> Result<Value, &'static str> {
    let payment_url = config::require("PAYMENT_URL").map_err(|_| "Missing PAYMENT_URL")?;
    let payment_token = config::require("PAYMENT_TOKEN").map_err(|_| "Missing PAYMENT_TOKEN")?;
    if payment_url.is_empty() {
        return Err("PAYMENT_URL must not be empty");
    }
    if payment_token.is_empty() {
        return Err("PAYMENT_TOKEN must not be empty");
    }
    let timeout_ms = config::get("TIMEOUT_MS", "3000")
        .parse::<u64>()
        .map_err(|_| "TIMEOUT_MS must be an integer")?;
    // Only return non-sensitive presentation settings.
    Ok(
        json!({"banner":config::get("WELCOME_BANNER","Welcome"),"promo_label":config::get("PROMO_LABEL","No current offers"),"timeout_ms":timeout_ms}),
    )
}

struct Inventory;
impl resources::TableModel for Inventory {
    const NAME: &'static str = "inventory";
    fn schema() -> Value {
        json!({"fields":{
          "sku":{"type":"string"},
          "qty":{"type":"integer","required":true},
          "title":{"type":"string"},
          "shop":{"type":"string"}
        },"primary":["sku"]})
    }
}
async fn inventory() -> resources::Result<Value> {
    let stock = resources::open_or_create_table::<Inventory>().await?;
    stock
        .query(json!({"pos":{"page_index":0,"page_size":20,"order_by":["sku.asc"]}}))
        .await
}

/// The order and stock change form one transaction. A failed availability
/// check must roll back the order that precedes it.
async fn order(interactive: bool) -> resources::Result<Value> {
    let inventory = resources::open_table::<Inventory>().await?;
    let orders = resources::open(Model::Documents, "orders", Some(&json!({}))).await?;
    let order = json!({"collection_id":orders.id(),"value":{"sku":"demo","qty":2}});
    let reserve = json!({"table_id":inventory.id(),"view":inventory.version(),
        "key":{"sku":"demo"},"increment":{"qty":-2},"required":true,
        "filter":[{"field":"qty","op":"gte","value":2}]});
    if interactive {
        let mut tx = resources::Transaction::begin().await?;
        let receipt = tx.step("documents", "insert", order).await?;
        tx.step("tables", "update", reserve).await?;
        tx.commit().await?;
        Ok(receipt)
    } else {
        let result = resources::atomic(&[
            json!({"resource":"documents","action":"insert","body":order}),
            json!({"resource":"tables","action":"update","body":reserve}),
        ])
        .await?;
        Ok(result["items"][0].clone())
    }
}

async fn stream_roundtrip() -> resources::Result<Value> {
    let key = json!({"key":"checkout/sample"});
    let mut writer = resources::write_stream(Model::Capacity, key.clone()).await?;
    let chunk = vec![1; 65536];
    for _ in 0..16 {
        writer.send(&chunk).await?;
    }
    writer.finish().await?;
    let mut reader = resources::read_stream(Model::Capacity, key).await?;
    let mut bytes = 0;
    let mut valid = true;
    while let Some(part) = reader.next_chunk().await? {
        valid &= part.iter().all(|&b| b == 1);
        bytes += part.len();
    }
    Ok(json!({"bytes":bytes,"valid":valid}))
}

fn invalid() -> resources::Error {
    resources::Error {
        status: 400,
        name: "invalid_request".into(),
        message: "Invalid checkout example input".into(),
        data: Value::Null,
        request_id: String::new(),
    }
}

async fn handle(req: Request) -> Response {
    if req.path() != "/" && req.method().as_str() != "POST" {
        return Response::text(405, "POST required");
    }
    let input = if req.body().is_empty() {
        json!({})
    } else if let Ok(object @ Value::Object(_)) = req.json::<Value>() {
        object
    } else {
        return Response::text(400, "Expected a JSON object");
    };
    let result = match req.path() {
        "/orders/seed" | "/orders/report" | "/orders/reserve" | "/tasks/plan" | "/tasks/apply"
        | "/tasks/status" => tables::handle(req.path(), input).await,
        "/offers" | "/snapshots" | "/snapshots/next" | "/drafts" | "/drafts/edit" | "/receipts"
        | "/receipts/recover" => recipes::handle(req.path(), input).await,
        "/order" => order(false).await,
        "/order/transaction" => order(true).await,
        "/stream" => stream_roundtrip().await,
        "/views" => resources::kv().incr("checkout/views", 1).await,
        "/inventory" => inventory().await,
        "/" => {
            return match settings() {
                Ok(options) => Response::json(200, &options),
                Err(message) => Response::text(422, message),
            };
        }
        _ => return Response::text(404, "Not found"),
    };
    match result {
        Ok(value) => Response::json(200, &value),
        Err(error) => Response::json(
            if error.status == 0 { 502 } else { error.status },
            &json!({"name":error.name,"request_id":error.request_id}),
        ),
    }
}
cell_sdk::export!(handle);
