
use ara1751::grafico::grafico_svg;
use ara1751::nucleo::{build, demo_input, parse_input, Input};
use ara1751::web::{handle, health_json, PAGE};
use std::collections::BTreeSet;

#[test] fn demo_progression_math() {
    let r = build(demo_input());
    assert_eq!(r.weekly, 120.0);
    assert_eq!(r.landed, 66.0);
    assert!((r.score - 66.6).abs() < 1e-9);
    assert_eq!(r.recommendation, "progressing");
    assert_eq!(r.focus, "kickflip");
    assert_eq!(r.tricks.len(), 6);
    assert!((r.tricks[0].est_rate - 83.0).abs() < 1e-9);
    assert!((r.tricks[5].est_rate - 27.0).abs() < 1e-9);
}
#[test] fn tiers_and_clamps() {
    let adv = build(Input { sessions: 5.0, attempts: 60.0, land_rate: 85.0, difficulty: 5.0, streak: 12.0 });
    assert_eq!(adv.recommendation, "advanced");
    let base = build(Input { sessions: 1.0, attempts: 10.0, land_rate: 20.0, difficulty: 1.0, streak: 0.0 });
    assert_eq!(base.recommendation, "foundations");
    let clamped = build(Input { sessions: 99.0, attempts: 9999.0, land_rate: 250.0, difficulty: 9.0, streak: -3.0 });
    assert_eq!(clamped.land_rate, 100.0);
    assert!(clamped.score <= 100.0);
}
#[test] fn parse_example_shape() {
    let inp = parse_input("{\"sessions\":2,\"attempts\":30,\"land_rate\":40,\"difficulty\":2,\"streak\":3}");
    assert_eq!(build(inp).weekly, 60.0);
    assert_eq!(build(inp).landed, 24.0);
}

#[test] fn health_and_routes() {
    assert_eq!(health_json(), "{\"ok\":true,\"agente\":\"ara1751\",\"porta\":17510}");
    let (code, _, body) = handle("GET", "/api/demo", "");
    assert_eq!(code, 200); assert!(body.contains("\"items\""));
    let (code, _, _) = handle("POST", "/api/log", "{\"sessions\": 3, \"attempts\": 40, \"land_rate\": 55, \"difficulty\": 3, \"streak\": 6}");
    assert_eq!(code, 200);
    assert_eq!(handle("GET", "/nope", "").0, 404);
}
#[test] fn grafico_deterministic() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("#38bdf8"));
}
fn i18n_keys(lang: &str) -> BTreeSet<String> {
    let start = PAGE.find("const I18N = ").unwrap();
    let seg = &PAGE[start..];
    let lstart = seg.find(&format!("\"{}\":", lang)).unwrap();
    let rest = &seg[lstart..];
    let end = [rest.find("},"), rest.find("};")].into_iter().flatten().min().unwrap_or(rest.len());
    let toks: Vec<&str> = rest[..end].split('"').collect();
    let mut keys = BTreeSet::new();
    for w in toks.windows(2) { if w[1].starts_with(':') { keys.insert(w[0].to_string()); } }
    keys.remove(lang);
    keys
}
#[test] fn trilingual_ui_and_readmes() {
    let (en, pt, es) = (i18n_keys("en"), i18n_keys("pt"), i18n_keys("es"));
    assert!(en.len() >= 30, "keys: {:?}", en);
    assert_eq!(en, pt); assert_eq!(en, es);
    for needle in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"", "localStorage"] {
        assert!(PAGE.contains(needle), "missing {}", needle);
    }
    let root = env!("CARGO_MANIFEST_DIR");
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(format!("{}/{}", root, f)).unwrap();
        assert!(txt.contains("README.pt-BR.md") && txt.contains("README.es.md"), "{}", f);
    }
}
