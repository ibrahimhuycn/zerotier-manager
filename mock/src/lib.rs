//! A mock ZeroTier Central API v1, faithful to the spec's quirks:
//! bare arrays for lists, merge-on-POST, 10-hex node IDs, no error bodies.

pub mod fixtures;

use std::sync::{Arc, RwLock};

use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{json, Value};

pub type Shared = Arc<RwLock<MockState>>;

pub struct MockState {
    networks: Vec<Network>,
}

struct Network {
    id: String,
    name: String,
    private: bool,
    members: Vec<Value>,
}

impl MockState {
    pub fn seeded() -> Self {
        Self {
            networks: fixtures::networks()
                .into_iter()
                .map(|seed| Network {
                    id: seed.id.to_string(),
                    name: seed.name.to_string(),
                    private: seed.private,
                    members: seed.members,
                })
                .collect(),
        }
    }
}

pub fn shared() -> Shared {
    Arc::new(RwLock::new(MockState::seeded()))
}

pub fn router(state: Shared) -> Router {
    Router::new()
        .route("/status", get(status))
        .route("/network", get(list_networks))
        .route("/network/{network_id}", get(get_network))
        .route("/network/{network_id}/member", get(list_members))
        .route(
            "/network/{network_id}/member/{node_id}",
            post(update_member),
        )
        .route("/__mock__/reset", post(reset))
        .with_state(state)
}

async fn status(headers: HeaderMap) -> Response {
    if let Some(fault) = fault(&headers) {
        return fault.into_response();
    }
    if let Err(code) = authenticate(&headers) {
        return code.into_response();
    }
    Json(json!({
        "id": "central_status",
        "type": "CentralStatus",
        "version": "1.14.0",
        "apiVersion": "4",
        "readOnlyMode": false,
        "user": {"id": "mock-user", "email": "mock@example.com"},
    }))
    .into_response()
}

async fn list_networks(State(state): State<Shared>, headers: HeaderMap) -> Response {
    if let Some(fault) = fault(&headers) {
        return fault.into_response();
    }
    if let Err(code) = authenticate(&headers) {
        return code.into_response();
    }
    let state = state.read().unwrap();
    let networks: Vec<Value> = state.networks.iter().map(network_json).collect();
    Json(Value::Array(networks)).into_response()
}

