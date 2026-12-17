//! Trilingual page for ARA 1215 (EN default, PT, ES). Route-map hero.
pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1215 — Logistics Manager</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 8% -12%,#134e4a,transparent),radial-gradient(820px 520px at 112% 112%,#0f766e55,transparent),#04141a;color:#ecfdf5}
.wrap{max-width:1180px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.07);border:1px solid rgba(45,212,191,.35);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#99f6e4;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#2dd4bf,#0d9488);color:#04211c}
h1{font-size:clamp(30px,5vw,52px);margin:18px 0 4px}.sub{color:#a7d8d0;max-width:760px;line-height:1.55}
.hero{display:grid;grid-template-columns:minmax(0,2fr) minmax(230px,1fr);gap:16px;margin-top:18px}
@media(max-width:760px){.hero{grid-template-columns:minmax(0,1fr)}}
.card{background:rgba(255,255,255,.06);border:1px solid rgba(45,212,191,.28);border-radius:26px;padding:22px;backdrop-filter:blur(14px);margin-top:16px}
.hero .card{margin-top:0}
svg.map{width:100%;height:auto;display:block}
.route{fill:none;stroke-width:3;stroke-dasharray:7 7;animation:dash 1.6s linear infinite;opacity:.85}
.route.sel{stroke-width:6;opacity:1}
@keyframes dash{to{stroke-dashoffset:-28}}
.node{fill:#04211c;stroke:#2dd4bf;stroke-width:3}
.nlabel{fill:#ccfbf1;font:600 13px system-ui}
.kpis{display:grid;gap:14px}
.kpi{background:rgba(255,255,255,.06);border:1px solid rgba(45,212,191,.28);border-radius:22px;padding:16px 20px;backdrop-filter:blur(14px)}
.kpi small{color:#5eead4;font-weight:800;letter-spacing:.08em;text-transform:uppercase}
.kpi b{display:block;font-size:clamp(30px,4vw,42px);margin-top:4px}
.row{display:flex;flex-wrap:wrap;gap:8px 14px;align-items:center;justify-content:space-between;padding:13px 16px;border-radius:16px;background:rgba(255,255,255,.05);margin-top:10px;cursor:pointer;border:1px solid transparent}
.row.sel{border-color:#2dd4bf}
.badge{border-radius:999px;padding:4px 12px;font-weight:800;font-size:13px;white-space:nowrap}
.badge.delayed{background:#fb7185;color:#3b0713}.badge.at_risk{background:#facc15;color:#3a2c02}.badge.on_time{background:#2dd4bf;color:#04211c}
.bar{flex:1 1 140px;height:10px;border-radius:99px;background:rgba(255,255,255,.14);overflow:hidden;min-width:110px}
.bar i{display:block;height:100%;background:linear-gradient(90deg,#2dd4bf,#0d9488)}
textarea{width:100%;min-height:130px;border-radius:16px;border:1px solid rgba(45,212,191,.35);background:#03100f;color:#ecfdf5;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 22px;font-weight:800;background:linear-gradient(90deg,#2dd4bf,#0d9488);color:#04211c;cursor:pointer;margin-top:12px}
.note{color:#8fc9c0;font-size:14px;line-height:1.55;margin-top:16px}
ul{line-height:1.7}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1215</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<div class="hero">
<section class="card"><h2 data-i18n="map"></h2><div id="map"></div>
<h3><span data-i18n="detail"></span> — <span id="selname">–</span></h3><ul id="actions"></ul></section>
<aside class="kpis" id="kpis"></aside>
</div>
<section class="card"><h2 data-i18n="ranking"></h2><div id="rows"></div></section>
<section class="card"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="analyze"></button><p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={
en:{title:"Logistics Manager",subtitle:"A route-map control room for your shipments: on-time rate, kilometres, cost per km and load factor — with a delay ranking and recommended actions, private and offline.",map:"Route map",detail:"Recommended actions",ontime:"On-time rate",totalkm:"Total km",costkm:"Cost / km",load:"Mean load factor",ranking:"Ranking by delay (worst first)",try:"Manage your shipments",tryhint:"Paste JSON like the example ({ \"shipments\": [...] }) with id, origin, destination, km, kg, capacityKg, deadlineH, durationH and cost, then analyse locally.",analyze:"Analyse",limits:"Honest limits: a local indicator organiser based on the numbers you provide. No live tracking, no carrier or map integration, and no route optimisation — it does not replace your transport management system.",delayed:"delayed",at_risk:"at risk",on_time:"on time",delay:"delay",early:"early",loadfactor:"load",cost:"cost",worst:"Worst delay",shipments:"shipments",notify_customer:"Notify the customer about the new ETA",expedite_next_leg:"Expedite the next leg / priority unloading",review_bottleneck:"Review the route bottleneck with the carrier",priority_dispatch:"Priority dispatch at the next checkpoint",protect_buffer:"Protect the remaining time buffer",consolidate_load:"Consolidate with another load to raise the load factor",keep_schedule:"Keep the current schedule",ok:"Indicators updated.",err:"Invalid JSON or shipment values."},
pt:{title:"Gestor de Logística",subtitle:"Sala de controle com mapa de rotas para suas remessas: taxa no prazo, quilómetros, custo por km e fator de carga — com ranking por atraso e ações recomendadas, privado e offline.",map:"Mapa de rotas",detail:"Ações recomendadas",ontime:"Taxa no prazo",totalkm:"Km totais",costkm:"Custo / km",load:"Fator de carga médio",ranking:"Ranking por atraso (pior primeiro)",try:"Gerencie suas remessas",tryhint:"Cole JSON como o exemplo ({ \"shipments\": [...] }) com id, origin, destination, km, kg, capacityKg, deadlineH, durationH e cost, e analise localmente.",analyze:"Analisar",limits:"Limites honestos: organizador local de indicadores a partir dos números que você fornece. Sem rastreamento ao vivo, sem integração com transportadora ou mapas e sem otimização de rotas — não substitui seu sistema de gestão de transportes.",delayed:"atrasada",at_risk:"em risco",on_time:"no prazo",delay:"atraso",early:"adiantada",loadfactor:"carga",cost:"custo",worst:"Maior atraso",shipments:"remessas",notify_customer:"Avisar o cliente sobre a nova previsão",expedite_next_leg:"Agilizar o próximo trecho / descarga prioritária",review_bottleneck:"Revisar o gargalo da rota com a transportadora",priority_dispatch:"Despacho prioritário no próximo posto",protect_buffer:"Proteger a folga de tempo restante",consolidate_load:"Consolidar com outra carga para elevar o fator de carga",keep_schedule:"Manter a programação atual",ok:"Indicadores atualizados.",err:"JSON ou valores de remessa inválidos."},
es:{title:"Gestor de Logística",subtitle:"Sala de control con mapa de rutas para tus envíos: tasa a tiempo, kilómetros, coste por km y factor de carga — con ranking por retraso y acciones recomendadas, privado y sin conexión.",map:"Mapa de rutas",detail:"Acciones recomendadas",ontime:"Tasa a tiempo",totalkm:"Km totales",costkm:"Coste / km",load:"Factor de carga medio",ranking:"Ranking por retraso (peor primero)",try:"Gestiona tus envíos",tryhint:"Pega JSON como el ejemplo ({ \"shipments\": [...] }) con id, origin, destination, km, kg, capacityKg, deadlineH, durationH y cost, y analiza localmente.",analyze:"Analizar",limits:"Límites honestos: organizador local de indicadores a partir de los números que aportas. Sin seguimiento en vivo, sin integración con transportistas o mapas y sin optimización de rutas — no sustituye tu sistema de gestión de transporte.",delayed:"retrasado",at_risk:"en riesgo",on_time:"a tiempo",delay:"retraso",early:"adelantado",loadfactor:"carga",cost:"coste",worst:"Mayor retraso",shipments:"envíos",notify_customer:"Avisar al cliente de la nueva hora estimada",expedite_next_leg:"Agilizar el siguiente tramo / descarga prioritaria",review_bottleneck:"Revisar el cuello de botella de la ruta con el transportista",priority_dispatch:"Despacho prioritario en el siguiente puesto",protect_buffer:"Proteger el margen de tiempo restante",consolidate_load:"Consolidar con otra carga para subir el factor de carga",keep_schedule:"Mantener la programación actual",ok:"Indicadores actualizados.",err:"JSON o valores de envío no válidos."}};
let lang=localStorage.getItem("ara1215-lang")||"en"; if(!I18N[lang])lang="en";
let data=null,sel=0;
const esc=s=>String(s).replace(/[&<>"']/g,c=>({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;","'":"&#39;"}[c]));
const BCOL={delayed:"#fb7185",at_risk:"#facc15",on_time:"#2dd4bf"};
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function render(){const t=I18N[lang],a=data.ranking[sel];
 const places=[...new Set(data.ranking.flatMap(r=>[r.origin,r.destination]))];
 const pos={};places.forEach((p,i)=>{const ang=i/places.length*Math.PI*2-Math.PI/2;
  pos[p]=[320+240*Math.cos(ang),190+140*Math.sin(ang)];});
 const lines=data.ranking.map((r,i)=>{const [x1,y1]=pos[r.origin],[x2,y2]=pos[r.destination];
  const mx=(x1+x2)/2,my=(y1+y2)/2-46;
  return '<path class="route'+(i===sel?" sel":"")+'" stroke="'+BCOL[r.badge]+'" d="M'+x1+" "+y1+" Q"+mx+" "+my+" "+x2+" "+y2+'"/>';}).join("");
 const nodes=places.map(p=>{const [x,y]=pos[p];
  return '<circle class="node" cx="'+x+'" cy="'+y+'" r="11"/><text class="nlabel" x="'+x+'" y="'+(y-18)+'" text-anchor="middle">'+esc(p)+"</text>";}).join("");
 document.getElementById("map").innerHTML='<svg class="map" viewBox="0 0 640 380" role="img">'+lines+nodes+"</svg>";
 document.getElementById("selname").textContent=a.id+" · "+a.origin+" → "+a.destination;
 document.getElementById("actions").innerHTML=a.actions.map(x=>"<li>"+t[x]+"</li>").join("");
 const kpi=(lab,val)=>'<div class="kpi"><small>'+lab+"</small><b>"+val+"</b></div>";
 document.getElementById("kpis").innerHTML=
  kpi(t.ontime,data.onTimeRate.toFixed(0)+"%")+
  kpi(t.totalkm,data.totalKm.toLocaleString(lang))+
  kpi(t.costkm,data.costPerKm.toFixed(2))+
  kpi(t.load,data.meanLoadFactor.toFixed(1)+"%")+
  kpi(t.worst,esc(data.worst)+" · "+data.count+" "+t.shipments);
 document.getElementById("rows").innerHTML=data.ranking.map((r,i)=>
  '<div class="row'+(i===sel?" sel":"")+'" data-i="'+i+'"><strong>'+esc(r.id)+"</strong><span>"+esc(r.origin)+" → "+esc(r.destination)+"</span>"+
  '<span class="badge '+r.badge+'">'+t[r.badge]+"</span>"+
  "<span>"+(r.delayH>0?t.delay+" +"+r.delayH.toFixed(1)+"h":t.early+" "+Math.abs(r.delayH).toFixed(1)+"h")+"</span>"+
  '<span class="bar"><i style="width:'+(r.loadFactor*100)+'%"></i></span>'+
  "<span>"+t.loadfactor+" "+(r.loadFactor*100).toFixed(0)+"% · "+r.km+" km · "+t.cost+" "+r.cost+"</span></div>").join("");
 document.querySelectorAll("[data-i]").forEach(e=>e.onclick=()=>{sel=+e.dataset.i;render();});}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1215-lang",lang);apply();});
document.getElementById("run").onclick=async()=>{try{const r=await fetch("/api/manage",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw 0; data=await r.json(); sel=0; render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
document.getElementById("input").value=JSON.stringify({shipments:[
 {id:"SHP-001",origin:"Hub Norte",destination:"Porto Leste",km:420,kg:8200,capacityKg:10000,deadlineH:10,durationH:12.5,cost:3150},
 {id:"SHP-003",origin:"Hub Norte",destination:"Serra Alta",km:180,kg:3900,capacityKg:4000,deadlineH:6,durationH:5.6,cost:990}]},null,2);
apply();
</script></body></html>
"##;
