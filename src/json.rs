//! Minimal JSON helpers (no external crates): parse shipment objects, escape strings.
use crate::nucleo::Shipment;

pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
}

fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(out),
            '\\' => match chars.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some(other) => out.push(other),
                None => return None,
            },
            _ => out.push(c),
        }
    }
    None
}

fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || matches!(c, '.' | '-' | '+' | 'e' | 'E') {
            end = j + c.len_utf8();
        } else {
            break;
        }
    }
    if end == 0 {
        return None;
    }
    rest[..end].parse().ok()
}

/// Innermost `{...}` objects (no nested braces), honouring strings.
fn innermost_objects(input: &str) -> Vec<String> {
    let bytes: Vec<char> = input.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] != '{' {
            i += 1;
            continue;
        }
        let mut depth = 0i32;
        let mut in_str = false;
        let mut esc = false;
        let mut nested = false;
        let mut j = i;
        while j < bytes.len() {
            let c = bytes[j];
            if in_str {
                if esc {
                    esc = false;
                } else if c == '\\' {
                    esc = true;
                } else if c == '"' {
                    in_str = false;
                }
            } else {
                match c {
                    '"' => in_str = true,
                    '{' => {
                        if depth >= 1 {
                            nested = true;
                        }
                        depth += 1;
                    }
                    '}' => {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    _ => {}
                }
            }
            j += 1;
        }
        if j >= bytes.len() {
            break;
        }
        if nested {
            i += 1; // descend into the wrapper
        } else {
            out.push(bytes[i..=j].iter().collect());
            i = j + 1;
        }
    }
    out
}

/// Parse `{"shipments":[{...}, ...]}` (also `{"remessas":[...]}` or a bare array).
/// Each item: id, origin, destination, km, kg, capacityKg, deadlineH, durationH, cost.
pub fn parse_shipments(input: &str) -> Result<Vec<Shipment>, String> {
    let mut out = Vec::new();
    for obj in innermost_objects(input) {
        let Some(id) = field_str(&obj, "id") else { continue };
        let num = |k: &str| field_num(&obj, k).ok_or_else(|| format!("missing {k} in {id}"));
        out.push(Shipment {
            origin: field_str(&obj, "origin").ok_or_else(|| format!("missing origin in {id}"))?,
            destination: field_str(&obj, "destination")
                .ok_or_else(|| format!("missing destination in {id}"))?,
            km: num("km")?,
            kg: num("kg")?,
            capacity_kg: num("capacityKg")?,
            deadline_h: num("deadlineH")?,
            duration_h: num("durationH")?,
            cost: num("cost")?,
            id,
        });
    }
    if out.is_empty() {
        return Err("no shipments found".into());
    }
    Ok(out)
}
