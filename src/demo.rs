//! Embedded, process-local simulation. No external service or persistent credentials.
use serde_json::{json, Value};
use std::sync::{Mutex, OnceLock};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

const PROXIES: &str = include_str!("../fixtures/proxies.json");
static GROUPS: OnceLock<Mutex<Value>> = OnceLock::new();
fn groups() -> std::sync::MutexGuard<'static, Value> {
    GROUPS
        .get_or_init(|| Mutex::new(serde_json::from_str(PROXIES).unwrap()))
        .lock()
        .unwrap()
}

pub fn proxies() -> Value {
    groups().clone()
}

fn select(p: &mut Value, name: &str) -> bool {
    if !p["Mode"]["all"]
        .as_array()
        .is_some_and(|a| a.iter().any(|n| n == name))
    {
        return false;
    }
    p["Mode"]["now"] = json!(name);
    true
}

pub fn choose(name: &str) -> bool {
    select(&mut groups()["proxies"], name)
}

fn refresh(p: &mut Value) {
    for node in p.as_object_mut().unwrap().values_mut() {
        if let Some(ms) = node["history"][0]["delay"].as_u64().filter(|n| *n > 0) {
            // Alternating small changes keep the ordering and active route intact.
            node["history"][0]["delay"] = json!(ms ^ 4);
        }
    }
}

pub fn check() {
    refresh(&mut groups()["proxies"]);
}

pub fn site(host: &str) -> Value {
    let mut result: Value = serde_json::from_str(include_str!("../fixtures/site.json")).unwrap();
    result["host"] = json!(host);
    if crate::outage()
        && ["youtube.com", "discord.com"]
            .iter()
            .any(|d| host == *d || host.ends_with(&format!(".{d}")))
    {
        result["vpn"] = json!({"code":28,"status":0});
    }
    result
}

fn frame(start: u64, elapsed: f64, now: u64, outage: bool) -> Value {
    let mut v: Value = serde_json::from_str(include_str!("../fixtures/snapshot.json")).unwrap();
    let t = elapsed;
    // Bounded derivatives keep both simulated cumulative counters monotonic.
    let rx = (75e6 + 2.2e6 * t + 7e6 * (t / 4.).sin() + 2e5 * t.sin()) as u64;
    let tx = (12e6 + 4e5 * t + 7e5 * (t / 2.).sin()) as u64;
    v["time"] = json!(12_000. + t);
    v["cpu"] = json!([10_000. + 100. * t, 8300. + 76. * t + 45. * (t / 3.).sin()]);
    v["cpu_temp"] = json!(51000 + (2200. * (t / 10.).sin()) as i32);
    v["eth1"] = json!([rx, tx, 1000]);
    v["lan1"] = json!([tx, rx, 1000]);
    v["checked"] = json!(now);
    v["backup"] = json!(start.saturating_sub(3600));
    v["pc_backup"] = json!(start.saturating_sub(3550));
    for event in v["events"].as_array_mut().unwrap() {
        let age = 1_700_000_000u64.saturating_sub(event["time"].as_u64().unwrap());
        event["time"] = json!(start.saturating_sub(age));
    }
    let sub = &mut v["subscription"];
    sub["checked"] = json!(start.saturating_sub(1800));
    sub["updated"] = json!(start.saturating_sub(2100));
    sub["expire"] = json!(start + 30 * 86400);
    for s in v["sites"].as_array_mut().unwrap() {
        s["checked"] = json!(now);
        if outage && matches!(s["name"].as_str(), Some("YouTube" | "Discord")) {
            s["ok"] = json!(false);
            s["status"] = json!(0);
            s["code"] = json!(28);
            s["ms"] = Value::Null;
        }
    }
    v
}

pub fn snapshot() -> Value {
    static START: OnceLock<(u64, Instant)> = OnceLock::new();
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let (start, clock) = START.get_or_init(|| (now, Instant::now()));
    frame(*start, clock.elapsed().as_secs_f64(), now, crate::outage())
}

#[test]
fn isolated_selection_and_checks() {
    let mut fixture: Value = serde_json::from_str(PROXIES).unwrap();
    let p = &mut fixture["proxies"];
    let name = p["Auto"]["all"][1].as_str().unwrap().to_owned();
    assert!(select(p, &name));
    let before = p[&name].clone();
    refresh(p);
    assert_ne!(before, p[&name]);
    assert!(!select(p, "unknown"));
    assert_eq!(p["Mode"]["now"], name);
    assert!(select(p, "Auto"));
}

#[test]
fn outage_is_local_to_two_services() {
    let a = frame(40_000, 0., 40_000, true);
    let b = frame(40_000, 2., 40_002, false);
    assert_eq!(
        a["sites"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|s| s["ok"] == false)
            .count(),
        2
    );
    assert!(b["sites"]
        .as_array()
        .unwrap()
        .iter()
        .all(|s| s["ok"] == true));
    assert_eq!(a["events"], b["events"]);
    assert_eq!(a["backup"], b["backup"]);
    assert!(crate::router::rate(&a, &b, "eth1", 0).unwrap() > 0.);
}
