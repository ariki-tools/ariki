//! Line 1: what the session costs.

use super::{CYAN, DIM, RESET, join, paint};
use serde_json::Value;

fn rate_limits(d: &Value) -> Vec<String> {
    [("five_hour", "5h"), ("seven_day", "7d")]
        .iter()
        .filter_map(|(key, label)| {
            d["rate_limits"][key]["used_percentage"]
                .as_f64()
                .map(|u| paint(u, 70.0, 90.0, &format!("{label} {u:.0}%")))
        })
        .collect()
}

fn model_name(d: &Value) -> String {
    let mut model = format!(
        "{CYAN}{}{RESET}",
        d["model"]["display_name"].as_str().unwrap_or("?")
    );
    if let Some(effort) = d["effort"]["level"].as_str() {
        model.push_str(&format!("{DIM}/{effort}{RESET}"));
    }
    model
}

fn cache_usage(hit: f64) -> String {
    let pct = if hit <= 1.0 { hit * 100.0 } else { hit };
    paint(100.0 - pct, 30.0, 60.0, &format!("cache {pct:.0}%"))
}

pub(super) fn line(d: &Value) -> String {
    let mut parts = vec![model_name(d)];
    if let Some(ctx) = d["context_window"]["used_percentage"].as_f64() {
        parts.push(paint(ctx, 60.0, 80.0, &format!("ctx {ctx:.0}%")));
    }
    if let Some(cost) = d["cost"]["total_cost_usd"].as_f64() {
        parts.push(format!("${cost:.2}"));
    }
    if let Some(hit) = d["prompt_cache"]["hit_ratio"].as_f64() {
        parts.push(cache_usage(hit));
    }
    parts.extend(rate_limits(d));
    join(&parts)
}
