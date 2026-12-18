//! Skateboarding trick log core: weekly attempts/landings, progression
//! score and a trick ladder with estimated land rate per tier.
//! Deterministic, stdlib only.
#[derive(Clone, Copy, Debug)]
pub struct Input { pub sessions: f64, pub attempts: f64, pub land_rate: f64, pub difficulty: f64, pub streak: f64 }
#[derive(Clone, Debug)]
pub struct Trick { pub k: &'static str, pub tier: u32, pub est_rate: f64 }
#[derive(Clone, Debug)]
pub struct Report {
    pub weekly: f64, pub landed: f64, pub land_rate: f64, pub score: f64,
    pub streak: f64, pub focus: &'static str, pub recommendation: &'static str,
    pub tricks: Vec<Trick>,
}
const LADDER: [(&str, u32); 6] = [
    ("ollie", 1), ("shove_it", 2), ("kickflip", 3),
    ("heelflip", 3), ("fs_180", 4), ("tre_flip", 5),
];
pub fn build(inp: Input) -> Report {
    let sessions = inp.sessions.clamp(0.0, 14.0);
    let attempts = inp.attempts.clamp(0.0, 500.0);
    let land_rate = inp.land_rate.clamp(0.0, 100.0);
    let difficulty = inp.difficulty.clamp(1.0, 5.0);
    let streak = inp.streak.clamp(0.0, 999.0);
    let weekly = sessions * attempts;
    let landed = (weekly * land_rate / 100.0).round();
    let score = (land_rate * 0.6 + difficulty * 8.0 + streak.min(10.0) * 1.6).clamp(0.0, 100.0);
    let tricks: Vec<Trick> = LADDER.iter().map(|(k, tier)| Trick {
        k, tier: *tier,
        est_rate: (land_rate - (*tier as f64 - difficulty) * 14.0).clamp(3.0, 97.0),
    }).collect();
    let focus = tricks.iter()
        .find(|t| t.tier as f64 >= difficulty && t.est_rate < 70.0)
        .map(|t| t.k).unwrap_or("tre_flip");
    let recommendation = if score >= 75.0 { "advanced" } else if score >= 50.0 { "progressing" } else { "foundations" };
    Report { weekly, landed, land_rate, score, streak, focus, recommendation, tricks }
}
pub fn demo_input() -> Input { Input { sessions: 3.0, attempts: 40.0, land_rate: 55.0, difficulty: 3.0, streak: 6.0 } }
fn num_after(text: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = text.find(&pat)? + pat.len();
    let rest = &text[i..];
    let colon = rest.find(':')?;
    let s = rest[colon + 1..].trim_start();
    let end = s.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-')).unwrap_or(s.len());
    s[..end].parse::<f64>().ok()
}
pub fn parse_input(text: &str) -> Input {
    let d = demo_input();
    Input {
        sessions: num_after(text, "sessions").unwrap_or(d.sessions),
        attempts: num_after(text, "attempts").unwrap_or(d.attempts),
        land_rate: num_after(text, "land_rate").unwrap_or(d.land_rate),
        difficulty: num_after(text, "difficulty").unwrap_or(d.difficulty),
        streak: num_after(text, "streak").unwrap_or(d.streak),
    }
}
pub fn report_json(r: &Report) -> String {
    let items: Vec<String> = r.tricks.iter()
        .map(|t| format!("{{\"k\":\"{}\",\"detail\":\"T{} · {:.0}%\"}}", t.k, t.tier, t.est_rate)).collect();
    let values: Vec<String> = r.tricks.iter().map(|t| format!("{:.1}", t.est_rate)).collect();
    format!(
        "{{\"metrics\":[{{\"k\":\"score\",\"v\":\"{:.0}\"}},{{\"k\":\"landed\",\"v\":\"{:.0}\"}},{{\"k\":\"land_rate\",\"v\":\"{:.0}%\"}},{{\"k\":\"weekly\",\"v\":\"{:.0}\"}}],\"rows\":[{{\"k\":\"weekly_attempts\",\"v\":\"{:.0}\"}},{{\"k\":\"landed_week\",\"v\":\"{:.0}\"}},{{\"k\":\"streak\",\"v\":\"{:.0}\"}},{{\"k\":\"focus\",\"v\":\"@it_{}\"}},{{\"k\":\"recommendation\",\"v\":\"@rec_{}\"}}],\"hero\":{{\"values\":[{}]}},\"items\":[{}]}}",
        r.score, r.landed, r.land_rate, r.weekly,
        r.weekly, r.landed, r.streak, r.focus, r.recommendation,
        values.join(","), items.join(","))
}
pub fn demo_json() -> String { report_json(&build(demo_input())) }
pub fn print_report(r: &Report) {
    for t in &r.tricks { println!("{:<10} tier {}  est. land rate {:.0}%", t.k, t.tier, t.est_rate); }
    println!("{:.0} attempts/week | {:.0} landed/week | land rate {:.0}% | streak {:.0}",
        r.weekly, r.landed, r.land_rate, r.streak);
    println!("progression score {:.0}/100 | focus: {} | recommendation: {}", r.score, r.focus, r.recommendation);
}
