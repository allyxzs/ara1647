//! Trilingual page for ARA 1647 (EN default, PT, ES).
pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1647 — Data Logger Notebook</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 8% -10%,#f8717133,transparent),radial-gradient(820px 520px at 112% 112%,#fb923c2b,transparent),#050a10;color:#f2f7f4}
.wrap{max-width:1180px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#e7f2ec;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#f87171,#fb923c);color:#06110a}
h1{font-size:clamp(30px,5vw,54px);margin:18px 0 4px;letter-spacing:-.02em}.sub{color:#b9cdc2;max-width:760px;line-height:1.55}
.grid{display:grid;grid-template-columns:0.92fr 1.28fr;gap:18px;margin-top:22px}@media(max-width:860px){.grid{grid-template-columns:1fr}}
.card{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:18px 34px 18px 34px;padding:22px;backdrop-filter:blur(14px);min-width:0}
.kpis{display:grid;grid-template-columns:repeat(auto-fit,minmax(128px,1fr));gap:12px}
.kpi{background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.12);border-radius:20px;padding:15px;overflow-wrap:anywhere}
.kpi b{font-size:27px;display:block;color:#f87171}.kpi span{color:#b9cdc2;font-size:11px;text-transform:uppercase;letter-spacing:.08em}
.row{display:flex;flex-wrap:wrap;gap:8px;justify-content:space-between;padding:12px 15px;border-radius:15px;background:rgba(255,255,255,.06);margin-top:9px;cursor:pointer;border:1px solid transparent}
.row.sel{border-color:#f87171;background:rgba(255,255,255,.1)}
textarea{width:100%;min-height:150px;border-radius:16px;border:1px solid rgba(255,255,255,.2);background:#04090e;color:#eafff2;padding:14px;font-family:ui-monospace,monospace}
.btn{border:0;border-radius:999px;padding:12px 24px;font-weight:800;background:linear-gradient(90deg,#f87171,#fb923c);color:#06110a;cursor:pointer;margin-top:12px}
.note{color:#a9bfb2;font-size:14px;line-height:1.55;margin-top:16px}
input[type=range]{width:100%;accent-color:#f87171}label.ctl{display:block;margin:14px 0 4px;color:#cfe3d7;font-weight:700}
svg text{fill:#eafff2;font:600 13px system-ui}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1647</strong><span style="padding:8px 4px;color:#b9cdc2">127.0.0.1:16470</span></div>
<nav class="pill" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<div class="grid">
<section class="card"><h2 data-i18n="hero"></h2><div id="strips"></div><p class="note" data-i18n="heroHint"></p></section>
<section class="card"><h2 data-i18n="indicators"></h2><div class="kpis">
<div class="kpi"><span data-i18n="k1"></span><b id="k1">–</b></div>
<div class="kpi"><span data-i18n="k2"></span><b id="k2">–</b></div>
<div class="kpi"><span data-i18n="k3"></span><b id="k3">–</b></div>
<div class="kpi"><span data-i18n="k4"></span><b id="k4">–</b></div></div>
<h2 data-i18n="cards"></h2><div id="cards"></div></section>
</div>
<section class="card" style="margin-top:18px"><h2 data-i18n="tryTitle"></h2><p class="note" data-i18n="tryHint"></p>

<textarea id="input" aria-label="JSON"></textarea><br><button class="btn" id="run" data-i18n="analyze"></button><p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={"en": {"title": "Data Logger Notebook", "subtitle": "Offline sensor log with calibration notes — channel strips, drift and out-of-range counts, private by design.", "hero": "Sensor channel strips", "heroHint": "Click a channel strip or card to inspect its calibrated trace.", "indicators": "Log indicators", "k1": "Channels", "k2": "Samples", "k3": "Out of range", "k4": "Alerts", "cards": "Channel cards", "tryTitle": "Log your channels", "tryHint": "Paste JSON like the example ({\"channels\":[...]}) and analyze locally.", "analyze": "Analyze log", "limits": "Honest limits: it logs numbers you paste — no real sensors, and calibration is only as good as your measured gain/offset. Not a substitute for calibrated instruments or official monitoring.", "ok": "Log updated.", "err": "Invalid JSON or channels.", "mean": "mean", "drift": "drift", "out": "out", "okst": "ok", "alert": "alert"}, "pt": {"title": "Caderno de Registro de Dados", "subtitle": "Registro offline de sensores com notas de calibração — faixas de canais, deriva e contagem fora da faixa, privado por desenho.", "hero": "Faixas de canais de sensores", "heroHint": "Clique numa faixa ou cartão para inspecionar o traço calibrado.", "indicators": "Indicadores do registro", "k1": "Canais", "k2": "Amostras", "k3": "Fora da faixa", "k4": "Alertas", "cards": "Cartões de canais", "tryTitle": "Registre seus canais", "tryHint": "Cole JSON como o exemplo ({\"channels\":[...]}) e analise localmente.", "analyze": "Analisar registro", "limits": "Limites honestos: registra números que você cola — sem sensores reais, e a calibração vale o ganho/offset medido. Não substitui instrumentos calibrados nem monitoramento oficial.", "ok": "Registro atualizado.", "err": "JSON ou canais inválidos.", "mean": "média", "drift": "deriva", "out": "fora", "okst": "ok", "alert": "alerta"}, "es": {"title": "Cuaderno de Registro de Datos", "subtitle": "Registro de sensores sin conexión con notas de calibración — franjas de canales, deriva y conteo fuera de rango, privado por diseño.", "hero": "Franjas de canales de sensores", "heroHint": "Haz clic en una franja o ficha para inspeccionar su trazo calibrado.", "indicators": "Indicadores del registro", "k1": "Canales", "k2": "Muestras", "k3": "Fuera de rango", "k4": "Alertas", "cards": "Fichas de canales", "tryTitle": "Registra tus canales", "tryHint": "Pega JSON como el ejemplo ({\"channels\":[...]}) y analiza localmente.", "analyze": "Analizar registro", "limits": "Límites honestos: registra números que pegas — sin sensores reales, y la calibración vale la ganancia/offset medidos. No sustituye instrumentos calibrados ni monitoreo oficial.", "ok": "Registro actualizado.", "err": "JSON o canales no válidos.", "mean": "media", "drift": "deriva", "out": "fuera", "okst": "ok", "alert": "alerta"}};
let lang=localStorage.getItem("ara1647-lang")||"en"; if(!I18N[lang])lang="en";
let data=null,sel=0;
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1647-lang",lang);apply();});

function spark(vals,w,h){const lo=Math.min(...vals),hi=Math.max(...vals);
 return vals.map((v,i)=>(i/(vals.length-1||1)*w).toFixed(1)+","+(h-6-(v-lo)/((hi-lo)||1)*(h-14)).toFixed(1)).join(" ");}
function render(){const d=data,t=I18N[lang];
 document.getElementById("k1").textContent=d.channels_count;
 document.getElementById("k2").textContent=d.samples;
 document.getElementById("k3").textContent=d.out_of_range;
 document.getElementById("k4").textContent=d.alerts;
 document.getElementById("strips").innerHTML=d.channels.map((c,i)=>
  '<div class="row'+(i===sel?" sel":"")+'" data-i="'+i+'" style="align-items:center"><strong style="min-width:110px">'+c.name+'<br><small>'+c.unit+' · ×'+c.gain+' +'+c.offset+'</small></strong>'+
  '<svg viewBox="0 0 300 64" style="flex:1;min-width:160px;height:64px"><polyline points="'+spark(c.corrected,300,64)+'" fill="none" stroke="'+(i===sel?"#f87171":"#fb923c")+'" stroke-width="3"/></svg>'+
  '<span>'+t.mean+' '+c.mean.toFixed(2)+' '+c.unit+'</span></div>').join("");
 document.getElementById("cards").innerHTML=d.channels.map((c,i)=>'<div class="row'+(i===sel?" sel":"")+'" data-i="'+i+'"><strong>'+c.name+'</strong><span>'+t.drift+' '+(c.drift>=0?"+":"")+c.drift.toFixed(2)+' · '+t.out+' '+c.out_of_range+' · '+(c.status==="ok"?t.okst:t.alert)+'</span></div>').join("");
 document.querySelectorAll("[data-i]").forEach(e=>e.onclick=()=>{sel=+e.dataset.i;render();});}
document.getElementById("run").onclick=async()=>{try{const r=await fetch("/api/log",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw 0; data=await r.json(); sel=0; render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
document.getElementById("input").value=JSON.stringify({channels:[{name:"temperature",unit:"C",offset:0.4,gain:1.02,min:-10,max:50,samples:[22,23,24,25]}]},null,2);

fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
apply();
</script></body></html>
"##;
