//! Wire models, hand-derived from `docs/api/zerotier-api-spec-v1.json`.
//!
//! The spec declares no schema for the two list endpoints, so these carry only
//! the fields the UI reads, default everything, and ignore unknown keys.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Network {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub config: NetworkConfig,
    #[serde(default)]
    pub authorized_member_count: Option<i64>,
    #[serde(default)]
    pub total_member_count: Option<i64>,
    /// Read and discarded: the spec warns it may be `0` on list endpoints, so
    /// the UI must never show it.
    #[serde(default)]
    pub online_member_count: Option<i64>,
}

impl Network {
    pub fn display_name(&self) -> &str {
        self.config
            .name
            .as_deref()
            .filter(|name| !name.trim().is_empty())
            .unwrap_or(&self.id)
    }

    /// "9 of 12 authorized", or the bare total when counts are absent.
    pub fn member_summary(&self) -> Option<String> {
        match (self.authorized_member_count, self.total_member_count) {
            (Some(authorized), Some(total)) => Some(format!("{authorized} of {total} authorized")),
            (None, Some(total)) => Some(format!("{total} members")),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct NetworkConfig {
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Member {
    #[serde(default)]
    pub node_id: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub config: MemberConfig,
    #[serde(default)]
    pub last_seen: Option<i64>,
    #[serde(default)]
    pub client_version: Option<String>,
}

impl Member {
    pub fn display_name(&self) -> &str {
        self.name
            .as_deref()
            .filter(|name| !name.trim().is_empty())
            .or(self.node_id.as_deref())
            .unwrap_or("Unnamed member")
    }

    pub fn node_id(&self) -> &str {
        self.node_id.as_deref().unwrap_or("")
    }

    pub fn is_authorized(&self) -> Option<bool> {
        self.config.authorized
    }

    pub fn ip_assignments(&self) -> &[String] {
        &self.config.ip_assignments
    }

    /// `lastSeen` is milliseconds since the epoch; 0 and None both mean "unseen".
    pub fn last_seen_millis(&self) -> Option<i64> {
        self.last_seen.filter(|millis| *millis > 0)
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MemberConfig {
    #[serde(default)]
    pub authorized: Option<bool>,
    #[serde(default)]
    pub ip_assignments: Vec<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub user: Option<StatusUser>,
}

impl Status {
    pub fn account_email(&self) -> Option<&str> {
        self.user.as_ref()?.email.as_deref()
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct StatusUser {
    #[serde(default)]
    pub email: Option<String>,
}

/// The only write the app performs: `{"config":{"authorized":bool}}`.
#[derive(Debug, Clone, Serialize)]
pub struct AuthorizedPatch {
    config: AuthorizedFlag,
}

#[derive(Debug, Clone, Serialize)]
struct AuthorizedFlag {
    authorized: bool,
}

impl AuthorizedPatch {
    pub fn new(authorized: bool) -> Self {
        Self {
            config: AuthorizedFlag { authorized },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NETWORK: &str = r#"{
        "id": "8056c2e21c000001",
        "clock": 12345,
        "config": {
            "name": "Home lab",
            "private": true,
            "mtu": 2800
        },
        "authorizedMemberCount": 9,
        "totalMemberCount": 12,
        "onlineMemberCount": 0,
        "tagsByName": null
    }"#;

    #[test]
    fn parses_network_list_item() {
        let n: Network = serde_json::from_str(NETWORK).unwrap();
        assert_eq!(n.id, "8056c2e21c000001");
        assert_eq!(n.display_name(), "Home lab");
        assert_eq!(n.authorized_member_count, Some(9));
        assert_eq!(n.total_member_count, Some(12));
        assert_eq!(n.member_summary().as_deref(), Some("9 of 12 authorized"));
    }

    #[test]
    fn network_falls_back_to_id_when_unnamed() {
        let n: Network = serde_json::from_str(r#"{"id":"8056c2e21c000001","config":{}}"#).unwrap();
        assert_eq!(n.display_name(), "8056c2e21c000001");
        assert_eq!(n.member_summary(), None);
    }

    #[test]
    fn network_survives_missing_config() {
        let n: Network = serde_json::from_str(r#"{"id":"8056c2e21c000001"}"#).unwrap();
        assert_eq!(n.display_name(), "8056c2e21c000001");
        assert_eq!(n.authorized_member_count, None);
    }

    const MEMBER: &str = r#"{
        "id": "8056c2e21c000001-abcdef0123",
        "networkId": "8056c2e21c000001",
        "nodeId": "abcdef0123",
        "controllerId": "8056c2e21c",
        "name": "laptop",
        "description": null,
        "config": {
            "authorized": true,
            "ipAssignments": ["10.0.0.3", "fd00::3"],
            "noAutoAssignIps": false,
            "tags": [[1, 2]]
        },
        "lastSeen": 1612993673254,
        "clientVersion": "1.14.0",
        "protocolVersion": 12,
        "supportsRulesEngine": true
    }"#;

    #[test]
    fn parses_member_and_ignores_unknown_fields() {
        let m: Member = serde_json::from_str(MEMBER).unwrap();
        assert_eq!(m.display_name(), "laptop");
        assert_eq!(m.node_id(), "abcdef0123");
        assert_eq!(m.is_authorized(), Some(true));
        assert_eq!(m.ip_assignments(), vec!["10.0.0.3", "fd00::3"]);
        assert_eq!(m.client_version.as_deref(), Some("1.14.0"));
        assert_eq!(m.last_seen, Some(1612993673254));
    }

    #[test]
    fn member_tolerates_null_authorized_and_missing_name() {
        let m: Member =
            serde_json::from_str(r#"{"nodeId":"deadbeef00","config":{"authorized":null}}"#)
                .unwrap();
        assert_eq!(m.is_authorized(), None);
        assert_eq!(m.display_name(), "deadbeef00");
        assert!(m.ip_assignments().is_empty());
    }

    #[test]
    fn member_without_name_or_node_id_still_renders() {
        let m: Member = serde_json::from_str(r#"{}"#).unwrap();
        assert_eq!(m.display_name(), "Unnamed member");
    }

    #[test]
    fn zero_last_seen_is_treated_as_never_seen() {
        let m: Member = serde_json::from_str(r#"{"lastSeen":0}"#).unwrap();
        assert_eq!(m.last_seen_millis(), None);
    }

    #[test]
    fn status_exposes_the_account_email() {
        let s: Status = serde_json::from_str(
            r#"{"version":"1.6.5","user":{"id":"u","email":"me@example.com"},"readOnlyMode":false}"#,
        )
        .unwrap();
        assert_eq!(s.account_email(), Some("me@example.com"));
    }

    #[test]
    fn authorized_patch_serializes_only_the_flag() {
        let body = serde_json::to_value(AuthorizedPatch::new(true)).unwrap();
        assert_eq!(body, serde_json::json!({"config": {"authorized": true}}));

        let body = serde_json::to_value(AuthorizedPatch::new(false)).unwrap();
        assert_eq!(body, serde_json::json!({"config": {"authorized": false}}));
    }
}
