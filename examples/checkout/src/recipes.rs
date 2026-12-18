use super::invalid;
use cell_sdk::resources::{self, Model, Result, SetOptions};
use serde_json::{Value, json};

const REPORTS: &str = "checkout/reports/";
const RECEIPT: &str = "checkout/receipt.txt";

pub(super) fn field<'a>(input: &'a Value, key: &str) -> Result<&'a str> {
    input[key]
        .as_str()
        .filter(|v| !v.is_empty())
        .ok_or_else(invalid)
}

async fn reports(input: &Value) -> Result<Value> {
    let after = input
        .get("after")
        .map(|_| field(input, "after"))
        .transpose()?;
    if after.is_some_and(|key| !key.starts_with(REPORTS)) {
        return Err(invalid());
    }
    // Keep the service cursor even when every candidate on this page has expired.
    let store = resources::capacity();
    let page = store.list(REPORTS, after, 1).await?;
    let mut available = Vec::new();
    for candidate in page["items"].as_array().ok_or_else(invalid)? {
        let key = field(candidate, "key")?;
        if let Some(value) = store.get::<Value>(key).await? {
            available.push(json!({"key":key,"value":value}));
        }
    }
    Ok(json!({"items":available,"next":page["next"]}))
}

pub(super) async fn handle(path: &str, input: Value) -> Result<Value> {
    match path {
        "/offers" => {
            resources::kv()
                .set_with(
                    "checkout/offer",
                    "reserved",
                    SetOptions {
                        if_absent: true,
                        ttl_seconds: Some(60),
                        ..SetOptions::default()
                    },
                )
                .await
        }
        "/snapshots" => {
            let store = resources::capacity();
            store
                .set("checkout/reports/a", json!({"total":1}), Some(1))
                .await?;
            store
                .set("checkout/reports/b", json!({"total":2}), None)
                .await
        }
        "/snapshots/next" => reports(&input).await,
        "/drafts" => {
            let drafts =
                resources::open(Model::Documents, "checkout_drafts", Some(&json!({}))).await?;
            drafts
                .insert(json!({"address":{"city":"Shanghai","zip":"200000"},"old":true}))
                .await
        }
        "/drafts/edit" => {
            let id = field(&input, "id")?;
            let version = field(&input, "if_version")?;
            let drafts = resources::open(Model::Documents, "checkout_drafts", None).await?;
            drafts
                .call(
                    "update",
                    json!({"id":id,"if_version":version,
                "patch":{"status":"edited"},"set":[{"path":["address","city"],"value":null}],
                "remove":[["old"]]}),
                )
                .await
        }
        "/receipts" => {
            // The caller saves the identity before submitting the first byte.
            let id = field(&input, "upload_id")?;
            let version = input
                .get("if_version")
                .map(|_| field(&input, "if_version"))
                .transpose()?;
            let mut upload = resources::files()
                .write_stream(RECEIPT, id, version)
                .await?;
            upload.send(b"Order web-0042, paid\n").await?;
            upload.finish().await
        }
        "/receipts/recover" => {
            // Bind the saved identity to this example's path before completing.
            resources::call(
                Model::Files,
                "complete_upload",
                &json!({"path":RECEIPT,"upload_id":field(&input, "upload_id")?}),
            )
            .await
        }
        _ => Err(invalid()),
    }
}
