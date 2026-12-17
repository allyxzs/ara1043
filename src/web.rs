//! Dark premium tower dashboard, amber accent, full EN/PT/ES interface.
//! Hero: risk matrix (storm, icing, birds, vibration, maintenance) with
//! traffic lights + preventive actions, next to a rotating turbine tower.

pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1043 — Wind Energy Guardian</title>
<style>
*{box-sizing:border-box}
body{margin:0;font-family:system-ui,'Segoe UI',Roboto,sans-serif;color:#f2ecdd;min-height:100vh;
background:radial-gradient(900px 480px at 85% -10%,#4a3208 0,transparent 55%),
radial-gradient(700px 500px at -10% 110%,#1d2b26 0,transparent 55%),
linear-gradient(160deg,#17130c,#100e0a 60%,#0c0f0d)}
.wrap{max-width:1120px;margin:0 auto;padding:18px 16px 40px}
header{display:flex;flex-wrap:wrap;gap:12px;align-items:center;justify-content:space-between}
.brand{display:flex;gap:12px;align-items:center;flex-wrap:wrap}
.logo{width:52px;height:52px;border-radius:16px;background:linear-gradient(145deg,#2b2110,#191410);
border:1px solid #ffb02e66;display:grid;place-items:center;font-size:26px;color:#ffb02e}
h1{margin:0;font-size:clamp(22px,4vw,32px);letter-spacing:.4px}
.sub{margin:2px 0 0;color:#c9bc9c;font-size:14px}
.pills{display:flex;gap:6px;flex-wrap:wrap;background:#ffffff10;border:1px solid #ffffff22;
border-radius:999px;padding:5px;backdrop-filter:blur(8px)}
.pills button{border:0;background:transparent;color:#e8dfc8;border-radius:999px;
padding:7px 15px;font:inherit;font-weight:700;cursor:pointer}
.pills button.on{background:linear-gradient(120deg,#ffb02e,#ff8a1e);color:#241703}
.hero{display:grid;grid-template-columns:minmax(260px,.85fr) 1.4fr;gap:16px;margin-top:18px}
@media(max-width:820px){.hero{grid-template-columns:1fr}}
.card{background:linear-gradient(160deg,#ffffff14,#ffffff07);border:1px solid #ffffff1f;
border-radius:22px;padding:18px;backdrop-filter:blur(10px);box-shadow:0 18px 40px #0007}
.tower{display:flex;flex-direction:column;align-items:center;gap:6px;text-align:center}
.rotor{transform-origin:100px 78px;animation:spin 6s linear infinite}
@keyframes spin{to{transform:rotate(360deg)}}
.big{font-size:64px;font-weight:800;line-height:1;color:#ffb02e}
.big small{font-size:18px;color:#c9bc9c}
.rec{border-radius:999px;padding:7px 16px;font-weight:800;background:#ffb02e22;
border:1px solid #ffb02e88;color:#ffd27a;max-width:100%}
.muted{color:#c9bc9c;font-size:13px}
h2{margin:0 0 12px;font-size:17px;letter-spacing:1.6px;text-transform:uppercase;color:#ffd27a}
.matrix{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:12px}
.dim{background:#00000038;border:1px solid #ffffff1a;border-radius:18px;padding:14px}
.dim .name{font-weight:800;display:flex;justify-content:space-between;gap:8px;flex-wrap:wrap}
.lights{display:flex;gap:6px;margin:10px 0}
.lights i{width:17px;height:17px;border-radius:50%;background:#2c2c2c;border:1px solid #ffffff2a}
.lights i.r.on{background:#ff5a4e;box-shadow:0 0 12px #ff5a4e}
.lights i.a.on{background:#ffb02e;box-shadow:0 0 12px #ffb02e}
.lights i.g.on{background:#3ddc84;box-shadow:0 0 12px #3ddc84}
.bar{height:9px;border-radius:99px;background:#26221a;overflow:hidden}
.bar i{display:block;height:100%;border-radius:99px;transition:width .5s}
.score{font-size:30px;font-weight:800;margin-top:8px}
.level{font-size:12px;font-weight:800;letter-spacing:1px;text-transform:uppercase}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(210px,1fr));gap:14px 20px}
label{display:block;font-size:13px;color:#e8dfc8;font-weight:700}
label output{color:#ffb02e;font-weight:800}
input[type=range]{width:100%;accent-color:#ffb02e;margin-top:8px}
input[type=text]{width:100%;margin-top:8px;background:#00000044;color:#f2ecdd;
border:1px solid #ffffff2a;border-radius:12px;padding:9px 12px;font:inherit}
.actions{display:flex;gap:10px;flex-wrap:wrap;margin-top:16px}
.btn{border:0;border-radius:999px;padding:11px 22px;font:inherit;font-weight:800;cursor:pointer;
background:linear-gradient(120deg,#ffb02e,#ff8a1e);color:#241703}
.btn.ghost{background:#ffffff12;color:#f2ecdd;border:1px solid #ffffff2a}
ul.prev{margin:0;padding:0;list-style:none;display:grid;gap:10px}
ul.prev li{background:#00000038;border-left:4px solid #ffb02e;border-radius:12px;padding:11px 14px}
ul.prev li.red{border-left-color:#ff5a4e}
.cols{display:grid;grid-template-columns:1.25fr .9fr;gap:16px;margin-top:16px}
@media(max-width:820px){.cols{grid-template-columns:1fr}}
footer{margin-top:18px;color:#a99c7d;font-size:13px;display:flex;flex-wrap:wrap;gap:8px;justify-content:space-between}
</style></head><body><div class="wrap">
<header>
 <div class="brand"><div class="logo" aria-hidden="true">&#10038;</div>
  <div><h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p></div></div>
 <nav class="pills" aria-label="Language">
  <button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button>
 </nav>
</header>

<section class="hero">
 <div class="card tower">
  <svg width="200" height="230" viewBox="0 0 200 230" role="img" aria-label="Wind turbine tower">
   <defs><linearGradient id="tw" x1="0" y1="0" x2="1" y2="0">
    <stop offset="0" stop-color="#8a7c5c"/><stop offset=".5" stop-color="#e8dfc8"/>
    <stop offset="1" stop-color="#6e6046"/></linearGradient></defs>
   <path d="M94 224 L99 86 L104 86 L110 224 Z" fill="url(#tw)"/>
   <ellipse cx="102" cy="224" rx="52" ry="7" fill="#ffb02e" opacity=".28"/>
   <g class="rotor" id="rotor">
    <path d="M100 78 L94 8 Q100 2 104 10 L103 78 Z" fill="#f2ecdd"/>
    <path d="M100 78 L94 8 Q100 2 104 10 L103 78 Z" fill="#e2d6ba" transform="rotate(120 100 78)"/>
    <path d="M100 78 L94 8 Q100 2 104 10 L103 78 Z" fill="#cfc09c" transform="rotate(240 100 78)"/>
   </g>
   <circle cx="100" cy="78" r="10" fill="#ffb02e"/>
   <circle cx="100" cy="60" r="4" fill="#ff5a4e"><animate attributeName="opacity" values="1;.15;1" dur="1.6s" repeatCount="indefinite"/></circle>
  </svg>
  <div class="muted" data-i18n="overall"></div>
  <div class="big"><span id="overall">–</span><small>/100</small></div>
  <div class="rec" id="recommendation">…</div>
  <div class="muted" id="turbine-label"></div>
 </div>
 <div class="card"><h2 data-i18n="matrix"></h2><div class="matrix" id="matrix"></div></div>
</section>

<section class="cols">
 <div class="card"><h2 data-i18n="conditions"></h2>
  <div class="grid" id="sliders"></div>
  <div class="actions">
   <button class="btn" id="evaluate" data-i18n="evaluate"></button>
   <button class="btn ghost" id="demo" data-i18n="demoBtn"></button>
  </div>
  <p class="muted" id="error" role="alert"></p>
 </div>
 <div class="card"><h2 data-i18n="prevention"></h2><ul class="prev" id="prevention"></ul></div>
</section>

<footer><span data-i18n="note"></span><span data-i18n="local"></span></footer>
</div>
<script>
const I18N = {
 en: {
  title: "Wind Energy Guardian",
  subtitle: "ARA 1043 · protects the turbine, prevents the risk",
  overall: "Overall risk",
  matrix: "Risk matrix",
  conditions: "Site conditions",
  prevention: "Preventive actions",
  evaluate: "Evaluate risk",
  demoBtn: "Load demo",
  turbine: "Turbine",
  wind: "Wind (m/s)",
  gust: "Gust (m/s)",
  temp: "Temperature (°C)",
  humidity: "Humidity (%)",
  stormDist: "Storm distance (km)",
  birds: "Birds per hour",
  vibration: "Vibration (mm/s)",
  maintDays: "Days to maintenance",
  dim_tempestade: "Storm",
  dim_gelo: "Icing",
  dim_aves: "Birds",
  dim_vibracao: "Vibration",
  dim_manutencao: "Maintenance",
  level_verde: "Green",
  level_ambar: "Amber",
  level_vermelho: "Red",
  rec_operar: "Operate normally",
  rec_cautela: "Operate with caution",
  rec_reduzir: "Reduce load / curtail",
  rec_parar_revisar: "Stop and inspect (per site procedure)",
  act_tempestade_ambar: "Storm nearby: watch lightning radar, secure loose gear, brief the crew.",
  act_tempestade_vermelho: "Storm overhead: keep people off the tower and follow the site lightning procedure.",
  act_gelo_ambar: "Icing possible: check blade sensors/cameras and watch power-curve deviation.",
  act_gelo_vermelho: "High icing risk: consider stopping the rotor per site procedure; ice-throw hazard zone.",
  act_aves_ambar: "Bird activity rising: increase observation and log species and flight height.",
  act_aves_vermelho: "Heavy bird passage: apply the site curtailment rule for protected species.",
  act_vibracao_ambar: "Vibration elevated: schedule drivetrain inspection and trend the sensor.",
  act_vibracao_vermelho: "Vibration high: reduce load and inspect before returning to full operation.",
  act_manutencao_ambar: "Maintenance due soon: book the crew, parts and weather window now.",
  act_manutencao_vermelho: "Maintenance overdue/imminent: do not defer; plan the stop and lockout.",
  noActions: "All green — keep monitoring; no preventive action triggered.",
  waiting: "Evaluating…",
  error: "Could not evaluate. Check the values and try again.",
  note: "Heuristic prevention aid only — not a certified safety system; the operator and site procedures decide.",
  local: "Local & private · 127.0.0.1:10430 · nothing leaves the machine"
 },
 pt: {
  title: "Guardião de Energia Eólica",
  subtitle: "ARA 1043 · protege a turbina, previne o risco",
  overall: "Risco geral",
  matrix: "Matriz de riscos",
  conditions: "Condições do local",
  prevention: "Ações preventivas",
  evaluate: "Avaliar risco",
  demoBtn: "Carregar demo",
  turbine: "Turbina",
  wind: "Vento (m/s)",
  gust: "Rajada (m/s)",
  temp: "Temperatura (°C)",
  humidity: "Umidade (%)",
  stormDist: "Distância da tempestade (km)",
  birds: "Aves por hora",
  vibration: "Vibração (mm/s)",
  maintDays: "Dias até a manutenção",
  dim_tempestade: "Tempestade",
  dim_gelo: "Gelo",
  dim_aves: "Aves",
  dim_vibracao: "Vibração",
  dim_manutencao: "Manutenção",
  level_verde: "Verde",
  level_ambar: "Âmbar",
  level_vermelho: "Vermelho",
  rec_operar: "Operar normalmente",
  rec_cautela: "Operar com cautela",
  rec_reduzir: "Reduzir carga / limitar",
  rec_parar_revisar: "Parar e inspecionar (procedimento do local)",
  act_tempestade_ambar: "Tempestade perto: acompanhe o radar de raios, prenda equipamentos soltos e avise a equipe.",
  act_tempestade_vermelho: "Tempestade sobre o parque: ninguém na torre; siga o procedimento local para raios.",
  act_gelo_ambar: "Gelo possível: confira sensores/câmeras das pás e desvio da curva de potência.",
  act_gelo_vermelho: "Risco alto de gelo: considere parar o rotor conforme o procedimento; zona de arremesso de gelo.",
  act_aves_ambar: "Atividade de aves subindo: reforce a observação e registre espécie e altura de voo.",
  act_aves_vermelho: "Passagem intensa de aves: aplique a regra local de limitação para espécies protegidas.",
  act_vibracao_ambar: "Vibração elevada: agende inspeção do trem de força e acompanhe a tendência do sensor.",
  act_vibracao_vermelho: "Vibração alta: reduza a carga e inspecione antes de voltar à operação plena.",
  act_manutencao_ambar: "Manutenção chegando: reserve equipe, peças e janela de tempo agora.",
  act_manutencao_vermelho: "Manutenção vencida/iminente: não adie; planeje a parada e o bloqueio.",
  noActions: "Tudo verde — siga monitorando; nenhuma ação preventiva acionada.",
  waiting: "Avaliando…",
  error: "Não consegui avaliar. Confira os valores e tente de novo.",
  note: "Ajuda heurística de prevenção — não é sistema de segurança certificado; quem decide é o operador e o procedimento do local.",
  local: "Local e privado · 127.0.0.1:10430 · nada sai da máquina"
 },
 es: {
  title: "Guardián de Energía Eólica",
  subtitle: "ARA 1043 · protege la turbina, previene el riesgo",
  overall: "Riesgo general",
  matrix: "Matriz de riesgos",
  conditions: "Condiciones del sitio",
  prevention: "Acciones preventivas",
  evaluate: "Evaluar riesgo",
  demoBtn: "Cargar demo",
  turbine: "Turbina",
  wind: "Viento (m/s)",
  gust: "Ráfaga (m/s)",
  temp: "Temperatura (°C)",
  humidity: "Humedad (%)",
  stormDist: "Distancia de la tormenta (km)",
  birds: "Aves por hora",
  vibration: "Vibración (mm/s)",
  maintDays: "Días hasta el mantenimiento",
  dim_tempestade: "Tormenta",
  dim_gelo: "Hielo",
  dim_aves: "Aves",
  dim_vibracao: "Vibración",
  dim_manutencao: "Mantenimiento",
  level_verde: "Verde",
  level_ambar: "Ámbar",
  level_vermelho: "Rojo",
  rec_operar: "Operar normalmente",
  rec_cautela: "Operar con cautela",
  rec_reduzir: "Reducir carga / limitar",
  rec_parar_revisar: "Parar e inspeccionar (procedimiento del sitio)",
  act_tempestade_ambar: "Tormenta cerca: vigile el radar de rayos, asegure equipos sueltos y avise al equipo.",
  act_tempestade_vermelho: "Tormenta sobre el parque: nadie en la torre; siga el procedimiento local para rayos.",
  act_gelo_ambar: "Hielo posible: revise sensores/cámaras de las palas y la desviación de la curva de potencia.",
  act_gelo_vermelho: "Riesgo alto de hielo: considere parar el rotor según el procedimiento; zona de caída de hielo.",
  act_aves_ambar: "Actividad de aves en aumento: refuerce la observación y registre especie y altura de vuelo.",
  act_aves_vermelho: "Paso intenso de aves: aplique la regla local de limitación para especies protegidas.",
  act_vibracao_ambar: "Vibración elevada: programe la inspección del tren de potencia y siga la tendencia del sensor.",
  act_vibracao_vermelho: "Vibración alta: reduzca la carga e inspeccione antes de volver a la operación plena.",
  act_manutencao_ambar: "Mantenimiento próximo: reserve equipo, repuestos y ventana de clima ahora.",
  act_manutencao_vermelho: "Mantenimiento vencido/inminente: no lo posponga; planifique la parada y el bloqueo.",
  noActions: "Todo verde — siga vigilando; ninguna acción preventiva activada.",
  waiting: "Evaluando…",
  error: "No se pudo evaluar. Revise los valores e inténtelo de nuevo.",
  note: "Ayuda heurística de prevención — no es un sistema de seguridad certificado; deciden el operador y el procedimiento del sitio.",
  local: "Local y privado · 127.0.0.1:10430 · nada sale de la máquina"
 }
};
const FIELDS = [
 ["turbina","turbine","text",null],
 ["vento_ms","wind","range",[0,35,0.5,18]],
 ["rajada_ms","gust","range",[0,45,0.5,24]],
 ["temperatura_c","temp","range",[-15,30,0.5,-1]],
 ["umidade_pct","humidity","range",[0,100,1,90]],
 ["distancia_tempestade_km","stormDist","range",[0,80,1,14]],
 ["aves_por_hora","birds","range",[0,60,1,16]],
 ["vibracao_mm_s","vibration","range",[0,12,0.1,3.1]],
 ["dias_manutencao","maintDays","range",[-30,90,1,5]]
];
let lang = localStorage.getItem("ara1043-lang") || "en";
if (!I18N[lang]) lang = "en";
let data = null;
const t = k => I18N[lang][k] || k;
const esc = s => String(s).replace(/[&<>"]/g, c => ({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;"}[c]));
const COLORS = {verde:"#3ddc84", ambar:"#ffb02e", vermelho:"#ff5a4e"};

function buildSliders() {
 document.getElementById("sliders").innerHTML = FIELDS.map(([id,key,kind,range]) => {
  if (kind === "text")
   return `<label><span data-i18n="${key}"></span><input type="text" id="f-${id}" value="T-07"></label>`;
  const [min,max,step,val] = range;
  return `<label><span data-i18n="${key}"></span> <output id="o-${id}">${val}</output>
   <input type="range" id="f-${id}" min="${min}" max="${max}" step="${step}" value="${val}"></label>`;
 }).join("");
 FIELDS.forEach(([id,,kind]) => {
  if (kind !== "range") return;
  const el = document.getElementById("f-"+id);
  el.oninput = () => { document.getElementById("o-"+id).textContent = el.value; };
 });
}

function render() {
 document.documentElement.lang = {en:"en", pt:"pt-BR", es:"es"}[lang];
 document.querySelectorAll("[data-i18n]").forEach(el => { el.textContent = t(el.dataset.i18n); });
 document.querySelectorAll("[data-lang]").forEach(b =>
   b.classList.toggle("on", b.dataset.lang === lang));
 if (!data) return;
 document.getElementById("overall").textContent = data.overall;
 document.getElementById("overall").parentElement.style.color = COLORS[data.level];
 document.getElementById("recommendation").textContent = t("rec_"+data.recommendation);
 document.getElementById("turbine-label").textContent = t("turbine") + " " + data.turbine;
 document.getElementById("rotor").style.animationDuration =
   (data.recommendation === "parar_revisar" ? 26 : Math.max(2.2, 9 - data.overall/14)) + "s";
 document.getElementById("matrix").innerHTML = data.dimensions.map(d => `
  <div class="dim"><div class="name"><span>${esc(t("dim_"+d.id))}</span>
   <span class="level" style="color:${COLORS[d.level]}">${esc(t("level_"+d.level))}</span></div>
   <div class="lights"><i class="g ${d.level==="verde"?"on":""}"></i>
   <i class="a ${d.level==="ambar"?"on":""}"></i><i class="r ${d.level==="vermelho"?"on":""}"></i></div>
   <div class="bar"><i style="width:${d.score}%;background:${COLORS[d.level]}"></i></div>
   <div class="score" style="color:${COLORS[d.level]}">${d.score}</div></div>`).join("");
 const acts = data.dimensions.filter(d => d.action);
 document.getElementById("prevention").innerHTML = acts.length
  ? acts.map(d => `<li class="${d.level==="vermelho"?"red":""}"><b>${esc(t("dim_"+d.id))} · ${d.score}</b><br>${esc(t("act_"+d.action))}</li>`).join("")
  : `<li>${esc(t("noActions"))}</li>`;
}

async function evaluate() {
 const body = {};
 FIELDS.forEach(([id,,kind]) => {
  const v = document.getElementById("f-"+id).value;
  body[id] = kind === "text" ? v : Number(v);
 });
 document.getElementById("error").textContent = t("waiting");
 try {
  const r = await fetch("/api/avaliar", {method:"POST", body: JSON.stringify(body)});
  const d = await r.json();
  if (!r.ok) throw new Error(d.erro || r.status);
  data = d;
  document.getElementById("error").textContent = "";
  render();
 } catch (e) {
  document.getElementById("error").textContent = t("error");
 }
}

document.querySelectorAll("[data-lang]").forEach(b => b.onclick = () => {
 lang = b.dataset.lang;
 localStorage.setItem("ara1043-lang", lang);
 render();
});
document.getElementById("evaluate").onclick = evaluate;
document.getElementById("demo").onclick = () => { buildSliders(); render(); evaluate(); };
buildSliders();
render();
fetch("/api/demo").then(r => r.json()).then(d => { data = d; render(); });
</script></body></html>
"##;
