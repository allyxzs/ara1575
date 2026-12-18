//! Core of ARA 1575 Refugee Support Guide: records, readiness, urgency, next steps.
use std::collections::BTreeMap;

#[derive(Clone, Debug)]
pub struct Item {
    pub name: String,
    pub kind: String,
    pub level: i64,
    pub status: String,
    pub evidence: i64,
}

#[derive(Clone, Debug)]
pub struct Step {
    pub name: String,
    pub action: String,
}

#[derive(Clone, Debug)]
pub struct Summary {
    pub count: usize,
    pub readiness_pct: i64,
    pub urgent: Vec<String>,
    pub evidence_gaps: Vec<String>,
    pub avg_level: f64,
    pub by_kind: BTreeMap<String, usize>,
    pub by_status: BTreeMap<String, usize>,
    pub items: Vec<Item>,
    pub next_steps: Vec<Step>,
}

pub const KINDS: [&str; 5] = ["housing", "health", "language", "education", "legal"];

pub fn bucket(status: &str) -> Option<&'static str> {
    match status {
        "met" => Some("done"),
        "in_progress" => Some("progress"),
        "open" => Some("open"),
        _ => None,
    }
}

fn action(it: &Item) -> &'static str {
    match bucket(&it.status) {
        Some("done") => "keep_record",
        _ if it.level >= 4 && it.evidence == 0 => "collect_evidence",
        _ if it.level >= 4 => "escalate",
        _ if it.evidence == 0 => "collect_evidence",
        Some("progress") => "follow_up",
        _ => "start",
    }
}

pub fn analyze(items: &[Item]) -> Result<Summary, String> {
    if items.is_empty() {
        return Err("no items".to_string());
    }
    for it in items {
        if it.name.is_empty() {
            return Err("item without name".to_string());
        }
        if !KINDS.contains(&it.kind.as_str()) {
            return Err(format!("unknown kind: {}", it.kind));
        }
        if bucket(&it.status).is_none() {
            return Err(format!("unknown status: {}", it.status));
        }
        if !(1..=5).contains(&it.level) {
            return Err("level must be 1-5".to_string());
        }
        if it.evidence < 0 {
            return Err("negative evidence".to_string());
        }
    }
    let mut ordered = items.to_vec();
    ordered.sort_by(|x, y| y.level.cmp(&x.level).then(x.name.cmp(&y.name)));
    let done = items.iter().filter(|i| bucket(&i.status) == Some("done")).count();
    let prog = items.iter().filter(|i| bucket(&i.status) == Some("progress")).count();
    let readiness_pct = ((done as f64 + 0.5 * prog as f64) / items.len() as f64 * 100.0).round() as i64;
    let urgent: Vec<String> = ordered.iter()
        .filter(|i| i.level >= 4 && bucket(&i.status) != Some("done"))
        .map(|i| i.name.clone()).collect();
    let evidence_gaps: Vec<String> = ordered.iter()
        .filter(|i| i.evidence == 0 && bucket(&i.status) != Some("done"))
        .map(|i| i.name.clone()).collect();
    let mut by_kind = BTreeMap::new();
    let mut by_status = BTreeMap::new();
    for it in &ordered {
        *by_kind.entry(it.kind.clone()).or_insert(0) += 1;
        *by_status.entry(it.status.clone()).or_insert(0) += 1;
    }
    let avg_level = (items.iter().map(|i| i.level).sum::<i64>() as f64 / items.len() as f64 * 100.0).round() / 100.0;
    let next_steps = ordered.iter()
        .filter(|i| bucket(&i.status) != Some("done"))
        .map(|i| Step { name: i.name.clone(), action: action(i).to_string() })
        .collect();
    Ok(Summary {
        count: items.len(), readiness_pct, urgent, evidence_gaps, avg_level,
        by_kind, by_status, items: ordered, next_steps,
    })
}

fn item(name: &str, kind: &str, level: i64, status: &str, evidence: i64) -> Item {
    Item { name: name.to_string(), kind: kind.to_string(), level, status: status.to_string(), evidence }
}

pub fn demo_items() -> Vec<Item> {
    vec![
        item("Temporary shelter placement", "housing", 5, "in_progress", 2),
        item("Health registration card", "health", 4, "met", 3),
        item("Portuguese course enrollment", "language", 3, "in_progress", 1),
        item("School enrollment for children", "education", 4, "open", 0),
        item("Asylum claim legal aid", "legal", 5, "open", 1),
        item("Work permit guidance", "legal", 4, "in_progress", 0),
    ]
}

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn map_json(m: &BTreeMap<String, usize>) -> String {
    let parts: Vec<String> = m.iter().map(|(k, v)| format!("\"{}\":{}", esc(k), v)).collect();
    format!("{{{}}}", parts.join(","))
}

fn list_json(v: &[String]) -> String {
    let parts: Vec<String> = v.iter().map(|s| format!("\"{}\"", esc(s))).collect();
    format!("[{}]", parts.join(","))
}

pub fn summary_json(s: &Summary) -> String {
    let items: Vec<String> = s.items.iter().map(|i| format!(
        "{{\"name\":\"{}\",\"kind\":\"{}\",\"level\":{},\"status\":\"{}\",\"evidence\":{}}}",
        esc(&i.name), esc(&i.kind), i.level, esc(&i.status), i.evidence)).collect();
    let steps: Vec<String> = s.next_steps.iter().map(|x| format!(
        "{{\"name\":\"{}\",\"action\":\"{}\"}}", esc(&x.name), esc(&x.action))).collect();
    format!(
        "{{\"agent\":\"ara1575\",\"date\":\"2026-12-18\",\"count\":{},\"readiness_pct\":{},\"urgent_count\":{},\"urgent\":{},\"evidence_gaps\":{},\"avg_level\":{},\"by_kind\":{},\"by_status\":{},\"items\":[{}],\"next_steps\":[{}]}}",
        s.count, s.readiness_pct, s.urgent.len(), list_json(&s.urgent), list_json(&s.evidence_gaps),
        s.avg_level, map_json(&s.by_kind), map_json(&s.by_status), items.join(","), steps.join(","))
}
