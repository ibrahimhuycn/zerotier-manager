//! ZeroTier Central API v1 client.
//!
//! The token is passed per call rather than stored, so the keyring is read
//! immediately before each request and the value dropped afterwards.

use std::time::Duration;

use reqwest::{Client, Response, Url};
use serde::de::DeserializeOwned;

use crate::models::{AuthorizedPatch, Member, Network, Status};

pub const DEFAULT_BASE_URL: &str = "https://api.zerotier.com/api/v1";

#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    #[error("the token was rejected")]
    Unauthorized,
    #[error("this token is not permitted to do that")]
    Forbidden,
    #[error("not found")]
    NotFound,
    #[error("rate limited by ZeroTier")]
    RateLimited,
    #[error("ZeroTier returned an error ({0})")]
    Server(u16),
    #[error("could not reach ZeroTier: {0}")]
    Network(String),
    #[error("invalid base URL: {0}")]
    InvalidBaseUrl(String),
}

/// Only `https://`, or plaintext on loopback (the mock API), ever.
pub fn parse_base_url(raw: &str) -> Result<Url, ApiError> {
    let mut url = Url::parse(raw.trim()).map_err(|_| ApiError::InvalidBaseUrl(raw.to_string()))?;

    let host_is_loopback = matches!(
        url.host_str(),
        Some("127.0.0.1") | Some("[::1]") | Some("::1") | Some("localhost")
    );

    let allowed = match url.scheme() {
        "https" => true,
        "http" => host_is_loopback,
        _ => false,
    };
    if !allowed || url.query().is_some() || url.fragment().is_some() {
        return Err(ApiError::InvalidBaseUrl(raw.to_string()));
    }

    if !url.path().ends_with('/') {
        url.set_path(&format!("{}/", url.path()));
    }
    Ok(url)
}

/// What a successful token check proves.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Validation {
    /// Only available when `GET /status` reports a user; never required.
    pub email: Option<String>,
    /// Networks the token can read. Proves the token is accepted.
    pub networks: usize,
}

#[derive(Clone)]
pub struct ApiClient {
    http: Client,
    base_url: Url,
}

