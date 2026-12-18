//! Repeatable order and model examples. Only the checkout_demo_* tables are used.
use super::{invalid, recipes::field};
use cell_sdk::resources::{self, Handle, Model, Pos, Ref, Result, TableModel, Transaction};
use serde_json::{Value, json};

struct Customer;
impl TableModel for Customer {
    const NAME: &'static str = "checkout_demo_customers";

    fn schema() -> Value {
        json!({"primary":["code"], "fields":{
            "code":{"type":"string"}, "name":{"type":"string"}
        }})
    }
}

struct Order;
impl TableModel for Order {
    const NAME: &'static str = "checkout_demo_orders";

    fn schema() -> Value {
        json!({"primary":["shop_id","order_no"], "fields":{
            "shop_id":{"type":"string"}, "order_no":{"type":"string"},
            "customer":{"type":"reference","table":Customer::NAME},
            "status":{"type":"string"}, "created_at":{"type":"timestamp"}
        }, "indexes":[{
            "name":"recent", "fields":["shop_id","customer","status","created_at"]
        }]})
    }
}

struct Line;
impl TableModel for Line {
    const NAME: &'static str = "checkout_demo_lines";

    fn schema() -> Value {
        json!({"primary":["order_ref","line_no"], "fields":{
            "order_ref":{"type":"reference","table":Order::NAME},
            "line_no":{"type":"integer"}, "product":{"type":"string"}
        }})
    }
}

async fn upsert(tx: &mut Transaction, table: &Handle, values: Value) -> Result<Value> {
    tx.step(
        "tables",
        "upsert",
        json!({
            "table_id":table.id(), "view":table.version(),
            "conflict_target":"primary", "values":values, "changes":values
        }),
    )
    .await
}

async fn seed() -> Result<Value> {
    let customers = resources::open_or_create_table::<Customer>().await?;
    let orders = resources::open_or_create_table::<Order>().await?;
    let lines = resources::open_or_create_table::<Line>().await?;

    // One transaction keeps a partially written order out of the report.
    let mut tx = Transaction::begin().await?;
    let customer = upsert(&mut tx, &customers, json!({"code":"c-1","name":"Ada"})).await?;
    let order = upsert(&mut tx, &orders, json!({
        "shop_id":"shop-1","order_no":"web-0042","customer":Ref::<Customer>::from_record(&customer)?,
        "status":"paid","created_at":"2026-12-12T10:00:00Z"
    })).await?;
    let order_ref = Ref::<Order>::from_record(&order)?;
    for (number, product) in [(1, "Keyboard"), (2, "Mouse"), (3, "Mouse pad")] {
        upsert(
            &mut tx,
            &lines,
            json!({
                "order_ref":order_ref,"line_no":number,"product":product
            }),
        )
        .await?;
    }
    tx.commit().await?;
    Ok(json!({"order_no":order["values"]["order_no"],"lines":3}))
}

async fn report(input: &Value) -> Result<Value> {
    let page_index = input
        .get("page_index")
        .map_or(Some(0), Value::as_u64)
        .ok_or_else(invalid)?;
    let no_total = input
        .get("no_total")
        .map_or(Some(false), Value::as_bool)
        .ok_or_else(invalid)?;
    let customers = resources::open_table::<Customer>().await?;
    let orders = resources::open_table::<Order>().await?;
    let lines = resources::open_table::<Line>().await?;
    let customer = customers.call("get", json!({"key":{"code":"c-1"}})).await?;

    // The first three fields of the index are equalities, the last is a time range.
    let recent = orders
        .query(json!({
            "joins":[{"field":"customer","as":"buyer"}],
            "filter":[
                {"field":"shop_id","op":"eq","value":"shop-1"},
                {"field":"customer","op":"eq","value":Ref::<Customer>::from_record(&customer)?},
                {"field":"status","op":"eq","value":"paid"},
                {"field":"created_at","op":"gte","value":"2026-12-01T00:00:00Z"}
            ],
            "select":["order_no","created_at","buyer.name"],
            "pos":Pos {page_index:0, page_size:10, order_by:vec!["created_at.desc".into()]}
        }))
        .await?;

    // The service follows both references in a single paginated query.
    let detail = lines.query(json!({
        "joins":[{"field":"order_ref","as":"parent"},{"from":"parent","field":"customer","as":"buyer"}],
        "filter":[{"field":"parent.shop_id","op":"eq","value":"shop-1"},
                  {"field":"parent.order_no","op":"eq","value":"web-0042"}],
        "select":["line_no","product","parent.order_no","buyer.name"],
        "pos":Pos {page_index, page_size:2, order_by:vec!["line_no.asc".into()]},
        "no_total":no_total
    })).await?;
    Ok(json!({"orders":recent,"lines":detail}))
}

