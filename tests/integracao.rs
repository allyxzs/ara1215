use ara1215::grafico::chart_svg;
use ara1215::json::parse_shipments;
use ara1215::nucleo::{badge, demo_shipments, load_factor, manage, summary_json, Shipment};
use ara1215::web::PAGE;
use std::collections::BTreeSet;

#[test]
fn demo_indicators() {
    let s = manage(&demo_shipments()).unwrap();
    assert_eq!(s.count, 5);
    assert_eq!(s.delayed, 2);
    assert_eq!(s.at_risk, 1);
    assert_eq!(s.on_time, 2);
    assert_eq!(s.on_time_rate, 60.0);
    assert_eq!(s.total_km, 1265.0);
    assert_eq!(s.total_cost, 7940.0);
    assert_eq!(s.cost_per_km, 6.28);
    assert_eq!(s.mean_load_factor, 63.4);
    assert_eq!(s.worst, "SHP-001");
}

#[test]
fn ranking_by_delay_and_actions() {
    let s = manage(&demo_shipments()).unwrap();
    let ids: Vec<&str> = s.ranking.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(ids, ["SHP-001", "SHP-002", "SHP-003", "SHP-005", "SHP-004"]);
    assert_eq!(s.ranking[0].delay_h, 2.5);
    assert_eq!(s.ranking[0].badge, "delayed");
    assert!(s.ranking[0].actions.contains(&"notify_customer"));
    assert_eq!(s.ranking[2].badge, "at_risk");
    assert!(s.ranking[2].actions.contains(&"priority_dispatch"));
    // SHP-005 is on time but only 20% loaded -> consolidate.
    assert!(s.ranking[3].actions.contains(&"consolidate_load"));
    assert_eq!(s.ranking[4].actions, ["keep_schedule"]);
}

#[test]
fn badge_boundaries() {
    assert_eq!(badge(10.1, 10.0), "delayed");
    assert_eq!(badge(10.0, 10.0), "at_risk"); // exactly at deadline: >90%
    assert_eq!(badge(9.1, 10.0), "at_risk");
    assert_eq!(badge(9.0, 10.0), "on_time"); // exactly 90% is not >90%
    assert_eq!(badge(2.0, 10.0), "on_time");
}

#[test]
fn load_and_cost_per_km() {
    assert_eq!(load_factor(3900.0, 4000.0), 0.975);
    assert_eq!(load_factor(0.0, 4000.0), 0.0);
    let s = manage(&demo_shipments()).unwrap();
    assert_eq!(s.ranking[0].cost_per_km, 7.5); // 3150 / 420
}

#[test]
fn errors() {
    assert!(manage(&[]).is_err());
    let base = demo_shipments()[0].clone();
    let mut bad = base.clone();
    bad.kg = bad.capacity_kg + 1.0;
    assert!(manage(&[bad]).is_err());
    let mut bad = base.clone();
    bad.km = 0.0;
    assert!(manage(&[bad]).is_err());
    let mut bad = base;
    bad.origin = String::new();
    assert!(manage(&[bad]).is_err());
    assert!(parse_shipments("{}").is_err());
    assert!(parse_shipments(r#"{"shipments":[{"id":"X"}]}"#).is_err());
}

#[test]
fn parse_example_bare_array_and_json() {
    let raw = std::fs::read_to_string("exemplo/remessas.json").unwrap();
    let shipments = parse_shipments(&raw).unwrap();
    assert_eq!(shipments.len(), 5);
    let s = manage(&shipments).unwrap();
    let j = summary_json(&s);
    assert!(j.contains("\"onTimeRate\":60"));
    assert!(j.contains("\"worst\":\"SHP-001\""));
    assert!(j.contains("\"badge\":\"at_risk\""));
    let bare = r#"[{"id":"A","origin":"X","destination":"Y","km":10,"kg":5,"capacityKg":10,"deadlineH":2,"durationH":1,"cost":30}]"#;
    let one = parse_shipments(bare).unwrap();
    assert_eq!(one.len(), 1);
    assert_eq!(manage(&one).unwrap().cost_per_km, 3.0);
    let _ = Shipment { id: "z".into(), origin: "a".into(), destination: "b".into(),
        km: 1.0, kg: 0.0, capacity_kg: 1.0, deadline_h: 1.0, duration_h: 0.0, cost: 0.0 };
}

#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(&demo_shipments()), chart_svg(&demo_shipments()));
    assert!(chart_svg(&demo_shipments()).contains("SHP-001"));
    assert!(chart_svg(&demo_shipments()).contains("#2dd4bf"));
}

/// Keys of one `lang:{...}` dictionary in the page, in order.
fn dict_keys(lang: &str) -> BTreeSet<String> {
    let start = PAGE.find(&format!("\n{lang}:{{")).unwrap() + lang.len() + 3;
    let rest = &PAGE[start..];
    let end = [rest.find("},\n"), rest.find("}};")]
        .into_iter()
        .flatten()
        .min()
        .unwrap();
    let body = &rest[..end];
    let mut keys = BTreeSet::new();
    // Scan for `key:"` at start or after a comma.
    let bytes: Vec<char> = body.chars().collect();
    let mut i = 0;
    while i < bytes.len() {
        if i == 0 || bytes[i - 1] == ',' {
            let mut j = i;
            while j < bytes.len() && (bytes[j].is_ascii_alphanumeric() || bytes[j] == '_') {
                j += 1;
            }
            if j > i && j + 1 < bytes.len() && bytes[j] == ':' && bytes[j + 1] == '"' {
                keys.insert(bytes[i..j].iter().collect());
                i = j;
            }
        }
        i += 1;
    }
    keys
}

#[test]
fn trilingual_page_same_keys() {
    for needle in ["en:{", "pt:{", "es:{", "localStorage", "ara1215-lang",
                   "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\""] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
    let (en, pt, es) = (dict_keys("en"), dict_keys("pt"), dict_keys("es"));
    assert!(en.len() >= 30, "only {} keys", en.len());
    assert_eq!(en, pt, "en/pt key sets differ");
    assert_eq!(en, es, "en/es key sets differ");
    for key in ["title", "subtitle", "map", "ranking", "analyze", "limits",
                "delayed", "at_risk", "on_time", "notify_customer"] {
        assert!(en.contains(key), "missing key {key}");
    }
}

#[test]
fn readmes_trilingual() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.md", "README.pt-BR.md", "README.es.md",
                     "assets/demo.gif", "assets/print.png", "assets/grafico.svg",
                     "assets/logo.svg", "12150"] {
            assert!(txt.contains(link), "{f} missing {link}");
        }
    }
}
