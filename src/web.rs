//! Local-only HTTP server on 127.0.0.1:18510 (std TcpListener).
use crate::nucleo::{demo_result, plan};
use std::io::{Read, Write};
use std::net::TcpListener;

pub const PORT: u16 = 18510;
pub const PAGE: &str = r##"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1851 — Scooter and Micromobility Planner</title>
<style>
:root{--acc:#4ade80;--acc2:#a3e635;color-scheme:dark}
*{box-sizing:border-box}body{margin:0;font-family:system-ui,-apple-system,'Segoe UI',sans-serif;background:radial-gradient(900px 500px at 12% -10%,color-mix(in srgb,var(--acc) 30%,transparent),transparent 60%),radial-gradient(800px 480px at 95% 110%,color-mix(in srgb,var(--acc2) 22%,transparent),transparent 60%),#070d16;color:#e8f1f8;min-height:100vh}
.wrap{max-width:1120px;margin:0 auto;padding:26px 20px 44px}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;gap:6px;background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:6px;backdrop-filter:blur(10px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#cfe3f2;cursor:pointer;font:inherit;font-weight:600}
.pill button.on{background:var(--acc);color:#06121a}
h1{font-size:clamp(28px,5vw,46px);margin:16px 0 6px;letter-spacing:-.02em}
.sub{color:#a9c2d6;max-width:72ch;line-height:1.55}
.card{background:rgba(255,255,255,.055);border:1px solid rgba(255,255,255,.13);border-radius:24px;padding:20px;backdrop-filter:blur(12px);box-shadow:0 18px 44px rgba(0,0,0,.35)}
.grid{display:grid;grid-template-columns:1fr;gap:18px;margin-top:18px}
@media(max-width:760px){.grid{grid-template-columns:1fr}}
h2{margin:0 0 14px;font-size:19px}h2 .tag{color:var(--acc);font-size:13px;text-transform:uppercase;letter-spacing:.12em;display:block;margin-bottom:4px}
.stats{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:12px}
.stat{background:rgba(255,255,255,.05);border:1px solid rgba(255,255,255,.11);border-radius:18px;padding:14px}
.stat b{display:block;font-size:27px;color:var(--acc);overflow-wrap:anywhere}.stat span{color:#a9c2d6;font-size:13px}
table{width:100%;border-collapse:collapse}th,td{text-align:left;padding:10px 8px;border-bottom:1px solid rgba(255,255,255,.09);overflow-wrap:anywhere}
th{color:#a9c2d6;font-size:13px;text-transform:uppercase;letter-spacing:.08em}
.btn{background:var(--acc);color:#06121a;border:0;border-radius:999px;padding:11px 22px;font:inherit;font-weight:700;cursor:pointer}
footer{color:#7e97ab;margin-top:22px;font-size:14px}ul{margin:0;padding-left:20px;line-height:1.7;color:#cfe3f2}
.hero{position:relative;padding:34px 10px 18px}.lane{position:absolute;left:2%;right:2%;top:64px;border-top:6px dotted var(--acc);opacity:.75}.dots{display:flex;justify-content:space-between;gap:8px;flex-wrap:wrap;position:relative}.dot{width:104px;min-height:104px;border-radius:50%;border:2px solid var(--acc);background:rgba(255,255,255,.05);color:inherit;cursor:pointer;font:inherit;padding:10px}.dot.sel{background:color-mix(in srgb,var(--acc) 26%,transparent)}.dot b{display:block;font-size:24px}
</style></head><body><div class="wrap">
<header><span class="pill"><strong style="padding:8px 10px">ARA 1851</strong></span>
<nav class="pill" id="langs" aria-label="Language">
<button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1>Scooter and Micromobility Planner</h1><p class="sub" id="subtitle"></p>
<button class="btn" id="load"></button>
<div class="grid">
<section class="card"><h2><span class="tag" id="metric"></span><span id="heroTitle"></span></h2><div class="hero" id="hero"></div></section>
<section class="card"><h2 id="summaryTitle"></h2><div class="stats" id="stats"></div></section>
</div>
<div class="grid">
<section class="card"><h2 id="detailTitle"></h2><table><thead><tr><th>#</th><th id="thDetail"></th><th id="thValue"></th></tr></thead><tbody id="tbody"></tbody></table></section>
<section class="card"><h2 id="notesTitle"></h2><ul id="notes"></ul></section>
</div>
<footer id="local"></footer></div>
<script>
const I18N={"en": {"subtitle": "E-scooter and bike-share trips planned segment by segment, with battery, cost and safety notes — fully local.", "hero": "Scooter lane", "metric": "Minutes per segment", "load": "Load demo", "summary": "Summary", "notes": "Notes", "detail": "Detail", "local": "Local only · 127.0.0.1 · no network, no telemetry", "value": "Value", "s_total_km": "Total km", "s_total_minutes": "Total minutes", "s_total_cost": "Total cost", "s_battery_needed_percent": "Battery needed %", "s_battery_remaining_percent": "Battery remaining %", "s_co2_saved_kg": "CO2 saved (kg)", "s_safety_score": "Safety score"}, "pt": {"subtitle": "Viagens de patinete elétrico e bicicleta compartilhada planejadas trecho a trecho, com bateria, custo e notas de segurança — tudo local.", "hero": "Ciclovia de patinetes", "metric": "Minutos por trecho", "load": "Carregar demo", "summary": "Resumo", "notes": "Notas", "detail": "Detalhe", "local": "Somente local · 127.0.0.1 · sem rede, sem telemetria", "value": "Valor", "s_total_km": "Km totais", "s_total_minutes": "Minutos totais", "s_total_cost": "Custo total", "s_battery_needed_percent": "Bateria necessária %", "s_battery_remaining_percent": "Bateria restante %", "s_co2_saved_kg": "CO2 economizado (kg)", "s_safety_score": "Nota de segurança"}, "es": {"subtitle": "Viajes en patinete eléctrico y bici compartida planificados tramo a tramo, con batería, coste y notas de seguridad — todo local.", "hero": "Carril de patinetes", "metric": "Minutos por tramo", "load": "Cargar demo", "summary": "Resumen", "notes": "Notas", "detail": "Detalle", "local": "Solo local · 127.0.0.1 · sin red, sin telemetría", "value": "Valor", "s_total_km": "Km totales", "s_total_minutes": "Minutos totales", "s_total_cost": "Coste total", "s_battery_needed_percent": "Batería necesaria %", "s_battery_remaining_percent": "Batería restante %", "s_co2_saved_kg": "CO2 ahorrado (kg)", "s_safety_score": "Nota de seguridad"}};
let lang=localStorage.getItem('ara1851-lang')||'en'; if(!I18N[lang])lang='en';
let data=null, sel=0;
const $=id=>document.getElementById(id);
const esc=s=>String(s).replace(/[&<>"]/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c]));
const fmt=v=>typeof v==='number'?(Math.round(v*100)/100).toLocaleString(lang==='pt'?'pt-BR':lang==='es'?'es-ES':'en-US'):esc(v);
function render(){
 const t=I18N[lang]; document.documentElement.lang=lang==='pt'?'pt-BR':lang;
 $('subtitle').textContent=t.subtitle; $('heroTitle').textContent=t.hero; $('metric').textContent=t.metric;
 $('load').textContent=t.load; $('summaryTitle').textContent=t.summary; $('notesTitle').textContent=t.notes;
 $('detailTitle').textContent=t.detail; $('thDetail').textContent=t.detail; $('thValue').textContent=t.value;
 $('local').textContent=t.local;
 document.querySelectorAll('#langs button').forEach(b=>b.classList.toggle('on',b.dataset.lang===lang));
 if(!data)return; const rows=data.rows||[];
 $('hero').innerHTML=`<div class='lane'></div><div class='dots'>`+rows.map((r,i)=>`<button class='dot${i===sel?' sel':''}' data-i='${i}'><b>${fmt(r.value)}</b>${esc(r.label)}</button>`).join('')+'</div>';
 document.querySelectorAll('#hero [data-i]').forEach(el=>el.addEventListener('click',()=>{sel=+el.dataset.i;render();}));
 $('stats').innerHTML=Object.entries(data.summary||{}).map(([k,v])=>`<div class='stat'><b>${fmt(v)}</b><span>${esc(t['s_'+k]||k)}</span></div>`).join('');
 $('tbody').innerHTML=rows.map((r,i)=>`<tr><td>${i+1}</td><td><strong>${esc(r.label)}</strong><br><small>${esc(r.detail)}</small></td><td>${fmt(r.value)}</td></tr>`).join('');
 $('notes').innerHTML=(data.notes||[]).map(x=>`<li>${esc(x)}</li>`).join('');
}
document.querySelectorAll('#langs button').forEach(b=>b.addEventListener('click',()=>{lang=b.dataset.lang;localStorage.setItem('ara1851-lang',lang);render();}));
async function load(){const r=await fetch('/api/demo');data=await r.json();sel=0;render();}
$('load').addEventListener('click',load); render(); load();
</script></body></html>
"##;

fn respond(stream: &mut std::net::TcpStream, code: u16, ctype: &str, body: &str) {
    let status = if code == 200 {
        "200 OK"
    } else if code == 400 {
        "400 Bad Request"
    } else {
        "404 Not Found"
    };
    let _ = write!(stream, "HTTP/1.1 {status}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
}

pub fn handle(method: &str, path: &str, body: &str) -> (u16, &'static str, String) {
    match (method, path) {
        ("GET", "/") => (200, "text/html; charset=utf-8", PAGE.to_string()),
        ("GET", "/api/health") => (
            200,
            "application/json",
            format!("{{\"ok\":true,\"agente\":\"ara1851\",\"porta\":{PORT}}}"),
        ),
        ("GET", "/api/demo") => (200, "application/json", demo_result().to_json()),
        ("POST", "/api/plan") => match crate::json::parse(body).and_then(|v| plan(&v)) {
            Ok(res) => (200, "application/json", res.to_json()),
            Err(e) => (
                400,
                "application/json",
                format!("{{\"error\":\"{}\"}}", crate::json::esc(&e)),
            ),
        },
        _ => (
            404,
            "application/json",
            "{\"error\":\"not found\"}".to_string(),
        ),
    }
}

pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORT))?;
    println!("ARA 1851 at http://127.0.0.1:{PORT} (local only)");
    for stream in listener.incoming() {
        let mut stream = match stream {
            Ok(s) => s,
            Err(_) => continue,
        };
        let mut buf = [0u8; 65536];
        let read = stream.read(&mut buf).unwrap_or(0);
        let text = String::from_utf8_lossy(&buf[..read]).to_string();
        let mut parts = text.splitn(2, "\r\n\r\n");
        let head = parts.next().unwrap_or("");
        let body = parts.next().unwrap_or("");
        let mut line = head.lines().next().unwrap_or("").split_whitespace();
        let method = line.next().unwrap_or("GET");
        let path = line.next().unwrap_or("/");
        let (code, ctype, resp) = handle(method, path, body);
        respond(&mut stream, code, ctype, &resp);
    }
    Ok(())
}
