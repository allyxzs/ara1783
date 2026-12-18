use crate::nucleo::{demo, parse_and_compute};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
pub const PORT: u16 = 17830;
pub const PAGE: &str = r####"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1783 — Women in Sport Atlas</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 50% -10%,#f472b633,transparent),#1a0a12;color:#fdf2f8;min-height:100vh}
.wrap{max-width:1120px;margin:0 auto;padding:28px 18px 48px}
header{display:flex;flex-wrap:wrap;gap:16px;align-items:flex-start;justify-content:space-between}
h1{font-size:clamp(28px,5vw,46px);margin:4px 0}.sub{color:#d8a7bf;max-width:640px}
.badge{color:#f472b6;font-weight:800;letter-spacing:.18em}
.langs{display:flex;gap:6px;background:rgba(255,255,255,.06);padding:5px;border-radius:999px;backdrop-filter:blur(10px)}
.langs button{border:0;background:transparent;color:#fdf2f8;padding:8px 16px;border-radius:999px;cursor:pointer;font-weight:700}
.langs button.on{background:#f472b6;color:#500724}
.card{background:#2e1220d9;border:1px solid #f472b655;border-radius:28px;padding:22px;backdrop-filter:blur(14px);box-shadow:0 24px 60px rgba(0,0,0,.45)}
.grid{display:grid;gap:18px;margin-top:20px;grid-template-columns:1fr 1fr}@media(max-width:820px){.grid{grid-template-columns:1fr}}
.metrics{display:grid;grid-template-columns:repeat(auto-fit,minmax(130px,1fr));gap:12px;margin-top:14px}
.metric{background:rgba(255,255,255,.05);border-radius:18px;padding:16px;min-width:0}
.metric b{font-size:clamp(20px,4vw,34px);display:block;color:#f472b6;overflow-wrap:anywhere}
.metric span,.fld span{color:#d8a7bf;font-size:13px}
.fld{display:flex;flex-direction:column;gap:6px;flex:1 1 140px;min-width:0}
input,select{background:#1a0a12;border:1px solid #f472b666;color:#fdf2f8;border-radius:12px;padding:12px;font-size:16px;width:100%}
form{display:flex;flex-wrap:wrap;gap:12px;align-items:end}
button.go{background:#f472b6;color:#500724;border:0;border-radius:999px;padding:13px 24px;font-weight:800;cursor:pointer}
button.ghost{background:transparent;color:#f472b6;border:1px solid #f472b6;border-radius:999px;padding:12px 20px;font-weight:700;cursor:pointer}
.bar{margin:10px 0}.bar .lab{display:flex;justify-content:space-between;gap:10px;flex-wrap:wrap;font-size:14px;color:#d8a7bf}
.track{height:14px;background:rgba(255,255,255,.07);border-radius:999px;overflow:hidden;margin-top:4px}
.fill{height:100%;background:linear-gradient(90deg,#f472b6,#f472b699);border-radius:999px;transition:width .5s}
.items{display:grid;grid-template-columns:repeat(auto-fit,minmax(220px,1fr));gap:12px;margin-top:14px}
.item{background:rgba(255,255,255,.05);border:1px solid rgba(255,255,255,.08);border-radius:16px;padding:14px;min-width:0}
.item b{display:block;overflow-wrap:anywhere}.item p{color:#d8a7bf;font-size:13px;margin:6px 0}
.tag{display:inline-block;background:#f472b62b;color:#f472b6;border-radius:999px;padding:3px 10px;font-size:12px;font-weight:700}
.notes{color:#d8a7bf;line-height:1.55;padding-left:20px}
footer{color:#d8a7bf;margin-top:22px;font-size:13px}
svg{width:100%;height:auto;display:block}
</style></head><body><div class="wrap">
<header><div><div class="badge">ARA 1783</div><h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p></div>
<nav class="langs" aria-label="Language">
<button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<section class="card" style="margin-top:20px"><h2 data-i18n="hero"></h2><svg viewBox="0 0 700 180" role="img"><polygon points="124,8 146,8 158,66 136,66" fill="#f472b6" opacity=".65"/><polygon points="154,8 176,8 164,66 142,66" fill="#f9a8d4" opacity=".8"/><circle cx="150" cy="112" r="42" fill="none" stroke="#f472b6" stroke-width="10"/><text x="150" y="122" text-anchor="middle" font-size="26" font-weight="800" fill="#fdf2f8">1</text><polygon points="324,8 346,8 358,66 336,66" fill="#f472b6" opacity=".65"/><polygon points="354,8 376,8 364,66 342,66" fill="#f9a8d4" opacity=".8"/><circle cx="350" cy="112" r="42" fill="none" stroke="#f472b6" stroke-width="10"/><text x="350" y="122" text-anchor="middle" font-size="26" font-weight="800" fill="#fdf2f8">2</text><polygon points="524,8 546,8 558,66 536,66" fill="#f472b6" opacity=".65"/><polygon points="554,8 576,8 564,66 542,66" fill="#f9a8d4" opacity=".8"/><circle cx="550" cy="112" r="42" fill="none" stroke="#f472b6" stroke-width="10"/><text x="550" y="122" text-anchor="middle" font-size="26" font-weight="800" fill="#fdf2f8">3</text></svg>
<div class="metrics" id="metrics"></div></section>
<div class="grid">
<section class="card"><h2 data-i18n="run"></h2><form id="form"></form>
<p><button class="ghost" id="demoBtn" data-i18n="demo"></button></p><p class="sub" id="err"></p></section>
<section class="card"><h2 data-i18n="result"></h2><div id="bars"></div><div class="items" id="items"></div>
<h3 data-i18n="notes"></h3><ul class="notes" id="notes"></ul></section>
</div>
<footer data-i18n="footer"></footer></div>
<script>
const I18N = {"en": {"title": "Women in Sport Atlas", "hero": "Portrait medal cards", "run": "Build timeline", "f_from": "From year", "f_to": "To year", "f_sport": "Sport", "opt_sport_all": "All sports", "opt_sport_athletics": "Athletics", "opt_sport_marathon": "Marathon", "opt_sport_tennis": "Tennis", "opt_sport_gymnastics": "Gymnastics", "opt_sport_swimming": "Swimming", "opt_sport_boxing": "Boxing", "opt_sport_football": "Football", "m_milestones": "Milestones", "m_span": "Span (years)", "m_sports": "Sports", "m_impact": "Avg impact (editorial)", "b_decade": "Milestones by decade", "note_curated": "Curated selection — impact scores are editorial, for sorting only.", "note_empty": "No milestones in that range — widen the years or pick all sports.", "demo": "Load demo", "result": "Result", "notes": "Notes", "error": "Check the inputs and try again.", "subtitle": "Portrait medal cards for the women who moved the start line.", "footer": "ARA 1783 · runs only on 127.0.0.1:17830 · no data leaves this machine"}, "pt": {"title": "Atlas das Mulheres no Esporte", "hero": "Cartões-medalha", "run": "Montar linha do tempo", "f_from": "Ano inicial", "f_to": "Ano final", "f_sport": "Modalidade", "opt_sport_all": "Todas as modalidades", "opt_sport_athletics": "Atletismo", "opt_sport_marathon": "Maratona", "opt_sport_tennis": "Tênis", "opt_sport_gymnastics": "Ginástica", "opt_sport_swimming": "Natação", "opt_sport_boxing": "Boxe", "opt_sport_football": "Futebol", "m_milestones": "Marcos", "m_span": "Período (anos)", "m_sports": "Modalidades", "m_impact": "Impacto médio (editorial)", "b_decade": "Marcos por década", "note_curated": "Seleção curada — pontuações de impacto são editoriais, só para ordenar.", "note_empty": "Nenhum marco nesse período — amplie os anos ou escolha todas as modalidades.", "demo": "Carregar demo", "result": "Resultado", "notes": "Observações", "error": "Confira os dados e tente de novo.", "subtitle": "Cartões-medalha das mulheres que moveram a linha de largada.", "footer": "ARA 1783 · roda só em 127.0.0.1:17830 · nenhum dado sai desta máquina"}, "es": {"title": "Atlas de las Mujeres en el Deporte", "hero": "Tarjetas-medalla", "run": "Armar línea de tiempo", "f_from": "Año inicial", "f_to": "Año final", "f_sport": "Deporte", "opt_sport_all": "Todos los deportes", "opt_sport_athletics": "Atletismo", "opt_sport_marathon": "Maratón", "opt_sport_tennis": "Tenis", "opt_sport_gymnastics": "Gimnasia", "opt_sport_swimming": "Natación", "opt_sport_boxing": "Boxeo", "opt_sport_football": "Fútbol", "m_milestones": "Hitos", "m_span": "Periodo (años)", "m_sports": "Deportes", "m_impact": "Impacto medio (editorial)", "b_decade": "Hitos por década", "note_curated": "Selección curada: las puntuaciones de impacto son editoriales, solo para ordenar.", "note_empty": "Ningún hito en ese periodo: amplía los años o elige todos los deportes.", "demo": "Cargar demo", "result": "Resultado", "notes": "Notas", "error": "Revisa los datos e inténtalo de nuevo.", "subtitle": "Tarjetas-medalla de las mujeres que movieron la línea de salida.", "footer": "ARA 1783 · corre solo en 127.0.0.1:17830 · ningún dato sale de esta máquina"}};
const FIELDS = [{"id": "from", "type": "number", "def": 1960}, {"id": "to", "type": "number", "def": 2026}, {"id": "sport", "type": "select", "def": "all", "options": ["all", "athletics", "marathon", "tennis", "gymnastics", "swimming", "boxing", "football"], "numeric": false}];
const ENDPOINT = "/api/atlas";
let lang = localStorage.getItem("ara1783-lang") || "en";
if (!I18N[lang]) lang = "en";
let last = null;
function t(k){ return (I18N[lang] && I18N[lang][k]) || I18N.en[k] || k; }
function esc(s){ return String(s).replace(/[&<>"']/g, c => ({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;","'":"&#39;"}[c])); }
function buildForm(){
  document.getElementById("form").innerHTML = FIELDS.map(f => {
    let control;
    if (f.type === "select") {
      control = `<select id="f_${f.id}">` + f.options.map(o =>
        `<option value="${esc(o)}"${String(o)===String(f.def)?" selected":""}>${esc(t("opt_"+f.id+"_"+o))}</option>`).join("") + "</select>";
    } else {
      control = `<input id="f_${f.id}" type="${f.type}" ${f.type==="number"?'step="any"':""} value="${esc(f.def)}">`;
    }
    return `<label class="fld"><span>${esc(t("f_"+f.id))}</span>${control}</label>`;
  }).join("") + `<button class="go" type="submit">${esc(t("run"))}</button>`;
}
function applyLang(){
  document.documentElement.lang = lang === "pt" ? "pt-BR" : lang;
  document.querySelectorAll("[data-i18n]").forEach(el => el.textContent = t(el.dataset.i18n));
  document.querySelectorAll(".langs button").forEach(b => b.classList.toggle("on", b.dataset.lang === lang));
  buildForm();
  if (last) render(last);
}
document.querySelectorAll(".langs button").forEach(b => b.onclick = () => {
  lang = b.dataset.lang; localStorage.setItem("ara1783-lang", lang); applyLang();
});
function render(d){
  last = d;
  document.getElementById("metrics").innerHTML = d.stats.map(m =>
    `<div class="metric"><b>${esc(m.v)}</b><span>${esc(t("m_"+m.k))}</span></div>`).join("");
  document.getElementById("bars").innerHTML = d.bars.map(b =>
    `<div class="bar"><div class="lab"><span>${esc(b.v.includes("·") ? b.v : t("b_"+b.k)+" · "+b.v)}</span><span>${b.pct}%</span></div>
     <div class="track"><div class="fill" style="width:${Math.max(0,Math.min(100,b.pct))}%"></div></div></div>`).join("");
  document.getElementById("items").innerHTML = d.items.map(i =>
    `<div class="item"><b>${esc(i.title)}</b><p>${esc(i.sub)}</p><span class="tag">${esc(i.tag)}</span></div>`).join("");
  document.getElementById("notes").innerHTML = d.notes.map(n => `<li>${esc(t("note_"+n))}</li>`).join("");
}
async function loadDemo(){ const r = await fetch("/api/demo"); render(await r.json()); }
document.getElementById("demoBtn").onclick = loadDemo;
document.getElementById("form").onsubmit = async e => {
  e.preventDefault();
  const body = {};
  for (const f of FIELDS) {
    const el = document.getElementById("f_"+f.id);
    body[f.id] = f.type === "number" ? parseFloat(el.value) : (f.numeric ? parseInt(el.value) : el.value);
  }
  const r = await fetch(ENDPOINT, {method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(body)});
  const d = await r.json();
  if (!r.ok) { document.getElementById("err").textContent = t("error") + " (" + (d.error||r.status) + ")"; return; }
  document.getElementById("err").textContent = "";
  render(d);
};
applyLang(); loadDemo();
</script></body></html>
"####;
fn respond(stream: &mut TcpStream, code: u16, ctype: &str, body: &str) {
    let status = match code { 200 => "200 OK", 400 => "400 Bad Request", _ => "404 Not Found" };
    let _ = write!(stream, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status, ctype, body.len(), body);
}
fn handle(mut stream: TcpStream) {
    let mut buf = [0u8; 16384];
    let mut data = Vec::new();
    loop {
        match stream.read(&mut buf) {
            Ok(0) => break,
            Ok(m) => { data.extend_from_slice(&buf[..m]);
                let text = String::from_utf8_lossy(&data);
                if let Some(pos) = text.find("\r\n\r\n") {
                    let head = &text[..pos];
                    let clen: usize = head.lines().find_map(|l| {
                        let l = l.to_lowercase();
                        l.strip_prefix("content-length:").and_then(|v| v.trim().parse().ok())
                    }).unwrap_or(0);
                    if text.len() >= pos + 4 + clen { break; }
                } else if data.len() > 8192 { break; }
            }
            Err(_) => break,
        }
    }
    let text = String::from_utf8_lossy(&data).to_string();
    let mut parts = text.splitn(2, "\r\n\r\n");
    let head = parts.next().unwrap_or("");
    let body = parts.next().unwrap_or("");
    let mut it = head.split_whitespace();
    let method = it.next().unwrap_or("");
    let path = it.next().unwrap_or("");
    match (method, path) {
        ("GET", "/") => respond(&mut stream, 200, "text/html; charset=utf-8", PAGE),
        ("GET", "/api/health") => respond(&mut stream, 200, "application/json",
            &format!("{{\"ok\":true,\"agente\":\"ara1783\",\"porta\":{}}}", PORT)),
        ("GET", "/api/demo") => respond(&mut stream, 200, "application/json", &demo().to_json()),
        ("POST", "/api/atlas") => match parse_and_compute(body) {
            Ok(r) => respond(&mut stream, 200, "application/json", &r.to_json()),
            Err(e) => respond(&mut stream, 400, "application/json",
                &format!("{{\"error\":\"{}\"}}", crate::nucleo::esc(&e))),
        },
        _ => respond(&mut stream, 404, "application/json", "{\"error\":\"not found\"}}"),
    }
}
pub fn serve_listener(listener: TcpListener) {
    for stream in listener.incoming() {
        if let Ok(s) = stream { handle(s); }
    }
}
pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORT))?;
    println!("ARA 1783 on http://127.0.0.1:{}", PORT);
    serve_listener(listener);
    Ok(())
}
