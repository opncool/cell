//! One shared document per team. Identity verifies membership on every request.
use cell_sdk::{Method, Request, Response, User, resources};
use serde::Deserialize;
use serde_json::json;

struct Team<'a> {
    realm: &'a str,
    id: &'a str,
    role: &'a str,
}

impl<'a> Team<'a> {
    fn from_user(user: User<'a>) -> Option<Self> {
        let (id, role @ ("owner" | "editor" | "viewer")) = user.workspace? else {
            return None;
        };
        Some(Self {
            realm: user.realm_id,
            id,
            role,
        })
    }

    // Both keys survive changes in membership and ownership.
    fn key(&self, item: &str) -> String {
        format!("team-docs/{}/{}/{item}", self.realm, self.id)
    }

    fn can_write(&self) -> bool {
        matches!(self.role, "owner" | "editor")
    }
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "lowercase")]
enum Plan {
    #[default]
    Starter,
    Pro,
}

impl Plan {
    fn quota(&self) -> usize {
        match self {
            Self::Starter => 8192,
            Self::Pro => 32768,
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    text: String,
}

fn failure(status: u16, name: &str) -> Response {
    Response::json(status, &json!({"name": name}))
}

async fn respond(req: Request) -> resources::Result<Response> {
    let Some(user) = req.user() else {
        return Ok(failure(401, "SIGN_IN_REQUIRED"));
    };
    let Some(team) = Team::from_user(user) else {
        return Ok(failure(403, "WORKSPACE_REQUIRED"));
    };
    let kv = resources::kv();
    let key = team.key("document");
    let plan = async {
        kv.get::<Plan>(&team.key("plan"))
            .await
            .map(Option::unwrap_or_default)
    };
    Ok(match (req.path(), req.method()) {
        ("/plan", Method::Get) => {
            let plan = plan.await?;
            let name = match plan {
                Plan::Starter => "starter",
                Plan::Pro => "pro",
            };
            Response::json(
                200,
                &json!({
                    "workspace_id": team.id, "plan": name, "quota_bytes": plan.quota()
                }),
            )
        }
        ("/document", Method::Get) => {
            let text = kv.get::<String>(&key).await?;
            Response::json(200, &json!({"text": text}))
        }
        ("/document", Method::Put) => {
            if !team.can_write() {
                return Ok(failure(403, "EDITOR_REQUIRED"));
            }
            let Ok(doc) = serde_json::from_slice::<Document>(req.body()) else {
                return Ok(failure(400, "INVALID_DOCUMENT"));
            };
            if doc.text.len() > plan.await?.quota() {
                return Ok(failure(413, "QUOTA_EXCEEDED"));
            }
            kv.set(&key, doc.text).await?;
            Response::json(200, &json!({"saved": true}))
        }
        ("/document", Method::Delete) => {
            if team.role != "owner" {
                return Ok(failure(403, "OWNER_REQUIRED"));
            }
            kv.delete(&key).await?;
            Response::json(200, &json!({"deleted": true}))
        }
        ("/document" | "/plan", _) => failure(405, "METHOD_NOT_ALLOWED"),
        _ => failure(404, "NOT_FOUND"),
    })
}

async fn handle(req: Request) -> Response {
    respond(req).await.unwrap_or_else(|e| {
        Response::json(
            if e.status == 0 { 502 } else { e.status },
            &json!({"name":e.name, "request_id":e.request_id}),
        )
    })
}
cell_sdk::export!(handle);

#[cfg(test)]
mod tests {
    use super::*;

    fn user() -> User<'static> {
        User {
            id: "ari",
            realm_id: "merchants",
            application_id: "web",
            workspace: Some(("north", "owner")),
        }
    }

    #[test]
    fn storage_follows_the_team_not_the_owner_or_sign_in_app() {
        let mut actor = user();
        let keys = |actor| {
            let team = Team::from_user(actor).unwrap();
            (team.key("document"), team.key("plan"))
        };
        let original = keys(actor);
        actor.id = "lee";
        actor.application_id = "mini";
        actor.workspace = Some(("north", "editor"));
        assert_eq!(original, keys(actor));
        actor.workspace = Some(("south", "editor"));
        assert_ne!(original, keys(actor));
        actor.workspace = Some(("north", "owner"));
        actor.realm_id = "another";
        assert_ne!(original, keys(actor));
    }

    #[test]
    fn reject_missing_membership_and_unrecognized_roles() {
        let mut actor = user();
        for workspace in [None, Some(("north", "admin"))] {
            actor.workspace = workspace;
            assert!(Team::from_user(actor).is_none());
        }
        for role in ["owner", "editor", "viewer"] {
            actor.workspace = Some(("north", role));
            assert_eq!(
                Team::from_user(actor).unwrap().can_write(),
                role != "viewer"
            );
        }
    }

    #[test]
    fn requests_cannot_select_a_plan_or_override_the_verified_team() {
        for field in ["workspace_id", "realm_id", "role", "plan"] {
            assert!(
                serde_json::from_value::<Document>(json!({"text":"test", field:"other"})).is_err()
            );
        }
        assert_eq!(Plan::default().quota(), 8192);
        assert_eq!(
            serde_json::from_str::<Plan>(r#""pro""#).unwrap().quota(),
            32768
        );
        assert!(serde_json::from_str::<Plan>(r#""unknown""#).is_err());
    }
}