impl ApiClient {
    pub fn new(base_url: &str) -> Result<Self, ApiError> {
        let base_url = parse_base_url(base_url)?;
        let http = Client::builder()
            .timeout(Duration::from_secs(15))
            .user_agent(concat!("zerotier-manager/", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(network_error)?;
        Ok(Self { http, base_url })
    }

    pub fn from_env() -> Result<Self, ApiError> {
        let raw =
            std::env::var("ZEROTIER_API_BASE_URL").unwrap_or_else(|_| DEFAULT_BASE_URL.to_string());
        Self::new(&raw)
    }

    fn endpoint(&self, path: &str) -> Result<Url, ApiError> {
        self.base_url
            .join(path)
            .map_err(|_| ApiError::InvalidBaseUrl(path.to_string()))
    }

    fn authorized(&self, url: Url, token: &str) -> reqwest::RequestBuilder {
        self.http
            .get(url)
            .header("Authorization", format!("token {token}"))
    }

    pub async fn list_networks(&self, token: &str) -> Result<Vec<Network>, ApiError> {
        let request = self.authorized(self.endpoint("network")?, token);
        decode(request.send().await.map_err(network_error)?).await
    }

    pub async fn list_members(
        &self,
        token: &str,
        network_id: &str,
    ) -> Result<Vec<Member>, ApiError> {
        let request = self.authorized(
            self.endpoint(&format!("network/{network_id}/member"))?,
            token,
        );
        decode(request.send().await.map_err(network_error)?).await
    }

    pub async fn set_authorized(
        &self,
        token: &str,
        network_id: &str,
        node_id: &str,
        authorized: bool,
    ) -> Result<Member, ApiError> {
        let url = self.endpoint(&format!("network/{network_id}/member/{node_id}"))?;
        let request = self
            .http
            .post(url)
            .header("Authorization", format!("token {token}"))
            .json(&AuthorizedPatch::new(authorized));
        decode(request.send().await.map_err(network_error)?).await
    }

    /// Prove a token works before storing it.
    ///
    /// `GET /status` answers `200` even for a token the controller will reject
    /// (the spec declares no `401` for it), so it cannot validate on its own.
    /// `GET /network` is the authenticated call the app needs anyway; the
    /// account email is then read best-effort for the confirmation message.
    pub async fn validate_token(&self, token: &str) -> Result<Validation, ApiError> {
        let networks = self.list_networks(token).await?;
        let email = self
            .fetch_status(token)
            .await
            .ok()
            .and_then(|status| status.account_email().map(str::to_owned));
        Ok(Validation {
            email,
            networks: networks.len(),
        })
    }

    async fn fetch_status(&self, token: &str) -> Result<Status, ApiError> {
        let request = self.authorized(self.endpoint("status")?, token);
        decode(request.send().await.map_err(network_error)?).await
    }
}

fn network_error(error: reqwest::Error) -> ApiError {
    ApiError::Network(error.to_string())
}

async fn decode<T: DeserializeOwned>(response: Response) -> Result<T, ApiError> {
    match response.status().as_u16() {
        200..=299 => response.json::<T>().await.map_err(network_error),
        401 => Err(ApiError::Unauthorized),
        403 => Err(ApiError::Forbidden),
        404 => Err(ApiError::NotFound),
        429 => Err(ApiError::RateLimited),
        code => Err(ApiError::Server(code)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use wiremock::matchers::{body_json, header, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    const TOKEN: &str = "tok-abcdefghijklmnopqrstuvwxyz012345";

    fn network_json() -> serde_json::Value {
        json!([{
            "id": "8056c2e21c000001",
            "config": {"name": "Home lab", "private": true},
            "authorizedMemberCount": 9,
            "totalMemberCount": 12,
            "onlineMemberCount": 0
        }])
    }

    fn member_json() -> serde_json::Value {
        json!({
            "nodeId": "abcdef0123",
            "name": "laptop",
            "config": {"authorized": true, "ipAssignments": ["10.0.0.3"]},
            "lastSeen": 1612993673254i64,
            "clientVersion": "1.14.0"
        })
    }

    #[test]
    fn accepts_https_and_loopback_http() {
        assert!(parse_base_url("https://api.zerotier.com/api/v1").is_ok());
        assert!(parse_base_url("http://127.0.0.1:9000").is_ok());
        assert!(parse_base_url("http://[::1]:9000").is_ok());
    }

    #[test]
    fn rejects_plaintext_remote_and_garbage() {
        assert!(matches!(
            parse_base_url("http://example.com/api/v1"),
            Err(ApiError::InvalidBaseUrl(_))
        ));
        assert!(matches!(
            parse_base_url("ftp://127.0.0.1"),
            Err(ApiError::InvalidBaseUrl(_))
        ));
        assert!(matches!(
            parse_base_url("not a url"),
            Err(ApiError::InvalidBaseUrl(_))
        ));
        assert!(matches!(
            parse_base_url(""),
            Err(ApiError::InvalidBaseUrl(_))
        ));
    }

    #[test]
    fn base_url_gets_a_trailing_slash() {
        assert_eq!(
            parse_base_url("http://127.0.0.1:9000").unwrap().as_str(),
            "http://127.0.0.1:9000/"
        );
        assert_eq!(
            parse_base_url("https://api.zerotier.com/api/v1/")
                .unwrap()
                .as_str(),
            "https://api.zerotier.com/api/v1/"
        );
    }

    #[tokio::test]
    async fn lists_networks_with_the_token_header() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/network"))
            .and(header("authorization", &format!("token {TOKEN}")))
            .respond_with(ResponseTemplate::new(200).set_body_json(network_json()))
            .mount(&server)
            .await;

        let client = ApiClient::new(&server.uri()).unwrap();
        let networks = client.list_networks(TOKEN).await.unwrap();

        assert_eq!(networks.len(), 1);
        assert_eq!(networks[0].display_name(), "Home lab");
        assert_eq!(
            networks[0].member_summary().as_deref(),
            Some("9 of 12 authorized")
        );
    }

    #[tokio::test]
    async fn lists_members_with_the_token_header() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/network/8056c2e21c000001/member"))
            .and(header("authorization", &format!("token {TOKEN}")))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([member_json()])))
            .mount(&server)
            .await;

        let client = ApiClient::new(&server.uri()).unwrap();
        let members = client
            .list_members(TOKEN, "8056c2e21c000001")
            .await
            .unwrap();

        assert_eq!(members.len(), 1);
        assert_eq!(members[0].display_name(), "laptop");
        assert_eq!(members[0].is_authorized(), Some(true));
    }

    #[tokio::test]
    async fn set_authorized_posts_only_the_flag_and_returns_the_member() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/network/8056c2e21c000001/member/abcdef0123"))
            .and(header("authorization", &format!("token {TOKEN}")))
            .and(body_json(json!({"config": {"authorized": true}})))
            .respond_with(ResponseTemplate::new(200).set_body_json(member_json()))
            .mount(&server)
            .await;

        let client = ApiClient::new(&server.uri()).unwrap();
        let member = client
            .set_authorized(TOKEN, "8056c2e21c000001", "abcdef0123", true)
            .await
            .unwrap();

        assert_eq!(member.is_authorized(), Some(true));
    }

