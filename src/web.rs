pub const PAGE: &str = r####"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1751 — Skateboarding Trick Log</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 500px at 85% -10%,#38bdf833,transparent),#04121f;color:#f0f9ff;min-height:100vh}
.wrap{max-width:1120px;margin:0 auto;padding:28px 18px 48px}
header{display:flex;flex-wrap:wrap;gap:16px;align-items:flex-start;justify-content:space-between}
h1{font-size:clamp(28px,5vw,46px);margin:4px 0}.sub{color:#93c5dd;max-width:640px;line-height:1.55}
.badge{color:#38bdf8;font-weight:800;letter-spacing:.18em}
.langs{display:flex;gap:6px;background:rgba(255,255,255,.06);padding:5px;border-radius:999px;backdrop-filter:blur(10px)}
.langs button{border:0;background:transparent;color:#f0f9ff;padding:8px 16px;border-radius:999px;cursor:pointer;font-weight:700}
.langs button.on{background:#38bdf8;color:#032636}
.card{background:#0a2236b8;border:1px solid #38bdf855;border-radius:24px;padding:22px;backdrop-filter:blur(14px);box-shadow:0 24px 60px rgba(0,0,0,.45)}
.grid{display:grid;gap:18px;margin-top:20px;grid-template-columns:1.25fr 1fr}@media(max-width:820px){.grid{grid-template-columns:1fr}}
.metrics{display:grid;grid-template-columns:repeat(auto-fit,minmax(130px,1fr));gap:12px;margin-top:16px}
.metric{background:rgba(255,255,255,.05);border-radius:18px;padding:16px}
.metric b{font-size:clamp(24px,4vw,36px);display:block;color:#38bdf8;overflow-wrap:anywhere}
.metric span,.fld span{color:#93c5dd;font-size:13px}
.fld{display:flex;flex-direction:column;gap:6px;flex:1 1 130px;min-width:0}
input{background:#04121f;border:1px solid #164e6b;color:#f0f9ff;border-radius:12px;padding:12px;font-size:16px;width:100%}
form{display:flex;flex-wrap:wrap;gap:12px;align-items:end}
button.go{background:#38bdf8;color:#032636;border:0;border-radius:999px;padding:13px 26px;font-weight:800;cursor:pointer}
table{width:100%;border-collapse:collapse}td{padding:9px 6px;border-bottom:1px solid rgba(255,255,255,.08);overflow-wrap:anywhere}
td:last-child{text-align:right;font-weight:700;color:#38bdf8}
.chips{display:flex;flex-wrap:wrap;gap:10px}
.chip{background:#38bdf81f;border:1px solid #38bdf866;border-radius:999px;padding:9px 15px;font-weight:600}
.chip small{color:#93c5dd;font-weight:500}
footer{color:#93c5dd;margin-top:22px;font-size:13px}
svg{width:100%;height:auto;display:block}
</style></head><body><div class="wrap">
<header><div><div class="badge">ARA 1751</div><h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p></div>
<nav class="langs" aria-label="Language">
<button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<div class="grid"><section class="card"><h2 data-i18n="hero"></h2><div id="hero"></div><div class="metrics" id="metrics"></div></section><section class="card"><h2 data-i18n="calculate"></h2><form id="form"><label class="fld"><span data-i18n="in_sessions"></span><input id="f_sessions" type="number" step="any" value="3"></label><label class="fld"><span data-i18n="in_attempts"></span><input id="f_attempts" type="number" step="any" value="40"></label><label class="fld"><span data-i18n="in_land_rate"></span><input id="f_land_rate" type="number" step="any" value="55"></label><label class="fld"><span data-i18n="in_difficulty"></span><input id="f_difficulty" type="number" step="any" value="3"></label><label class="fld"><span data-i18n="in_streak"></span><input id="f_streak" type="number" step="any" value="6"></label><button class="go" type="submit" data-i18n="calculate"></button></form><h3 data-i18n="result"></h3><div id="rows"></div><p class="sub" data-i18n="note"></p></section></div><section class="card" style="margin-top:18px"><h2 data-i18n="items"></h2><div class="chips" id="chips"></div></section>
<footer>ARA 1751 · 127.0.0.1:17510 · EN / PT / ES</footer></div>
<script>
const I18N = {"en": {"title": "Skateboarding Trick Log", "subtitle": "Attempts, landings and progression on the halfpipe arc — local and private.", "hero": "Halfpipe arc — land rate by trick", "calculate": "Log session", "result": "Progression summary", "items": "Trick ladder", "note": "Land rates per trick are a planning estimate from your overall rate and each trick tier. Wear a helmet and pads; progress on terrain you can already control.", "in_sessions": "Sessions / week", "in_attempts": "Attempts / session", "in_land_rate": "Land rate %", "in_difficulty": "Current tier (1–5)", "in_streak": "Best clean streak", "m_score": "Progression score", "m_landed": "Landed / week", "m_land_rate": "Land rate", "m_weekly": "Attempts / week", "r_weekly_attempts": "Weekly attempts", "r_landed_week": "Landed per week", "r_streak": "Best clean streak", "r_focus": "Next focus trick", "r_recommendation": "Recommendation", "rec_advanced": "Advanced — film lines and add switch variations", "rec_progressing": "Progressing — drill the focus trick in short sets", "rec_foundations": "Foundations — rebuild consistency on easier tiers", "it_ollie": "Ollie", "it_shove_it": "Pop shove-it", "it_kickflip": "Kickflip", "it_heelflip": "Heelflip", "it_fs_180": "Frontside 180", "it_tre_flip": "Tre flip"}, "pt": {"title": "Registro de Manobras de Skate", "subtitle": "Tentativas, acertos e progressão no arco do halfpipe — local e privado.", "hero": "Arco do halfpipe — acerto por manobra", "calculate": "Registrar sessão", "result": "Resumo da progressão", "items": "Escada de manobras", "note": "Os acertos por manobra são uma estimativa de planejamento a partir da sua taxa geral e do nível de cada manobra. Use capacete e proteções; progrida em terreno que você já controla.", "in_sessions": "Sessões / semana", "in_attempts": "Tentativas / sessão", "in_land_rate": "Taxa de acerto %", "in_difficulty": "Nível atual (1–5)", "in_streak": "Melhor sequência limpa", "m_score": "Índice de progressão", "m_landed": "Acertos / semana", "m_land_rate": "Taxa de acerto", "m_weekly": "Tentativas / semana", "r_weekly_attempts": "Tentativas semanais", "r_landed_week": "Acertos por semana", "r_streak": "Melhor sequência limpa", "r_focus": "Próxima manobra foco", "r_recommendation": "Recomendação", "rec_advanced": "Avançado — filme linhas e some variações switch", "rec_progressing": "Progredindo — treine a manobra foco em séries curtas", "rec_foundations": "Base — reconstrua a consistência em níveis mais fáceis", "it_ollie": "Ollie", "it_shove_it": "Pop shove-it", "it_kickflip": "Kickflip", "it_heelflip": "Heelflip", "it_fs_180": "Frontside 180", "it_tre_flip": "Tre flip"}, "es": {"title": "Registro de Trucos de Skate", "subtitle": "Intentos, aterrizajes y progresión en el arco del halfpipe — local y privado.", "hero": "Arco del halfpipe — acierto por truco", "calculate": "Registrar sesión", "result": "Resumen de progresión", "items": "Escalera de trucos", "note": "Los aciertos por truco son una estimación de planificación desde tu tasa general y el nivel de cada truco. Usa casco y protecciones; progresa en terreno que ya controlas.", "in_sessions": "Sesiones / semana", "in_attempts": "Intentos / sesión", "in_land_rate": "Tasa de acierto %", "in_difficulty": "Nivel actual (1–5)", "in_streak": "Mejor racha limpia", "m_score": "Índice de progresión", "m_landed": "Aterrizajes / semana", "m_land_rate": "Tasa de acierto", "m_weekly": "Intentos / semana", "r_weekly_attempts": "Intentos semanales", "r_landed_week": "Aterrizajes por semana", "r_streak": "Mejor racha limpia", "r_focus": "Próximo truco foco", "r_recommendation": "Recomendación", "rec_advanced": "Avanzado — filma líneas y suma variaciones switch", "rec_progressing": "Progresando — entrena el truco foco en series cortas", "rec_foundations": "Base — reconstruye la consistencia en niveles más fáciles", "it_ollie": "Ollie", "it_shove_it": "Pop shove-it", "it_kickflip": "Kickflip", "it_heelflip": "Heelflip", "it_fs_180": "Frontside 180", "it_tre_flip": "Tre flip"}};
const FIELDS = ["sessions", "attempts", "land_rate", "difficulty", "streak"];
let lang = localStorage.getItem("ara1751-lang") || "en";
let last = null;
function t(k){ return (I18N[lang] && I18N[lang][k]) || I18N.en[k] || k; }
function applyLang(){
  document.documentElement.lang = lang === "pt" ? "pt-BR" : lang;
  document.querySelectorAll("[data-i18n]").forEach(el => el.textContent = t(el.dataset.i18n));
  document.querySelectorAll(".langs button").forEach(b => b.classList.toggle("on", b.dataset.lang === lang));
  if (last) render(last);
}
document.querySelectorAll(".langs button").forEach(b => b.onclick = () => {
  lang = b.dataset.lang; localStorage.setItem("ara1751-lang", lang); applyLang();
});
function hero(d){const v=d.hero.values;let s='<svg viewBox="0 0 700 360"><path d="M60 60 Q350 430 640 60" fill="none" stroke="#38bdf8" stroke-width="14" stroke-linecap="round" opacity=".9"/><path d="M60 60 Q350 430 640 60" fill="none" stroke="#f0f9ff" stroke-width="3" stroke-dasharray="4 10" opacity=".5"/>';
 v.forEach((x,i)=>{const t=i/(v.length-1),px=60+580*t,py=60+2*(1-t)*t*370*0+ (Math.pow(1-t,2)*60+2*(1-t)*t*430+t*t*60)-46;
  s+='<circle cx="'+px+'" cy="'+py+'" r="'+(14+x/4)+'" fill="#38bdf8" opacity="'+(0.35+x/160)+'"/><text x="'+px+'" y="'+(py+5)+'" fill="#f0f9ff" font-size="15" font-weight="800" text-anchor="middle">'+Math.round(x)+'%</text><text x="'+px+'" y="'+(py-34)+'" fill="#93c5dd" font-size="12" text-anchor="middle">'+t("it_"+d.items[i].k)+'</text>';});
 return s+'<text x="350" y="345" fill="#93c5dd" font-size="14" text-anchor="middle">'+t("m_land_rate")+'</text></svg>';}
function render(d){
  last = d;
  document.getElementById("hero").innerHTML = hero(d);
  document.getElementById("metrics").innerHTML = d.metrics.map(m =>
    `<div class="metric"><b>${m.v}</b><span>${t("m_"+m.k)}</span></div>`).join("");
  document.getElementById("rows").innerHTML = "<table>" + d.rows.map(r =>
    `<tr><td>${t("r_"+r.k)}</td><td>${String(r.v).startsWith("@")?t(String(r.v).slice(1)):r.v}</td></tr>`).join("") + "</table>";
  document.getElementById("chips").innerHTML = d.items.map((s,i) =>
    `<span class="chip">${i+1}. ${t("it_"+s.k)} <small>· ${s.detail}</small></span>`).join("");
}
async function load(){ const r = await fetch("/api/demo"); render(await r.json()); }
document.getElementById("form").onsubmit = async e => {
  e.preventDefault();
  const body = {}; FIELDS.forEach(f => body[f] = parseFloat(document.getElementById("f_"+f).value));
  const r = await fetch("/api/log", {method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(body)});
  render(await r.json());
};
applyLang(); load();
</script></body></html>
"####;

use crate::nucleo::{build, demo_json, parse_input, report_json};
use std::io::{Read, Write};
use std::net::TcpListener;

pub fn health_json() -> String { "{\"ok\":true,\"agente\":\"ara1751\",\"porta\":17510}".to_string() }

pub fn handle(method: &str, path: &str, body: &str) -> (u16, &'static str, String) {
    match (method, path) {
        ("GET", "/") => (200, "text/html; charset=utf-8", PAGE.to_string()),
        ("GET", "/api/health") => (200, "application/json", health_json()),
        ("GET", "/api/demo") => (200, "application/json", demo_json()),
        ("POST", "/api/log") => (200, "application/json", report_json(&build(parse_input(body)))),
        _ => (404, "application/json", "{\"error\":\"not found\"}".to_string()),
    }
}

pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:17510")?;
    println!("ARA 1751 Skateboarding Trick Log at http://127.0.0.1:17510");
    for stream in listener.incoming() {
        if let Ok(mut s) = stream {
            std::thread::spawn(move || {
                let mut buf = [0u8; 16384];
                let got = s.read(&mut buf).unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..got]).to_string();
                let mut parts = req.split_whitespace();
                let method = parts.next().unwrap_or("GET").to_string();
                let path = parts.next().unwrap_or("/").split('?').next().unwrap_or("/").to_string();
                let body = req.split("\r\n\r\n").nth(1).unwrap_or("").to_string();
                let (code, ctype, payload) = handle(&method, &path, &body);
                let resp = format!("HTTP/1.1 {} OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    code, ctype, payload.len(), payload);
                let _ = s.write_all(resp.as_bytes());
            });
        }
    }
    Ok(())
}
