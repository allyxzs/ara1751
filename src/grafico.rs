use crate::nucleo::{build, demo_input};
/// Deterministic halfpipe-arc chart of the demo trick ladder.
pub fn grafico_svg() -> String {
    let r = build(demo_input());
    let mut s = String::from("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 760 450\"><rect width=\"760\" height=\"450\" rx=\"24\" fill=\"#04121f\"/><text x=\"36\" y=\"52\" font-family=\"sans-serif\" font-size=\"26\" font-weight=\"700\" fill=\"#f0f9ff\">ARA 1751 — Halfpipe arc</text>");
    s += &format!("<text x=\"36\" y=\"84\" font-family=\"sans-serif\" font-size=\"16\" fill=\"#93c5dd\">estimated land rate by trick · score {:.0}/100 · {:.0} landed/week</text>", r.score, r.landed);
    s += "<path d=\"M70 120 Q380 520 690 120\" fill=\"none\" stroke=\"#38bdf8\" stroke-width=\"14\" stroke-linecap=\"round\" opacity=\"0.9\"/>";
    for (i, t) in r.tricks.iter().enumerate() {
        let u = i as f64 / (r.tricks.len() - 1) as f64;
        let x = (1.0 - u) * (1.0 - u) * 70.0 + 2.0 * (1.0 - u) * u * 380.0 + u * u * 690.0;
        let y = (1.0 - u) * (1.0 - u) * 120.0 + 2.0 * (1.0 - u) * u * 520.0 + u * u * 120.0 - 44.0;
        s += &format!("<circle cx=\"{:.0}\" cy=\"{:.0}\" r=\"{:.0}\" fill=\"#38bdf8\" opacity=\"{:.2}\"/><text x=\"{:.0}\" y=\"{:.0}\" font-family=\"sans-serif\" font-size=\"15\" font-weight=\"800\" fill=\"#f0f9ff\" text-anchor=\"middle\">{:.0}%</text><text x=\"{:.0}\" y=\"{:.0}\" font-family=\"sans-serif\" font-size=\"12\" fill=\"#93c5dd\" text-anchor=\"middle\">{}</text>",
            x, y, 16.0 + t.est_rate / 4.0, 0.35 + t.est_rate / 160.0, x, y + 5.0, t.est_rate, x, y - 40.0, t.k);
    }
    s += "</svg>\n";
    s
}