    #[tokio::test]
    async fn maps_every_documented_failure_status() {
        let server = MockServer::start().await;
        for (code, expected) in [
            (401, "unauthorized"),
            (403, "forbidden"),
            (404, "notfound"),
            (429, "ratelimited"),
            (500, "server"),
        ] {
            let guard = Mock::given(method("GET"))
                .and(path("/network"))
                .respond_with(ResponseTemplate::new(code))
                .expect(1)
                .mount_as_scoped(&server)
                .await;

            let client = ApiClient::new(&server.uri()).unwrap();
            let err = client.list_networks(TOKEN).await.unwrap_err();
            assert_eq!(classify(&err), expected, "status {code}");
            drop(guard);
        }
    }

    #[tokio::test]
    async fn server_error_keeps_the_status_code() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/network"))
            .respond_with(ResponseTemplate::new(503))
            .mount(&server)
            .await;

        let client = ApiClient::new(&server.uri()).unwrap();
        let err = client.list_networks(TOKEN).await.unwrap_err();
        assert!(matches!(err, ApiError::Server(503)), "{err:?}");
    }

    #[tokio::test]
    async fn validates_a_token_through_an_authenticated_call() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/network"))
            .respond_with(ResponseTemplate::new(200).set_body_json(network_json()))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/status"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "version": "1.6.5",
                "user": {"id": "u", "email": "me@example.com"}
            })))
            .mount(&server)
            .await;

        let client = ApiClient::new(&server.uri()).unwrap();
        let validation = client.validate_token(TOKEN).await.unwrap();
        assert_eq!(validation.email.as_deref(), Some("me@example.com"));
        assert_eq!(validation.networks, 1);
    }

    /// The bug this guards: `/status` is 200 for a bad token, so a status-only
    /// check reported "connected" and stored something that could never work.
    #[tokio::test]
    async fn a_200_status_does_not_make_a_rejected_token_valid() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/status"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "version": "1.6.5"
            })))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/network"))
            .respond_with(ResponseTemplate::new(401))
            .mount(&server)
            .await;

        let client = ApiClient::new(&server.uri()).unwrap();
        let error = client.validate_token("not-a-real-token").await.unwrap_err();
        assert!(matches!(error, ApiError::Unauthorized), "{error:?}");
    }

    #[tokio::test]
    async fn unreachable_server_is_a_network_error() {
        let client = ApiClient::new("http://127.0.0.1:1").unwrap();
        let err = client.list_networks(TOKEN).await.unwrap_err();
        assert!(matches!(err, ApiError::Network(_)), "{err:?}");
    }

    fn classify(err: &ApiError) -> &'static str {
        match err {
            ApiError::Unauthorized => "unauthorized",
            ApiError::Forbidden => "forbidden",
            ApiError::NotFound => "notfound",
            ApiError::RateLimited => "ratelimited",
            ApiError::Server(_) => "server",
            ApiError::Network(_) => "network",
            ApiError::InvalidBaseUrl(_) => "baseurl",
        }
    }
}