const TASKS: &str = "checkout_demo_tasks";

fn changes() -> Value {
    json!({"rename":{"title":"summary"},"fields":{"priority":{"type":"integer"}}})
}

async fn plan() -> Result<Value> {
    let table = match resources::open(Model::Tables, TASKS, None).await {
        Err(error) if error.status == 404 && error.name == "not_found" => {
            let schema = json!({"primary":["id"],"fields":{"id":{"type":"integer"},"title":{"type":"string"}}});
            resources::open(Model::Tables, TASKS, Some(&schema)).await?
        }
        result => result?,
    };
    let current = table.call("inspect", json!({})).await?;
    if current["schema"]["fields"]["summary"]["type"] == "string" {
        let row = table.call("get", json!({"key":{"id":1}})).await?;
        return Ok(
            json!({"state":"ready","version":table.version(),"summary":row["values"]["summary"]}),
        );
    }
    match table.call("get", json!({"key":{"id":1}})).await {
        Err(error) if error.status == 404 && error.name == "not_found" => {
            table.insert(json!({"id":1,"title":"Ship order"})).await?;
        }
        result => {
            result?;
        }
    }
    let mut ticket = table.plan(changes()).await?;
    ticket["state"] = json!("planned");
    Ok(ticket)
}

async fn evolve(apply: bool, input: &Value) -> Result<Value> {
    let table = resources::open(Model::Tables, TASKS, None).await?;
    let id = field(input, "submission_id")?;
    let result = if apply {
        // Only submit the reviewed change. The request cannot supply a schema or table.
        let version = field(input, "expected_version")?;
        table
            .call(
                "apply",
                json!({
                    "submission_id":id,"expected_version":version,"changes":changes()
                }),
            )
            .await?
    } else {
        table.call("status", json!({"submission_id":id})).await?
    };
    Ok(result)
}

struct Reservation;

impl TableModel for Reservation {
    const NAME: &'static str = "checkout_orders";

    fn schema() -> Value {
        json!({"primary":["order_no"],"fields":{
            "order_no":{"type":"string"}, "sku":{"type":"string"},
            "customer":{"type":"reference","table":Customer::NAME}
        }})
    }
}

async fn reserve(input: &Value) -> Result<Value> {
    let order_no = field(input, "order_no")?;
    let inventory = resources::open_table::<super::Inventory>().await?;
    let customers = resources::open_table::<Customer>().await?;
    let buyer = customers.call("get", json!({"key":{"code":"c-1"}})).await?;
    let orders = resources::open_or_create_table::<Reservation>().await?;
    let result = resources::atomic(&[
        json!({"resource":"tables","action":"insert","body":{
            "table_id":orders.id(),"view":orders.version(),"values":{
                "order_no":order_no,"customer":Ref::<Customer>::from_record(&buyer)?,"sku":"demo"}}}),
        json!({"resource":"tables","action":"update","body":{
            "table_id":inventory.id(),"view":inventory.version(),
            "key":{"sku":"demo"},"increment":{"qty":-2},"required":true,
            "filter":[{"field":"qty","op":"gte","value":2}]}})
    ]).await?;
    Ok(result["items"][0].clone())
}

pub(super) async fn handle(path: &str, input: Value) -> Result<Value> {
    match path {
        "/orders/seed" => seed().await,
        "/orders/reserve" => reserve(&input).await,
        "/orders/report" => report(&input).await,
        "/tasks/plan" => plan().await,
        "/tasks/apply" => evolve(true, &input).await,
        "/tasks/status" => evolve(false, &input).await,
        _ => Err(invalid()),
    }
}
