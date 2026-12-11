//! The encoder and the parser against `fixtures/sts_packets.json`: packets written by a second,
//! independent implementation (Python, following Feetech's SDK). They are computed, not captured.
#![allow(clippy::unwrap_used, clippy::expect_used, missing_docs)]

use serde_json::Value;
use zancudo_sts::packet;
use zancudo_sts::{Feedback, parse_status};

fn bytes(v: &Value) -> Vec<u8> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|b| b.as_u64().unwrap() as u8)
        .collect()
}

fn num(v: &Value) -> u8 {
    v.as_u64().unwrap() as u8
}

#[test]
fn every_fixture_matches_byte_for_byte() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../fixtures/sts_packets.json"
    ))
    .unwrap();
    let doc: Value = serde_json::from_str(&text).unwrap();
    let cases = doc["cases"].as_array().unwrap();
    let mut seen = 0;
    for c in cases {
        let (name, want) = (c["name"].as_str().unwrap(), bytes(&c["bytes"]));
        let mut out = [0u8; 128];
        let n = match c["kind"].as_str().unwrap() {
            "ping" => packet::ping(num(&c["id"]), &mut out).unwrap(),
            "read" => packet::read(num(&c["id"]), num(&c["addr"]), num(&c["len"]), &mut out).unwrap(),
            "write" => packet::write(num(&c["id"]), num(&c["addr"]), &bytes(&c["data"]), &mut out).unwrap(),
            "reg_write" => {
                packet::reg_write(num(&c["id"]), num(&c["addr"]), &bytes(&c["data"]), &mut out).unwrap()
            }
            "action" => packet::action(num(&c["id"]), &mut out).unwrap(),
            "sync_read" => {
                packet::sync_read(num(&c["addr"]), num(&c["len"]), &bytes(&c["ids"]), &mut out).unwrap()
            }
            "sync_write_positions" => {
                let ticks: Vec<i16> = c["ticks"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|t| t.as_i64().unwrap() as i16)
                    .collect();
                packet::sync_write_positions(&bytes(&c["ids"]), &ticks, &mut out).unwrap()
            }
            "status_feedback" => {
                let (st, used) = parse_status(&want).unwrap();
                assert_eq!((used, st.id), (want.len(), num(&c["id"])), "{name}");
                let f = Feedback::decode(st.params).unwrap();
                let e = &c["expect"];
                assert_eq!(
                    i64::from(f.position_ticks),
                    e["position_ticks"].as_i64().unwrap(),
                    "{name}"
                );
                assert_eq!(
                    i64::from(f.speed_ticks_s),
                    e["speed_ticks_s"].as_i64().unwrap(),
                    "{name}"
                );
                assert_eq!(
                    i64::from(f.load_permille),
                    e["load_permille"].as_i64().unwrap(),
                    "{name}"
                );
                assert_eq!(
                    u64::from(f.voltage_dv),
                    e["voltage_dv"].as_u64().unwrap(),
                    "{name}"
                );
                assert_eq!(
                    u64::from(f.temperature_c),
                    e["temperature_c"].as_u64().unwrap(),
                    "{name}"
                );
                assert_eq!(f.moving, e["moving"].as_bool().unwrap(), "{name}");
                assert_eq!(
                    i64::from(f.current_raw),
                    e["current_raw"].as_i64().unwrap(),
                    "{name}"
                );
                seen += 1;
                continue;
            }
            "status" => {
                let (st, used) = parse_status(&want).unwrap();
                assert_eq!(
                    (used, st.id, st.error.0),
                    (want.len(), num(&c["id"]), num(&c["error"])),
                    "{name}"
                );
                assert!(st.error.overheat());
                seen += 1;
                continue;
            }
            other => panic!("unknown fixture kind {other}"),
        };
        assert_eq!(&out[..n], &want[..], "{name}");
        seen += 1;
    }
    assert_eq!(seen, cases.len());
    assert!(seen >= 13);
}
