//! Seed data: three networks, one of them empty.

use serde_json::{json, Value};

pub struct NetworkSeed {
    pub id: &'static str,
    pub name: &'static str,
    pub private: bool,
    pub members: Vec<Value>,
}

fn member(
    node: &str,
    name: Option<&str>,
    authorized: bool,
    ips: &[&str],
    last_seen: i64,
    version: Option<&str>,
) -> Value {
    json!({
        "id": format!("8056c2e21c000001-{node}"),
        "networkId": "8056c2e21c000001",
        "nodeId": node,
        "controllerId": "8056c2e21c",
        "hidden": false,
        "name": name,
        "description": Value::Null,
        "config": {
            "authorized": authorized,
            "activeBridge": false,
            "ipAssignments": ips,
            "noAutoAssignIps": false,
            "ipAssignmentPools": [],
            "lastAuthorizedTime": if authorized { 1_600_000_000_000i64 } else { 0 },
            "lastDeauthorizedTime": 0,
            "revision": 1,
            "ssoExempt": false,
            "tags": [],
            "vMajor": 1,
            "vMinor": 14,
            "vRev": 0,
            "vProto": 12
        },
        "lastSeen": last_seen,
        "clientVersion": version,
        "protocolVersion": 12,
        "physicalAddress": "203.0.113.7",
        "supportsRulesEngine": true
    })
}

pub fn networks() -> Vec<NetworkSeed> {
    vec![
        NetworkSeed {
            id: "8056c2e21c000001",
            name: "Home lab",
            private: true,
            members: vec![
                member(
                    "abcdef0123",
                    Some("laptop"),
                    true,
                    &["10.0.0.2", "fd00::2"],
                    1_712_000_000_000,
                    Some("v1.14.0"),
                ),
                member(
                    "abcdef0124",
                    Some("desktop"),
                    true,
                    &["10.0.0.3"],
                    1_712_000_100_000,
                    Some("v1.14.0"),
                ),
                member(
                    "abcdef0125",
                    Some("raspberry-pi"),
                    true,
                    &["10.0.0.4"],
                    1_711_999_000_000,
                    Some("v1.12.2"),
                ),
                member(
                    "abcdef0126",
                    Some("phone"),
                    false,
                    &[],
                    1_711_000_000_000,
                    Some("v1.14.0"),
                ),
                member(
                    "abcdef0127",
                    Some("nas"),
                    true,
                    &["10.0.0.10", "10.0.0.11", "fd00::10"],
                    1_712_000_200_000,
                    Some("v1.14.0"),
                ),
                member("abcdef0128", None, false, &[], 0, None),
                member(
                    "abcdef0129",
                    Some("printer"),
                    true,
                    &["10.0.0.20"],
                    1_710_000_000_000,
                    Some("v1.10.6"),
                ),
                member(
                    "abcdef012a",
                    Some("tablet"),
                    false,
                    &[],
                    1_710_500_000_000,
                    Some("v1.14.0"),
                ),
                member(
                    "abcdef012b",
                    Some("server"),
                    true,
                    &["10.0.0.30"],
                    1_712_000_300_000,
                    Some("v1.14.0"),
                ),
                member(
                    "abcdef012c",
                    Some("tv"),
                    true,
                    &["10.0.0.40"],
                    1_709_000_000_000,
                    Some("v1.8.9"),
                ),
                member(
                    "abcdef012d",
                    Some("watch"),
                    true,
                    &[],
                    1_708_000_000_000,
                    None,
                ),
                member(
                    "abcdef012e",
                    Some("camera"),
                    true,
                    &["10.0.0.50"],
                    1_707_000_000_000,
                    Some("v1.14.0"),
                ),
            ],
        },
        NetworkSeed {
            id: "8056c2e21c000002",
            name: "Guest wifi",
            private: false,
            members: vec![
                member(
                    "deadbeef01",
                    Some("visitor-phone"),
                    true,
                    &["10.1.0.2"],
                    1_712_000_400_000,
                    Some("v1.14.0"),
                ),
                member(
                    "deadbeef02",
                    Some("visitor-laptop"),
                    true,
                    &["10.1.0.3"],
                    1_712_000_500_000,
                    Some("v1.14.0"),
                ),
                member(
                    "deadbeef03",
                    Some("old-tablet"),
                    false,
                    &[],
                    0,
                    Some("v1.6.4"),
                ),
                member("deadbeef04", None, false, &[], 0, None),
            ],
        },
        NetworkSeed {
            id: "8056c2e21c000003",
            name: "Empty net",
            private: true,
            members: vec![],
        },
    ]
}
