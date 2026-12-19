//! Cell resources scoped to the current Space, verified application user or Workspace.
//! The SDK uses the versioned Cell component interface. For scripts and
//! integration tests, use the corresponding Cell API or `cell resource` commands.
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::fmt;

#[cfg(target_arch = "wasm32")]
mod bindings {
    wit_bindgen::generate!({world:"application",path:"wit"});
}
#[cfg(target_arch = "wasm32")]
pub use bindings::cell::platform::resources::Model;
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Copy, Debug)]
pub enum Model {
    Kv,
    Capacity,
    Tables,
    Documents,
    Files,
    Transaction,
    Batch,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Error {
    pub name: String,
    pub message: String,
    pub data: Value,
    #[serde(default)]
    pub status: u16,
    #[serde(default)]
    pub request_id: String,
}
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: {} (request {})",
            self.name, self.message, self.request_id
        )
    }
}
impl std::error::Error for Error {}
pub type Result<T> = std::result::Result<T, Error>;
impl Error {
    fn local(name: &str) -> Self {
        Self {
            name: name.into(),
            message: name.into(),
            data: Value::Null,
            status: 0,
            request_id: String::new(),
        }
    }
}
fn decode<T: DeserializeOwned>(v: Value) -> Result<T> {
    serde_json::from_value(v).map_err(|_| Error::local("invalid_resource_response"))
}
#[cfg(target_arch = "wasm32")]
fn unpack(reply: bindings::cell::platform::resources::Reply) -> Result<Value> {
    if (200..300).contains(&reply.status) {
        return serde_json::from_str(&reply.json)
            .map_err(|_| Error::local("invalid_resource_response"));
    }
    let mut error = serde_json::from_str::<Error>(&reply.json)
        .unwrap_or_else(|_| Error::local("invalid_resource_response"));
    error.status = reply.status;
    error.request_id = reply.request_id;
    Err(error)
}
pub async fn call(target: Model, action: &str, body: &Value) -> Result<Value> {
    #[cfg(target_arch = "wasm32")]
    {
        unpack(
            bindings::cell::platform::resources::call(target, action.to_owned(), body.to_string())
                .await,
        )
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (target, action, body);
        Err(Error::local("missing_component_host"))
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Pos {
    pub page_index: u64,
    pub page_size: u64,
    pub order_by: Vec<String>,
}
#[derive(Clone, Debug, Deserialize)]
pub struct Paged<T> {
    pub items: Vec<T>,
    pub page_index: u64,
    pub page_size: u64,
    pub total_items: u64,
    pub total_pages: u64,
}
#[derive(Clone, Debug, Deserialize)]
pub struct Page<T> {
    pub items: Vec<T>,
    pub page_index: u64,
    pub page_size: u64,
    pub has_more: bool,
}
#[derive(Clone, Debug, Deserialize)]
pub struct Entry<T> {
    pub value: T,
    pub version: String,
    pub expires_at: Option<i64>,
}
#[derive(Default, Clone, Debug, Serialize)]
pub struct SetOptions<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub if_version: Option<&'a str>,
    pub if_absent: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ttl_seconds: Option<u64>,
    pub keep_ttl: bool,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DataScope {
    #[default]
    Space,
    User,
    Workspace,
}

impl DataScope {
    fn arguments(self, mut body: Value) -> Value {
        if self != Self::Space {
            body["data_scope"] = json!(self);
        }
        body
    }

    async fn call(self, target: Model, action: &str, body: Value) -> Result<Value> {
        call(target, action, &self.arguments(body)).await
    }
}

/// Select the verified account, with or without an active Workspace.
#[derive(Clone, Copy)]
pub struct User(());
pub fn user() -> Result<User> {
    #[cfg(target_arch = "wasm32")]
    {
        bindings::cell::platform::resources::require_user().map_err(stream_error)?;
        Ok(User(()))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        Err(Error::local("missing_component_host"))
    }
}
impl User {
    pub fn kv(self) -> Kv {
        Kv(DataScope::User)
    }
    pub fn capacity(self) -> Capacity {
        Capacity(DataScope::User)
    }
    pub fn files(self) -> Files {
        Files(DataScope::User)
    }
}

/// Select the current verified membership. Every operation is checked by
/// the host. Missing membership returns a resource error.
#[derive(Clone, Copy)]
pub struct Workspace(());
pub fn workspace() -> Result<Workspace> {
    #[cfg(target_arch = "wasm32")]
    {
        bindings::cell::platform::resources::require_workspace().map_err(stream_error)?;
        Ok(Workspace(()))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        Err(Error::local("missing_component_host"))
    }
}
impl Workspace {
    pub fn kv(self) -> Kv {
        Kv(DataScope::Workspace)
    }
    pub fn capacity(self) -> Capacity {
        Capacity(DataScope::Workspace)
    }
    pub fn files(self) -> Files {
        Files(DataScope::Workspace)
    }
}

#[derive(Clone, Copy)]
pub struct Kv(DataScope);
pub fn kv() -> Kv {
    Kv(DataScope::Space)
}
impl Kv {
    pub async fn get_entry<T: DeserializeOwned>(self, key: &str) -> Result<Option<Entry<T>>> {
        match self.0.call(Model::Kv, "get", json!({"key":key})).await {
            Ok(v) => decode(v).map(Some),
            Err(e) if e.status == 404 && e.name == "not_found" => Ok(None),
            Err(e) => Err(e),
        }
    }
    pub async fn get<T: DeserializeOwned>(self, key: &str) -> Result<Option<T>> {
        Ok(self.get_entry(key).await?.map(|entry| entry.value))
    }
    pub async fn set<T: Serialize>(self, key: &str, value: T) -> Result<Value> {
        self.set_with(key, value, SetOptions::default()).await
    }
    pub async fn set_with<T: Serialize>(
        self,
        key: &str,
        value: T,
        options: SetOptions<'_>,
    ) -> Result<Value> {
        let mut input =
            serde_json::to_value(options).map_err(|_| Error::local("invalid_options"))?;
        input["key"] = Value::String(key.into());
        input["value"] = serde_json::to_value(value).map_err(|_| Error::local("encoding_error"))?;
        self.0.call(Model::Kv, "set", input).await
    }
    pub async fn incr(self, key: &str, delta: i64) -> Result<Value> {
        self.0
            .call(Model::Kv, "incr", json!({"key":key,"delta":delta}))
            .await
    }
    pub async fn delete(self, key: &str) -> Result<Value> {
        self.0.call(Model::Kv, "delete", json!({"key":key})).await
    }
    pub async fn delete_if_version(self, key: &str, version: &str) -> Result<Value> {
        self.0
            .call(
                Model::Kv,
                "delete_if_version",
                json!({"key":key,"if_version":version}),
            )
            .await
    }
    pub async fn list(self, prefix: &str, after: Option<&str>, page_size: u64) -> Result<Value> {
        self.0
            .call(Model::Kv, "list", listing(prefix, after, page_size))
            .await
    }
}

#[derive(Clone, Debug)]
pub struct Handle {
    model: Model,
    id: String,
    view: String,
    data_scope: DataScope,
}
impl Handle {
    /// The immutable definition scope returned by the host.
    pub fn data_scope(&self) -> DataScope {
        self.data_scope
    }
    pub fn id(&self) -> &str {
        &self.id
    }
    pub fn version(&self) -> &str {
        &self.view
    }
    pub async fn call(&self, action: &str, mut args: Value) -> Result<Value> {
        let args = args
            .as_object_mut()
            .ok_or_else(|| Error::local("invalid_request"))?;
        args.remove("name");
        args.remove("collection_id");
        args.remove("table_id");
        match self.model {
            Model::Tables => {
                args.insert("table_id".into(), self.id.clone().into());
                args.insert("view".into(), self.view.clone().into());
            }
            Model::Documents => {
                args.insert("collection_id".into(), self.id.clone().into());
            }
            _ => return Err(Error::local("invalid_model")),
        }
        call(self.model, action, &Value::Object(std::mem::take(args))).await
    }
    pub async fn get(&self, id: &str) -> Result<Value> {
        self.call("get", json!({"id":id})).await
    }
    pub async fn delete(&self, id: &str) -> Result<Value> {
        self.call("delete", json!({"id":id})).await
    }
    pub async fn delete_if_version(&self, id: &str, version: &str) -> Result<Value> {
        self.call("delete_if_version", json!({"id":id,"if_version":version}))
            .await
    }
}

pub async fn open(model: Model, name: &str, create: Option<&Value>) -> Result<Handle> {
    let field = match model {
        Model::Tables => "table_id",
        Model::Documents => "collection_id",
        _ => return Err(Error::local("invalid_model")),
    };
    let mut args = json!({"name":name});
    let action = if let Some(schema) = create {
        args["schema"] = schema.clone();
        "open_or_create"
    } else {
        "open"
    };
    let response = call(model, action, &args).await?;
    Ok(Handle {
        model,
        id: decode(response[field].clone())?,
        view: decode(response["version"].clone())?,
        data_scope: decode(response["data_scope"].clone())?,
    })
}

pub async fn atomic(items: &[Value]) -> Result<Value> {
    call(Model::Transaction, "atomic", &json!({"items":items})).await
}
pub async fn batch(items: &[Value]) -> Result<Value> {
    call(Model::Batch, "execute", &json!({"items":items})).await
}

pub struct Transaction(String);
impl Transaction {
    pub async fn begin() -> Result<Self> {
        let r = call(Model::Transaction, "begin", &json!({})).await?;
        Ok(Self(decode(r["transaction_id"].clone())?))
    }
    pub async fn step(&mut self, resource: &str, action: &str, body: Value) -> Result<Value> {
        call(
            Model::Transaction,
            "step",
            &json!({"transaction_id":self.0,"resource":resource,"action":action,"body":body}),
        )
        .await
    }
    pub async fn commit(self) -> Result<Value> {
        call(
            Model::Transaction,
            "commit",
            &json!({"transaction_id":self.0}),
        )
        .await
    }
    pub async fn rollback(self) -> Result<Value> {
        call(
            Model::Transaction,
            "rollback",
            &json!({"transaction_id":self.0}),
        )
        .await
    }
}

/// Pull a chunk only when the caller is ready. Dropping the handle cancels the download.
pub struct Reader {
    #[cfg(target_arch = "wasm32")]
    inner: bindings::cell::platform::resources::Reader,
}
/// A write becomes publishable only after finish. Dropping cancels the request.
pub struct Writer {
    #[cfg(target_arch = "wasm32")]
    inner: bindings::cell::platform::resources::Writer,
}
#[cfg(target_arch = "wasm32")]
fn stream_error(reply: bindings::cell::platform::resources::Reply) -> Error {
    unpack(reply)
        .err()
        .unwrap_or_else(|| Error::local("invalid_resource_response"))
}
impl Reader {
    pub async fn next_chunk(&mut self) -> Result<Option<Vec<u8>>> {
        #[cfg(target_arch = "wasm32")]
        {
            self.inner.next().await.map_err(stream_error)
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            Err(Error::local("missing_component_host"))
        }
    }
}
impl Writer {
    pub async fn send(&mut self, bytes: &[u8]) -> Result<()> {
        #[cfg(target_arch = "wasm32")]
        {
            for chunk in bytes.chunks(64 * 1024) {
                self.inner
                    .send(chunk.to_vec())
                    .await
                    .map_err(stream_error)?;
            }
            Ok(())
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = bytes;
            Err(Error::local("missing_component_host"))
        }
    }
    pub async fn finish(self) -> Result<Value> {
        #[cfg(target_arch = "wasm32")]
        {
            unpack(self.inner.finish().await)
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            Err(Error::local("missing_component_host"))
        }
    }
}
pub async fn read_stream(model: Model, options: Value) -> Result<Reader> {
    #[cfg(target_arch = "wasm32")]
    {
        Ok(Reader {
            inner: bindings::cell::platform::resources::read_stream(model, options.to_string())
                .await
                .map_err(stream_error)?,
        })
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (model, options);
        Err(Error::local("missing_component_host"))
    }
}
pub async fn write_stream(model: Model, options: Value) -> Result<Writer> {
    #[cfg(target_arch = "wasm32")]
    {
        Ok(Writer {
            inner: bindings::cell::platform::resources::write_stream(model, options.to_string())
                .await
                .map_err(stream_error)?,
        })
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (model, options);
        Err(Error::local("missing_component_host"))
    }
}

#[derive(Clone, Copy)]
pub struct Capacity(DataScope);
pub fn capacity() -> Capacity {
    Capacity(DataScope::Space)
}

fn conditional(mut args: Value, version: Option<&str>) -> Value {
    if let Some(v) = version {
        args["if_version"] = v.into();
    }
    args
}
fn listing(prefix: &str, after: Option<&str>, page_size: u64) -> Value {
    let mut params = json!({"prefix":prefix,"page_size":page_size});
    if let Some(key) = after {
        params["after"] = key.into();
    }
    params
}
impl Capacity {
    pub async fn get<T: DeserializeOwned>(self, key: &str) -> Result<Option<T>> {
        match self
            .0
            .call(Model::Capacity, "get", json!({"key":key}))
            .await
        {
            Ok(v) => decode(
                v.get("value")
                    .cloned()
                    .ok_or_else(|| Error::local("invalid_resource_response"))?,
            )
            .map(Some),
            Err(e) if e.status == 404 && e.name == "not_found" => Ok(None),
            Err(e) => Err(e),
        }
    }
    pub async fn set<T: Serialize>(
        self,
        key: &str,
        value: T,
        ttl_seconds: Option<u64>,
    ) -> Result<Value> {
        let mut args = json!({"key":key});
        args["value"] = serde_json::to_value(value).map_err(|_| Error::local("encoding_error"))?;
        if let Some(ttl) = ttl_seconds {
            args["ttl_seconds"] = ttl.into();
        }
        self.0.call(Model::Capacity, "set", args).await
    }
    pub async fn stat(self, key: &str) -> Result<Value> {
        self.0
            .call(Model::Capacity, "stat", json!({"key":key}))
            .await
    }
    pub async fn delete(self, key: &str) -> Result<Value> {
        self.0
            .call(Model::Capacity, "delete", json!({"key":key}))
            .await
    }
    pub async fn list(self, prefix: &str, after: Option<&str>, page_size: u64) -> Result<Value> {
        self.0
            .call(Model::Capacity, "list", listing(prefix, after, page_size))
            .await
    }
    pub async fn read_stream(self, key: &str) -> Result<Reader> {
        read_stream(Model::Capacity, self.0.arguments(json!({"key":key}))).await
    }
    pub async fn write_stream(self, key: &str, ttl_seconds: Option<u64>) -> Result<Writer> {
        let mut args = json!({"key":key});
        if let Some(ttl) = ttl_seconds {
            args["ttl_seconds"] = ttl.into();
        }
        write_stream(Model::Capacity, self.0.arguments(args)).await
    }
}
#[derive(Clone, Copy)]
pub struct Files(DataScope);
pub fn files() -> Files {
    Files(DataScope::Space)
}

impl Files {
    pub async fn stat(self, path: &str) -> Result<Value> {
        self.0
            .call(Model::Files, "stat", json!({"path":path}))
            .await
    }
    pub async fn list(self, prefix: &str, after: Option<&str>, page_size: u64) -> Result<Value> {
        self.0
            .call(Model::Files, "list", listing(prefix, after, page_size))
            .await
    }
    pub async fn delete(self, path: &str) -> Result<Value> {
        self.0
            .call(Model::Files, "delete", json!({"path":path}))
            .await
    }
    pub async fn delete_if_version(self, path: &str, version: &str) -> Result<Value> {
        self.0
            .call(
                Model::Files,
                "delete_if_version",
                json!({"path":path,"if_version":version}),
            )
            .await
    }
    pub async fn create_upload(
        self,
        path: &str,
        upload_id: &str,
        if_version: Option<&str>,
    ) -> Result<Value> {
        self.0
            .call(
                Model::Files,
                "create_upload",
                conditional(json!({"path":path,"upload_id":upload_id}), if_version),
            )
            .await
    }
    pub async fn complete_upload(self, upload_id: &str) -> Result<Value> {
        self.0
            .call(
                Model::Files,
                "complete_upload",
                json!({"upload_id":upload_id}),
            )
            .await
    }
    pub async fn abort_upload(self, upload_id: &str) -> Result<Value> {
        self.0
            .call(Model::Files, "abort_upload", json!({"upload_id":upload_id}))
            .await
    }
    pub async fn presign_read(self, path: &str) -> Result<Value> {
        self.0
            .call(Model::Files, "presign_read", json!({"path":path}))
            .await
    }
    /// Generate and retain a fresh upload UUID before writing. After an
    /// interrupted finish, verify the same UUID with complete_upload.
    pub async fn write_stream(
        self,
        path: &str,
        upload_id: &str,
        if_version: Option<&str>,
    ) -> Result<Writer> {
        write_stream(
            Model::Files,
            self.0.arguments(conditional(
                json!({"path":path,"upload_id":upload_id}),
                if_version,
            )),
        )
        .await
    }
    pub async fn read_stream(self, path: &str) -> Result<Reader> {
        read_stream(Model::Files, self.0.arguments(json!({"path":path}))).await
    }
}

impl Handle {
    pub async fn insert(&self, value: Value) -> Result<Value> {
        let body = match self.model {
            Model::Tables => json!({"values":value}),
            Model::Documents => json!({"value":value}),
            _ => return Err(Error::local("invalid_model")),
        };
        self.call("insert", body).await
    }
    pub async fn update(
        &self,
        id: &str,
        changes: Value,
        if_version: Option<&str>,
    ) -> Result<Value> {
        let body = match self.model {
            Model::Tables => json!({"id":id,"changes":changes}),
            Model::Documents => json!({"id":id,"patch":changes}),
            _ => return Err(Error::local("invalid_model")),
        };
        self.call("update", conditional(body, if_version)).await
    }
    pub async fn query(&self, args: Value) -> Result<Value> {
        self.call(
            if matches!(self.model, Model::Tables) {
                "query"
            } else {
                "find"
            },
            args,
        )
        .await
    }
    pub async fn plan(&self, changes: Value) -> Result<Value> {
        self.call(
            "plan",
            json!({"expected_version":self.view,"changes":changes}),
        )
        .await
    }
    pub async fn apply(&self, plan: Value) -> Result<Value> {
        let key = if matches!(self.model, Model::Tables) {
            "table_id"
        } else {
            "collection_id"
        };
        if plan[key] != self.id || plan["expected_version"] != self.view {
            return Err(Error::local("invalid_plan_identity"));
        }
        self.call("apply", plan).await
    }
}

/// Bind a Rust declaration to a stable logical name. Both open modes compare
/// the declared shape. Only open_or_create_table can initialize missing data.
pub trait TableModel {
    const NAME: &'static str;
    fn schema() -> Value;
}

/// A reference to the stable record identity, independent of the business key.
/// The type identifies the intended model in Rust. The service checks that the
/// referenced record exists in the target table and current data scope on write.
#[derive(Serialize)]
#[serde(transparent)]
pub struct Ref<'a, T: TableModel> {
    id: &'a str,
    #[serde(skip)]
    model: std::marker::PhantomData<T>,
}

impl<'a, T: TableModel> Ref<'a, T> {
    /// Borrow the identity from a Tables read or write result.
    pub fn from_record(row: &'a Value) -> Result<Self> {
        let id = row["id"]
            .as_str()
            .filter(|s| !s.is_empty() && row["values"].is_object() && row["version"].is_string())
            .ok_or_else(|| Error::local("invalid_table_record"))?;
        Ok(Self {
            id,
            model: std::marker::PhantomData,
        })
    }
}

pub async fn open_or_create_table<T: TableModel>() -> Result<Handle> {
    open(Model::Tables, T::NAME, Some(&T::schema())).await
}
pub async fn open_table<T: TableModel>() -> Result<Handle> {
    let response = call(
        Model::Tables,
        "open",
        &json!({"name":T::NAME,"schema":T::schema()}),
    )
    .await?;
    Ok(Handle {
        model: Model::Tables,
        id: decode(response["table_id"].clone())?,
        view: decode(response["version"].clone())?,
        data_scope: decode(response["data_scope"].clone())?,
    })
}

#[cfg(test)]
mod scope_tests {
    use super::*;

    #[test]
    fn binary_and_json_operations_share_the_same_selector() {
        assert!(user().is_err());
        let user = User(());
        for scope in [user.kv().0, user.capacity().0, user.files().0] {
            assert_eq!(scope.arguments(json!({})), json!({"data_scope":"user"}));
        }
        assert_eq!(decode::<DataScope>(json!("user")).unwrap(), DataScope::User);
        assert!(decode::<DataScope>(json!("unknown")).is_err());
        assert!(workspace().is_err());
        let workspace = Workspace(());
        for scope in [
            workspace.kv().0,
            workspace.capacity().0,
            workspace.files().0,
        ] {
            assert_eq!(
                scope.arguments(json!({})),
                json!({"data_scope":"workspace"})
            );
        }
        for scope in [kv().0, capacity().0, files().0] {
            assert_eq!(scope.arguments(json!({})), json!({}));
        }
    }
}