async fn get_network(
    State(state): State<Shared>,
    Path(network_id): Path<String>,
    headers: HeaderMap,
) -> Response {
    if let Some(fault) = fault(&headers) {
        return fault.into_response();
    }
    if let Err(code) = authenticate(&headers) {
        return code.into_response();
    }
    let state = state.read().unwrap();
    match state.networks.iter().find(|n| n.id == network_id) {
        Some(network) => Json(network_json(network)).into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn list_members(
    State(state): State<Shared>,
    Path(network_id): Path<String>,
    headers: HeaderMap,
) -> Response {
    if let Some(fault) = fault(&headers) {
        return fault.into_response();
    }
    if let Err(code) = authenticate(&headers) {
        return code.into_response();
    }
    let state = state.read().unwrap();
    match state.networks.iter().find(|n| n.id == network_id) {
        Some(network) => Json(Value::Array(network.members.clone())).into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn update_member(
    State(state): State<Shared>,
    Path((network_id, node_id)): Path<(String, String)>,
    headers: HeaderMap,
    Json(patch): Json<Value>,
) -> Response {
    if let Some(fault) = fault(&headers) {
        return fault.into_response();
    }
    if let Err(code) = authenticate(&headers) {
        return code.into_response();
    }

    let mut state = state.write().unwrap();
    let Some(network) = state.networks.iter_mut().find(|n| n.id == network_id) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let Some(member) = network
        .members
        .iter_mut()
        .find(|m| m.get("nodeId").and_then(Value::as_str) == Some(node_id.as_str()))
    else {
        return StatusCode::NOT_FOUND.into_response();
    };

    // Merge only what was sent, exactly like the real controller.
    let now = 1_712_000_600_000i64;
    if let Some(authorized) = patch.pointer("/config/authorized").and_then(Value::as_bool) {
        member["config"]["authorized"] = Value::Bool(authorized);
        if authorized {
            member["config"]["lastAuthorizedTime"] = json!(now);
        } else {
            member["config"]["lastDeauthorizedTime"] = json!(now);
        }
    }
    if let Some(name) = patch.get("name").and_then(Value::as_str) {
        member["name"] = json!(name);
    }
    if let Some(description) = patch.get("description").and_then(Value::as_str) {
        member["description"] = json!(description);
    }

    Json(member.clone()).into_response()
}

async fn reset(State(state): State<Shared>) -> StatusCode {
    *state.write().unwrap() = MockState::seeded();
    StatusCode::OK
}

fn network_json(network: &Network) -> Value {
    let authorized = network
        .members
        .iter()
        .filter(|m| {
            m.pointer("/config/authorized")
                .and_then(Value::as_bool)
                .unwrap_or(false)
        })
        .count();
    json!({
        "id": network.id,
        "clock": 1_712_000_000_000i64,
        "config": {
            "name": network.name,
            "private": network.private,
            "creationTime": 1_600_000_000_000i64,
            "lastModified": 1_712_000_000_000i64,
        },
        "authorizedMemberCount": authorized,
        "totalMemberCount": network.members.len(),
        // The spec warns this may be 0 on list endpoints, and it is here too.
        "onlineMemberCount": 0,
    })
}

fn authenticate(headers: &HeaderMap) -> Result<(), StatusCode> {
    let token = headers
        .get("authorization")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("token "));

    match token {
        Some(token) if !token.is_empty() && token != "invalid" => Ok(()),
        _ => Err(StatusCode::UNAUTHORIZED),
    }
}

fn fault(headers: &HeaderMap) -> Option<StatusCode> {
    let code = headers.get("x-mock-fault")?.to_str().ok()?;
    code.parse::<u16>()
        .ok()
        .and_then(|code| StatusCode::from_u16(code).ok())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use tower::ServiceExt;

    const HOME_LAB: &str = "8056c2e21c000001";

    async fn call(
        app: &Router,
        method: &str,
        path: &str,
        token: Option<&str>,
        fault_code: Option<&str>,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        let mut request = Request::builder().method(method).uri(path);
        if let Some(token) = token {
            request = request.header("authorization", format!("token {token}"));
        }
        if let Some(code) = fault_code {
            request = request.header("x-mock-fault", code);
        }
        let body = match body {
            Some(value) => {
                request = request.header("content-type", "application/json");
                Body::from(serde_json::to_vec(&value).unwrap())
            }
            None => Body::empty(),
        };

        let response = app
            .clone()
            .oneshot(request.body(body).unwrap())
            .await
            .unwrap();
        let status = response.status();
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let value = if bytes.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(&bytes).unwrap()
        };
        (status, value)
    }

    fn app() -> Router {
        router(shared())
    }

    #[tokio::test]
    async fn lists_three_networks_with_computed_counts() {
        let (status, body) = call(&app(), "GET", "/network", Some("tok"), None, None).await;
        assert_eq!(status, StatusCode::OK);
        let networks = body.as_array().unwrap();
        assert_eq!(networks.len(), 3);
        assert_eq!(networks[0]["config"]["name"], "Home lab");
        assert_eq!(networks[0]["authorizedMemberCount"], 9);
        assert_eq!(networks[0]["totalMemberCount"], 12);
        assert_eq!(networks[0]["onlineMemberCount"], 0);
        assert_eq!(networks[2]["totalMemberCount"], 0);
    }

    #[tokio::test]
    async fn lists_twelve_members_for_home_lab() {
        let (status, body) = call(
            &app(),
            "GET",
            &format!("/network/{HOME_LAB}/member"),
            Some("tok"),
            None,
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body.as_array().unwrap().len(), 12);
        assert!(body[0]["nodeId"].as_str().unwrap().len() == 10);
    }

    #[tokio::test]
    async fn empty_network_is_a_bare_empty_array() {
        let (_, body) = call(
            &app(),
            "GET",
            "/network/8056c2e21c000003/member",
            Some("tok"),
            None,
            None,
        )
        .await;
        assert_eq!(body, json!([]));
    }

    #[tokio::test]
    async fn post_merges_only_what_was_sent() {
        let app = app();
        let (status, member) = call(
            &app,
            "POST",
            &format!("/network/{HOME_LAB}/member/abcdef0126"),
            Some("tok"),
            None,
            Some(json!({"config": {"authorized": true}})),
        )
        .await;

        assert_eq!(status, StatusCode::OK);
        assert_eq!(member["config"]["authorized"], true);
        assert_eq!(member["name"], "phone");
        assert!(member["config"]["ipAssignments"].is_array());
        assert!(member["config"]["lastAuthorizedTime"].as_i64().unwrap() > 0);

        let (_, networks) = call(&app, "GET", "/network", Some("tok"), None, None).await;
        assert_eq!(networks[0]["authorizedMemberCount"], 10);
    }

    #[tokio::test]
    async fn post_can_deauthorize() {
        let (status, member) = call(
            &app(),
            "POST",
            &format!("/network/{HOME_LAB}/member/abcdef0123"),
            Some("tok"),
            None,
            Some(json!({"config": {"authorized": false}})),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(member["config"]["authorized"], false);
        assert!(member["config"]["lastDeauthorizedTime"].as_i64().unwrap() > 0);
    }

    #[tokio::test]
    async fn unknown_member_and_network_are_404_without_a_body() {
        let app = app();
        let (status, body) = call(
            &app,
            "POST",
            &format!("/network/{HOME_LAB}/member/0000000000"),
            Some("tok"),
            None,
            Some(json!({"config": {"authorized": true}})),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(body, Value::Null);

        let (status, _) = call(&app, "GET", "/network/nope/member", Some("tok"), None, None).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn authentication_is_required_and_invalid_is_rejected() {
        let app = app();
        let (status, _) = call(&app, "GET", "/network", None, None, None).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);

        let (status, _) = call(&app, "GET", "/network", Some("invalid"), None, None).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);

        let (status, _) = call(&app, "GET", "/network", Some("x"), None, None).await;
        assert_eq!(status, StatusCode::OK);
    }

    #[tokio::test]
    async fn every_fault_code_can_be_injected() {
        let app = app();
        for (code, expected) in [
            ("401", StatusCode::UNAUTHORIZED),
            ("403", StatusCode::FORBIDDEN),
            ("404", StatusCode::NOT_FOUND),
            ("429", StatusCode::TOO_MANY_REQUESTS),
            ("500", StatusCode::INTERNAL_SERVER_ERROR),
        ] {
            let (status, _) = call(&app, "GET", "/network", Some("tok"), Some(code), None).await;
            assert_eq!(status, expected, "fault {code}");
        }
    }

    #[tokio::test]
    async fn reset_restores_the_fixtures() {
        let app = app();
        call(
            &app,
            "POST",
            &format!("/network/{HOME_LAB}/member/abcdef0126"),
            Some("tok"),
            None,
            Some(json!({"config": {"authorized": true}})),
        )
        .await;

        let (status, _) = call(&app, "POST", "/__mock__/reset", Some("tok"), None, None).await;
        assert_eq!(status, StatusCode::OK);

        let (_, networks) = call(&app, "GET", "/network", Some("tok"), None, None).await;
        assert_eq!(networks[0]["authorizedMemberCount"], 9);
    }
}
