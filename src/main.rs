use ara1215::grafico::chart_svg;
use ara1215::json::parse_shipments;
use ara1215::nucleo::{demo_shipments, manage, summary_json, Summary};
use ara1215::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(s: &Summary, lang: &str) {
    let (title, ontime, totkm, costkm, load, worst) = match lang {
        "pt" => ("ARA 1215 — Gestor de Logística (demo, 2026-12-17)", "taxa no prazo", "km totais", "custo/km", "carga média", "maior atraso"),
        "es" => ("ARA 1215 — Gestor de Logística (demo, 2026-12-17)", "tasa a tiempo", "km totales", "coste/km", "carga media", "mayor retraso"),
        _ => ("ARA 1215 — Logistics Manager (demo, 2026-12-17)", "on-time rate", "total km", "cost/km", "mean load", "worst delay"),
    };
    println!("{}", title);
    for r in &s.ranking {
        println!(
            "- {} {:<11} -> {:<11} {:<8} delay {:+.1}h load {:>5.1}% {:.0} km cost {:.0} -> {}",
            r.id, r.origin, r.destination, r.badge, r.delay_h,
            r.load_factor * 100.0, r.km, r.cost, r.actions.join(", ")
        );
    }
    println!(
        "{} shipments · {} {:.0}% · {} {:.0} · {} {:.2} · {} {:.1}% · {} {} ({} delayed, {} at_risk, {} on_time)",
        s.count, ontime, s.on_time_rate, totkm, s.total_km, costkm, s.cost_per_km,
        load, s.mean_load_factor, worst, s.worst, s.delayed, s.at_risk, s.on_time
    );
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(stream, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, ctype, body.len(), body);
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:12150").expect("bind 127.0.0.1:12150");
    println!("ARA 1215 Logistics Manager at http://127.0.0.1:12150");
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        // Read headers + full body (Content-Length), packets may arrive split.
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 { break; }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos].lines()
                    .find_map(|l| l.to_lowercase().strip_prefix("content-length:")
                        .and_then(|v| v.trim().parse().ok()))
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want { break; }
            }
            if raw.len() > 1_000_000 { break; }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(&mut stream, "200 OK", "application/json",
                "{\"ok\":true,\"agente\":\"ara1215\",\"porta\":12150}");
        } else if first.starts_with("GET /api/demo") {
            let s = manage(&demo_shipments()).unwrap();
            respond(&mut stream, "200 OK", "application/json", &summary_json(&s));
        } else if first.starts_with("POST /api/manage") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_shipments(body).and_then(|r| manage(&r)) {
                Ok(s) => respond(&mut stream, "200 OK", "application/json", &summary_json(&s)),
                Err(e) => respond(&mut stream, "400 Bad Request", "application/json",
                    &format!("{{\"error\":\"{}\"}}", ara1215::json::escape(&e))),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}");
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args.windows(2).find(|w| w[0] == "--lang")
        .map(|w| w[1].as_str()).unwrap_or("en");
    let json = args.iter().any(|a| a == "--json");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1215 1.0.0"),
        "demo" => {
            let s = manage(&demo_shipments()).unwrap();
            if json { println!("{}", summary_json(&s)); } else { show(&s, lang); }
        }
        "manage" | "gerenciar" => {
            let path = args.iter().skip(1).find(|a| !a.starts_with("--"))
                .expect("usage: ara1215 manage exemplo/remessas.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            let shipments = parse_shipments(&raw).expect("parse shipments");
            let s = manage(&shipments).expect("manage");
            if json { println!("{}", summary_json(&s)); } else { show(&s, lang); }
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg(&demo_shipments())).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo [--json] | manage <file.json> [--json] | grafico [out.svg] | serve | --version [--lang en|pt|es]");
            std::process::exit(2);
        }
    }
}
