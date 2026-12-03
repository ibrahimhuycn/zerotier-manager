//! End-to-end: the real client against the real mock server over TCP.

use zerotier_manager::api::{ApiClient, ApiError};

const TOKEN: &str = "test-token-0123456789abcdef";

async fn spawn_mock() -> String {
    let app = zt_mock::router(zt_mock::shared());
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0))
        .await
        .expect("bind");
    let address = listener.local_addr().expect("addr");
    tokio::spawn(async move {
        axum::serve(listener, app).await.expect("mock server");
    });
    format!("http://{address}")
}

#[tokio::test]
async fn browser_then_toggle_round_trip() {
    let client = ApiClient::new(&spawn_mock().await).expect("client");

    let networks = client.list_networks(TOKEN).await.expect("networks");
    assert_eq!(networks.len(), 3);
    assert_eq!(networks[0].display_name(), "Home lab");
    assert_eq!(
        networks[0].member_summary().as_deref(),
        Some("9 of 12 authorized")
    );

    let home = networks[0].id.clone();
    let members = client.list_members(TOKEN, &home).await.expect("members");
    assert_eq!(members.len(), 12);
    let target = members
        .iter()
        .find(|member| member.is_authorized() == Some(false))
        .expect("an unauthorized member")
        .clone();

    let updated = client
        .set_authorized(TOKEN, &home, target.node_id(), true)
        .await
        .expect("authorize");
    assert_eq!(updated.is_authorized(), Some(true));
    assert_eq!(updated.display_name(), target.display_name());

    let after = client.list_members(TOKEN, &home).await.expect("members");
    let authorized = after
        .iter()
        .filter(|member| member.is_authorized() == Some(true))
        .count();
    assert_eq!(authorized, 10);

    let deauthorized = client
        .set_authorized(TOKEN, &home, target.node_id(), false)
        .await
        .expect("deauthorize");
    assert_eq!(deauthorized.is_authorized(), Some(false));
}

#[tokio::test]
async fn unknown_member_is_not_found() {
    let client = ApiClient::new(&spawn_mock().await).expect("client");
    let error = client
        .set_authorized(TOKEN, "8056c2e21c000001", "0000000000", true)
        .await
        .expect_err("must fail");
    assert!(matches!(error, ApiError::NotFound), "{error:?}");
}

#[tokio::test]
async fn invalid_token_is_unauthorized() {
    let client = ApiClient::new(&spawn_mock().await).expect("client");
    let error = client
        .list_networks("invalid")
        .await
        .expect_err("must fail");
    assert!(matches!(error, ApiError::Unauthorized), "{error:?}");
}

#[tokio::test]
async fn validation_only_trusts_an_authenticated_call() {
    let client = ApiClient::new(&spawn_mock().await).expect("client");

    let error = client
        .validate_token("invalid")
        .await
        .expect_err("a rejected token must not validate");
    assert!(matches!(error, ApiError::Unauthorized), "{error:?}");

    let validation = client.validate_token(TOKEN).await.expect("valid");
    assert_eq!(validation.networks, 3);
    assert_eq!(validation.email.as_deref(), Some("mock@example.com"));
}

#[tokio::test]
async fn empty_network_lists_zero_members() {
    let client = ApiClient::new(&spawn_mock().await).expect("client");
    let members = client
        .list_members(TOKEN, "8056c2e21c000003")
        .await
        .expect("members");
    assert!(members.is_empty());
}
