//! Core of ARA 1215 Logistics Manager: shipment indicators, badges,
//! delay ranking and recommended actions. Pure and testable.

#[derive(Debug, Clone, PartialEq)]
pub struct Shipment {
    pub id: String,
    pub origin: String,
    pub destination: String,
    pub km: f64,
    pub kg: f64,
    pub capacity_kg: f64,
    pub deadline_h: f64,
    pub duration_h: f64,
    pub cost: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub id: String,
    pub origin: String,
    pub destination: String,
    pub km: f64,
    pub kg: f64,
    pub capacity_kg: f64,
    pub deadline_h: f64,
    pub duration_h: f64,
    pub cost: f64,
    pub delay_h: f64,     // duration - deadline (negative = early)
    pub load_factor: f64, // kg / capacityKg, 0..=1
    pub cost_per_km: f64,
    pub badge: &'static str, // delayed | at_risk | on_time
    pub actions: Vec<&'static str>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Summary {
    pub count: usize,
    pub on_time_rate: f64, // % with duration <= deadline (at_risk counts as on time)
    pub total_km: f64,
    pub total_cost: f64,
    pub cost_per_km: f64,
    pub mean_load_factor: f64, // %
    pub delayed: usize,
    pub at_risk: usize,
    pub on_time: usize,
    pub worst: String, // id with the largest delay
    pub ranking: Vec<Row>, // by delay, descending
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// Badge rule: delayed if duration > deadline; at_risk if still on time
/// but duration uses more than 90% of the deadline; otherwise on_time.
pub fn badge(duration_h: f64, deadline_h: f64) -> &'static str {
    if duration_h > deadline_h {
        "delayed"
    } else if duration_h > 0.9 * deadline_h {
        "at_risk"
    } else {
        "on_time"
    }
}

pub fn load_factor(kg: f64, capacity_kg: f64) -> f64 {
    if capacity_kg <= 0.0 {
        0.0
    } else {
        kg / capacity_kg
    }
}

pub fn actions_for(badge: &str, load: f64) -> Vec<&'static str> {
    match badge {
        "delayed" => vec!["notify_customer", "expedite_next_leg", "review_bottleneck"],
        "at_risk" => vec!["priority_dispatch", "protect_buffer"],
        _ if load < 0.4 => vec!["consolidate_load", "keep_schedule"],
        _ => vec!["keep_schedule"],
    }
}

fn validate(s: &Shipment) -> Result<(), String> {
    if s.id.is_empty() || s.origin.is_empty() || s.destination.is_empty() {
        return Err("shipment needs id, origin and destination".into());
    }
    if s.km <= 0.0 {
        return Err(format!("km must be > 0 in {}", s.id));
    }
    if s.capacity_kg <= 0.0 {
        return Err(format!("capacityKg must be > 0 in {}", s.id));
    }
    if s.kg < 0.0 || s.kg > s.capacity_kg {
        return Err(format!("kg out of 0..capacityKg in {}", s.id));
    }
    if s.deadline_h <= 0.0 || s.duration_h < 0.0 || s.cost < 0.0 {
        return Err(format!("deadlineH/durationH/cost invalid in {}", s.id));
    }
    Ok(())
}

