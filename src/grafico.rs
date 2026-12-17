use crate::nucleo::{manage, Shipment};

/// Duration vs deadline per shipment (delay ranking order), deterministic.
pub fn chart_svg(shipments: &[Shipment]) -> String {
    let s = manage(shipments).expect("demo shipments are valid");
    let color = |b: &str| match b {
        "delayed" => "#fb7185",
        "at_risk" => "#facc15",
        _ => "#2dd4bf",
    };
    let max_h = s
        .ranking
        .iter()
        .map(|r| r.duration_h.max(r.deadline_h))
        .fold(1.0f64, f64::max);
    let mut out = String::new();
    out.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 880 460\" role=\"img\" aria-label=\"Duration versus deadline by shipment\">\n");
    out.push_str("<rect width=\"880\" height=\"460\" fill=\"#04141a\"/><text x=\"40\" y=\"46\" font-family=\"monospace\" font-size=\"23\" font-weight=\"700\" fill=\"#ccfbf1\">ARA 1215 — Duration vs deadline (h), worst delay first</text>\n");
    for (i, r) in s.ranking.iter().enumerate() {
        let y = 84 + i * 68;
        let w_dur = r.duration_h / max_h * 430.0;
        let x_dl = 250.0 + r.deadline_h / max_h * 430.0;
        out.push_str(&format!(
            "<text x=\"40\" y=\"{}\" font-family=\"monospace\" font-size=\"16\" fill=\"#99f6e4\">{}</text>",
            y + 24, r.id
        ));
        out.push_str(&format!(
            "<rect x=\"250\" y=\"{}\" width=\"{:.1}\" height=\"30\" rx=\"9\" fill=\"{}\"/>",
            y, w_dur, color(r.badge)
        ));
        out.push_str(&format!(
            "<line x1=\"{:.1}\" y1=\"{}\" x2=\"{:.1}\" y2=\"{}\" stroke=\"#f0fdfa\" stroke-width=\"3\"/>",
            x_dl, y - 6, x_dl, y + 36
        ));
        out.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{}\" font-family=\"monospace\" font-size=\"15\" font-weight=\"700\" fill=\"#ffffff\">{:.1}h / {:.1}h {}</text>\n",
            262.0 + w_dur, y + 21, r.duration_h, r.deadline_h, r.badge
        ));
    }
    out.push_str("<text x=\"40\" y=\"438\" font-family=\"monospace\" font-size=\"14\" fill=\"#5eead4\">white tick = deadline · teal on_time · yellow at_risk · rose delayed</text>\n</svg>\n");
    out
}
