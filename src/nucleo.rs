//! Micromobility trip planning core (pure, testable).
use crate::json::{esc, Value};

#[derive(Debug, Clone)]
pub struct Row {
    pub label: String,
    pub value: f64,
    pub detail: String,
}
#[derive(Debug, Clone)]
pub struct Result {
    pub rows: Vec<Row>,
    pub total_km: f64,
    pub total_minutes: f64,
    pub total_cost: f64,
    pub battery_needed: f64,
    pub battery_remaining: f64,
    pub co2_saved_kg: f64,
    pub safety_score: i64,
    pub notes: Vec<String>,
}

fn r2(x: f64) -> f64 {
    (x * 100.0).round() / 100.0
}
pub fn speed_kmh(mode: &str) -> f64 {
    if mode == "bike" {
        14.0
    } else {
        18.0
    }
}

pub fn plan(data: &Value) -> std::result::Result<Result, String> {
    let segments = data.get("segments").map(|v| v.as_arr()).unwrap_or(&[]);
    if segments.is_empty() {
        return Err("at least one segment is required".into());
    }
    let battery = data
        .get("battery_percent")
        .map(|v| v.as_f64())
        .unwrap_or(100.0);
    let range_full = data
        .get("range_km_full")
        .map(|v| v.as_f64())
        .unwrap_or(45.0);
    if range_full <= 0.0 {
        return Err("range_km_full must be positive".into());
    }
    let helmet = data.get("helmet").map(|v| v.as_bool()).unwrap_or(false);
    let night = data.get("night").map(|v| v.as_bool()).unwrap_or(false);
    let rain = data.get("rain").map(|v| v.as_bool()).unwrap_or(false);
    let (mut total_km, mut total_minutes, mut total_cost) = (0.0, 0.0, 0.0);
    let mut rows = Vec::new();
    let mut long_segments = 0;
    for seg in segments {
        let label = seg
            .get("label")
            .map(|v| v.as_str())
            .unwrap_or("segment")
            .to_string();
        let km = seg.get("km").map(|v| v.as_f64()).unwrap_or(0.0);
        let mode = seg.get("mode").map(|v| v.as_str()).unwrap_or("scooter");
        let minutes = km / speed_kmh(mode) * 60.0;
        let cost = seg.get("unlock").map(|v| v.as_f64()).unwrap_or(0.0)
            + minutes * seg.get("per_minute").map(|v| v.as_f64()).unwrap_or(0.0);
        if km > 8.0 {
            long_segments += 1;
        }
        total_km += km;
        total_minutes += minutes;
        total_cost += cost;
        rows.push(Row {
            label,
            value: r2(minutes),
            detail: format!(
                "{km:.1} km by {mode} at {:.0} km/h · cost {:.2}",
                speed_kmh(mode),
                r2(cost)
            ),
        });
    }
    let battery_needed = total_km / range_full * 100.0;
    let mut score: i64 = 100;
    let mut notes = Vec::new();
    if !helmet {
        score -= 25;
        notes.push("No helmet: wear one — head injuries are the main micromobility risk.".into());
    }
    if night {
        score -= 15;
        notes.push(
            "Night riding: lights on, reflective clothing, slower in unlit stretches.".into(),
        );
    }
    if rain {
        score -= 20;
        notes.push(
            "Rain: wet surfaces double braking distance; avoid painted markings and metal covers."
                .into(),
        );
    }
    if long_segments > 0 {
        score -= 10 * long_segments;
        notes.push(format!(
            "{long_segments} segment(s) over 8 km: consider splitting with a pause."
        ));
    }
    if battery_needed > battery {
        notes.push(format!("Battery shortfall: trip needs {:.0}% but only {:.0}% available — charge or swap vehicle.", battery_needed, battery));
    }
    if notes.is_empty() {
        notes.push("Conditions look good; still check zones and local rules before riding.".into());
    }
    Ok(Result {
        rows,
        total_km: r2(total_km),
        total_minutes: r2(total_minutes),
        total_cost: r2(total_cost),
        battery_needed: r2(battery_needed),
        battery_remaining: r2(battery - battery_needed),
        co2_saved_kg: r2(total_km * (0.192 - 0.020)),
        safety_score: score.max(0),
        notes,
    })
}

pub fn demo_data() -> Value {
    crate::json::parse(DEMO_JSON).expect("demo json")
}
pub const DEMO_JSON: &str = r#"{"battery_percent": 82, "range_km_full": 45, "helmet": true, "night": false, "rain": true, "segments": [{"label": "Home to metro", "km": 2.4, "mode": "scooter", "per_minute": 0.75, "unlock": 3.0}, {"label": "Park crossing", "km": 3.8, "mode": "bike", "per_minute": 0.25, "unlock": 2.0}, {"label": "Riverside lane", "km": 6.5, "mode": "scooter", "per_minute": 0.75, "unlock": 3.0}, {"label": "Last blocks", "km": 1.2, "mode": "bike", "per_minute": 0.25, "unlock": 2.0}]}"#;
pub fn demo_result() -> Result {
    plan(&demo_data()).expect("demo plan")
}

impl Result {
    pub fn to_json(&self) -> String {
        let rows: Vec<String> = self
            .rows
            .iter()
            .map(|r| {
                format!(
                    "{{\"label\":\"{}\",\"value\":{},\"detail\":\"{}\"}}",
                    esc(&r.label),
                    r.value,
                    esc(&r.detail)
                )
            })
            .collect();
        let notes: Vec<String> = self
            .notes
            .iter()
            .map(|x| format!("\"{}\"", esc(x)))
            .collect();
        format!("{{\"rows\":[{}],\"summary\":{{\"total_km\":{},\"total_minutes\":{},\"total_cost\":{},\"battery_needed_percent\":{},\"battery_remaining_percent\":{},\"co2_saved_kg\":{},\"safety_score\":{}}},\"notes\":[{}]}}",
            rows.join(","), self.total_km, self.total_minutes, self.total_cost,
            self.battery_needed, self.battery_remaining, self.co2_saved_kg, self.safety_score, notes.join(","))
    }
}