pub fn manage(shipments: &[Shipment]) -> Result<Summary, String> {
    if shipments.is_empty() {
        return Err("no shipments".into());
    }
    let mut ranking = Vec::new();
    for s in shipments {
        validate(s)?;
        let b = badge(s.duration_h, s.deadline_h);
        let load = load_factor(s.kg, s.capacity_kg);
        ranking.push(Row {
            id: s.id.clone(),
            origin: s.origin.clone(),
            destination: s.destination.clone(),
            km: s.km,
            kg: s.kg,
            capacity_kg: s.capacity_kg,
            deadline_h: s.deadline_h,
            duration_h: s.duration_h,
            cost: s.cost,
            delay_h: round2(s.duration_h - s.deadline_h),
            load_factor: load,
            cost_per_km: round2(s.cost / s.km),
            badge: b,
            actions: actions_for(b, load),
        });
    }
    // Ranking by delay, worst first; id breaks ties deterministically.
    ranking.sort_by(|a, b| {
        b.delay_h
            .partial_cmp(&a.delay_h)
            .unwrap()
            .then_with(|| a.id.cmp(&b.id))
    });
    let count = ranking.len();
    let delayed = ranking.iter().filter(|r| r.badge == "delayed").count();
    let at_risk = ranking.iter().filter(|r| r.badge == "at_risk").count();
    let on_time = ranking.iter().filter(|r| r.badge == "on_time").count();
    let total_km = round2(ranking.iter().map(|r| r.km).sum());
    let total_cost = round2(ranking.iter().map(|r| r.cost).sum());
    Ok(Summary {
        count,
        on_time_rate: round2((count - delayed) as f64 / count as f64 * 100.0),
        total_km,
        total_cost,
        cost_per_km: if total_km > 0.0 { round2(total_cost / total_km) } else { 0.0 },
        mean_load_factor: round2(
            ranking.iter().map(|r| r.load_factor).sum::<f64>() / count as f64 * 100.0,
        ),
        delayed,
        at_risk,
        on_time,
        worst: ranking[0].id.clone(),
        ranking,
    })
}

/// Fictional, fixed demo (reference date 2026-12-17): 5 routes,
/// 2 delayed and 1 at risk.
pub fn demo_shipments() -> Vec<Shipment> {
    let s = |id: &str, o: &str, d: &str, km, kg, cap, dl, dur, cost| Shipment {
        id: id.into(),
        origin: o.into(),
        destination: d.into(),
        km,
        kg,
        capacity_kg: cap,
        deadline_h: dl,
        duration_h: dur,
        cost,
    };
    vec![
        s("SHP-001", "Hub Norte", "Porto Leste", 420.0, 8200.0, 10000.0, 10.0, 12.5, 3150.0),
        s("SHP-002", "CD Central", "Vale Sul", 310.0, 4600.0, 8000.0, 8.0, 9.2, 1860.0),
        s("SHP-003", "Hub Norte", "Serra Alta", 180.0, 3900.0, 4000.0, 6.0, 5.6, 990.0),
        s("SHP-004", "Porto Leste", "Capital", 260.0, 7200.0, 12000.0, 9.0, 6.8, 1560.0),
        s("SHP-005", "CD Central", "Litoral", 95.0, 1200.0, 6000.0, 4.0, 2.4, 380.0),
    ]
}

pub fn summary_json(s: &Summary) -> String {
    let items: Vec<String> = s
        .ranking
        .iter()
        .map(|r| {
            let acts: Vec<String> = r.actions.iter().map(|x| format!("\"{}\"", x)).collect();
            format!(
                "{{\"id\":\"{}\",\"origin\":\"{}\",\"destination\":\"{}\",\"km\":{},\"kg\":{},\"capacityKg\":{},\"deadlineH\":{},\"durationH\":{},\"cost\":{},\"delayH\":{},\"loadFactor\":{},\"costPerKm\":{},\"badge\":\"{}\",\"actions\":[{}]}}",
                crate::json::escape(&r.id),
                crate::json::escape(&r.origin),
                crate::json::escape(&r.destination),
                r.km, r.kg, r.capacity_kg, r.deadline_h, r.duration_h, r.cost,
                r.delay_h, r.load_factor, r.cost_per_km, r.badge, acts.join(",")
            )
        })
        .collect();
    format!(
        "{{\"agent\":\"ara1215\",\"date\":\"2026-12-17\",\"count\":{},\"onTimeRate\":{},\"totalKm\":{},\"totalCost\":{},\"costPerKm\":{},\"meanLoadFactor\":{},\"delayed\":{},\"atRisk\":{},\"onTime\":{},\"worst\":\"{}\",\"ranking\":[{}]}}",
        s.count, s.on_time_rate, s.total_km, s.total_cost, s.cost_per_km,
        s.mean_load_factor, s.delayed, s.at_risk, s.on_time,
        crate::json::escape(&s.worst), items.join(",")
    )
}
