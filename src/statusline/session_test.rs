use super::RED;
use super::*;
use serde_json::json;

#[test]
fn session_line_shows_what_costs() {
    let d = json!({"model": {"display_name": "Opus"}, "context_window": {"used_percentage": 42},
                   "cost": {"total_cost_usd": 1.5}, "prompt_cache": {"hit_ratio": 0.9},
                   "rate_limits": {"five_hour": {"used_percentage": 95}}});
    let line = session::line(&d);
    for part in ["Opus", "ctx 42%", "$1.50", "cache 90%", "5h 95%"] {
        assert!(line.contains(part), "{part} in {line}");
    }
    assert!(line.contains(&format!("{RED}5h 95%")));
}
