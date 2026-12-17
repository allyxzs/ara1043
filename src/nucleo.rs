//! Núcleo: pontuação de risco preventivo de uma turbina eólica.
//!
//! Cinco dimensões (tempestade, gelo, aves, vibração e manutenção), cada
//! uma de 0 a 100, com semáforo verde (<35), âmbar (35–69) e vermelho
//! (>=70), mais ações preventivas por código (a página traduz os códigos
//! em EN/PT/ES). Heurística transparente e local: NÃO é um sistema de
//! segurança certificado nem substitui o operador/SCADA da turbina.

use crate::json::{self, Valor};
use std::collections::BTreeMap;

pub const VERSAO: &str = "1.0.0";
pub const PORTA: u16 = 10430;

#[derive(Debug, Clone, PartialEq)]
pub struct Condicoes {
    pub turbina: String,
    pub vento_ms: f64,
    pub rajada_ms: f64,
    pub temperatura_c: f64,
    pub umidade_pct: f64,
    pub distancia_tempestade_km: f64,
    pub aves_por_hora: f64,
    pub vibracao_mm_s: f64,
    pub dias_manutencao: f64,
}

impl Default for Condicoes {
    fn default() -> Self {
        Condicoes {
            turbina: "T-07".into(),
            vento_ms: 12.0,
            rajada_ms: 17.0,
            temperatura_c: 9.0,
            umidade_pct: 62.0,
            distancia_tempestade_km: 45.0,
            aves_por_hora: 4.0,
            vibracao_mm_s: 2.4,
            dias_manutencao: 42.0,
        }
    }
}

/// Demo determinística (dados fictícios fixos).
pub fn condicoes_demo() -> Condicoes {
    Condicoes {
        turbina: "T-07".into(),
        vento_ms: 18.0,
        rajada_ms: 24.0,
        temperatura_c: -1.0,
        umidade_pct: 90.0,
        distancia_tempestade_km: 14.0,
        aves_por_hora: 16.0,
        vibracao_mm_s: 3.1,
        dias_manutencao: 5.0,
    }
}

pub const DEMO_JSON: &str = "{\"turbina\":\"T-07\",\"vento_ms\":18,\"rajada_ms\":24,\
\"temperatura_c\":-1,\"umidade_pct\":90,\"distancia_tempestade_km\":14,\
\"aves_por_hora\":16,\"vibracao_mm_s\":3.1,\"dias_manutencao\":5}";

#[derive(Debug, Clone, PartialEq)]
pub struct Dimensao {
    pub id: &'static str,
    pub pontuacao: u32,
    pub nivel: &'static str, // "verde" | "ambar" | "vermelho"
    pub acao: &'static str,  // código traduzível, "" quando verde tranquilo
}

#[derive(Debug, Clone, PartialEq)]
pub struct Avaliacao {
    pub turbina: String,
    pub geral: u32,
    pub nivel: &'static str,
    pub recomendacao: &'static str, // código: operar | cautela | reduzir | parar_revisar
    pub dimensoes: Vec<Dimensao>,
}

fn clamp(v: f64, min: f64, max: f64) -> f64 {
    v.max(min).min(max)
}

fn nivel(p: u32) -> &'static str {
    if p >= 70 {
        "vermelho"
    } else if p >= 35 {
        "ambar"
    } else {
        "verde"
    }
}

/// Interpolação linear por trechos: pontos (x, y) com x crescente.
fn trechos(x: f64, pontos: &[(f64, f64)]) -> f64 {
    if x <= pontos[0].0 {
        return pontos[0].1;
    }
    for j in pontos.windows(2) {
        if x <= j[1].0 {
            let (x0, y0) = j[0];
            let (x1, y1) = j[1];
            return y0 + (y1 - y0) * (x - x0) / (x1 - x0);
        }
    }
    pontos[pontos.len() - 1].1
}

pub fn risco_tempestade(c: &Condicoes) -> u32 {
    let base = trechos(
        c.distancia_tempestade_km,
        &[(0.0, 100.0), (5.0, 85.0), (10.0, 65.0), (20.0, 40.0), (30.0, 20.0), (45.0, 5.0)],
    );
    let rajada = if c.rajada_ms > 25.0 {
        10.0
    } else if c.rajada_ms > 20.0 {
        5.0
    } else {
        0.0
    };
    let vento = if c.vento_ms > 25.0 { 10.0 } else { 0.0 };
    clamp(base + rajada + vento, 0.0, 100.0).round() as u32
}

pub fn risco_gelo(c: &Condicoes) -> u32 {
    if c.temperatura_c > 5.0 {
        return 4;
    }
    let frio = clamp((4.0 - c.temperatura_c) / 6.0, 0.0, 1.0);
    let umidade = clamp((c.umidade_pct - 50.0) / 50.0, 0.0, 1.0);
    clamp(100.0 * (0.65 * frio + 0.35 * umidade * frio.max(0.15)), 0.0, 100.0).round() as u32
}

pub fn risco_aves(c: &Condicoes) -> u32 {
    clamp(c.aves_por_hora * 3.0, 2.0, 100.0).round() as u32
}

pub fn risco_vibracao(c: &Condicoes) -> u32 {
    clamp((c.vibracao_mm_s - 1.0) * 14.0, 3.0, 100.0).round() as u32
}

pub fn risco_manutencao(c: &Condicoes) -> u32 {
    trechos(
        c.dias_manutencao,
        &[(-14.0, 100.0), (0.0, 80.0), (7.0, 60.0), (14.0, 40.0), (30.0, 20.0), (60.0, 5.0)],
    )
    .round() as u32
}

fn dimensao(id: &'static str, pontuacao: u32, acao_ambar: &'static str, acao_vermelho: &'static str) -> Dimensao {
    let n = nivel(pontuacao);
    let acao = match n {
        "vermelho" => acao_vermelho,
        "ambar" => acao_ambar,
        _ => "",
    };
    Dimensao { id, pontuacao, nivel: n, acao }
}

pub fn avaliar(c: &Condicoes) -> Avaliacao {
    let dimensoes = vec![
        dimensao("tempestade", risco_tempestade(c), "tempestade_ambar", "tempestade_vermelho"),
        dimensao("gelo", risco_gelo(c), "gelo_ambar", "gelo_vermelho"),
        dimensao("aves", risco_aves(c), "aves_ambar", "aves_vermelho"),
        dimensao("vibracao", risco_vibracao(c), "vibracao_ambar", "vibracao_vermelho"),
        dimensao("manutencao", risco_manutencao(c), "manutencao_ambar", "manutencao_vermelho"),
    ];
    let pesos = [0.25, 0.20, 0.15, 0.20, 0.20];
    let media: f64 = dimensoes
        .iter()
        .zip(pesos.iter())
        .map(|(d, p)| d.pontuacao as f64 * p)
        .sum();
    let maior = dimensoes.iter().map(|d| d.pontuacao).max().unwrap_or(0) as f64;
    // O pior risco manda: o geral nunca fica muito abaixo dele.
    let geral = clamp(media.max(maior * 0.85), 0.0, 100.0).round() as u32;
    let recomendacao = if maior >= 85.0 || geral >= 80 {
        "parar_revisar"
    } else if maior >= 70.0 {
        "reduzir"
    } else if geral >= 35 {
        "cautela"
    } else {
        "operar"
    };
    Avaliacao {
        turbina: c.turbina.clone(),
        geral,
        nivel: nivel(geral),
        recomendacao,
        dimensoes,
    }
}

fn numero(mapa: &BTreeMap<String, Valor>, chave: &str, padrao: f64) -> Result<f64, String> {
    match mapa.get(chave) {
        None => Ok(padrao),
        Some(Valor::Numero(n)) => Ok(*n),
        Some(_) => Err(format!("field {chave} must be a number")),
    }
}

pub fn condicoes_de_json(texto: &str) -> Result<Condicoes, String> {
    let mapa = json::parse_objeto(texto.trim())?;
    let d = Condicoes::default();
    let turbina = match mapa.get("turbina") {
        None => d.turbina.clone(),
        Some(Valor::Texto(t)) if !t.trim().is_empty() => t.trim().to_string(),
        Some(_) => return Err("field turbina must be a non-empty string".into()),
    };
    let c = Condicoes {
        turbina,
        vento_ms: numero(&mapa, "vento_ms", d.vento_ms)?,
        rajada_ms: numero(&mapa, "rajada_ms", d.rajada_ms)?,
        temperatura_c: numero(&mapa, "temperatura_c", d.temperatura_c)?,
        umidade_pct: numero(&mapa, "umidade_pct", d.umidade_pct)?,
        distancia_tempestade_km: numero(&mapa, "distancia_tempestade_km", d.distancia_tempestade_km)?,
        aves_por_hora: numero(&mapa, "aves_por_hora", d.aves_por_hora)?,
        vibracao_mm_s: numero(&mapa, "vibracao_mm_s", d.vibracao_mm_s)?,
        dias_manutencao: numero(&mapa, "dias_manutencao", d.dias_manutencao)?,
    };
    validar(&c)?;
    Ok(c)
}

pub fn validar(c: &Condicoes) -> Result<(), String> {
    let faixas = [
        ("vento_ms", c.vento_ms, 0.0, 60.0),
        ("rajada_ms", c.rajada_ms, 0.0, 80.0),
        ("temperatura_c", c.temperatura_c, -40.0, 50.0),
        ("umidade_pct", c.umidade_pct, 0.0, 100.0),
        ("distancia_tempestade_km", c.distancia_tempestade_km, 0.0, 500.0),
        ("aves_por_hora", c.aves_por_hora, 0.0, 500.0),
        ("vibracao_mm_s", c.vibracao_mm_s, 0.0, 30.0),
        ("dias_manutencao", c.dias_manutencao, -365.0, 730.0),
    ];
    for (nome, v, min, max) in faixas {
        if !v.is_finite() || v < min || v > max {
            return Err(format!("field {nome} out of range [{min}, {max}]: {v}"));
        }
    }
    Ok(())
}

/// Texto (EN) de cada código de ação — CLI/demo; a página traduz.
pub fn acao_texto(codigo: &str) -> &'static str {
    match codigo {
        "tempestade_ambar" => "Storm nearby: watch lightning radar, secure loose gear, brief the crew.",
        "tempestade_vermelho" => "Storm overhead: keep people off the tower and follow the site lightning procedure.",
        "gelo_ambar" => "Icing possible: check blade sensors/cameras and watch power-curve deviation.",
        "gelo_vermelho" => "High icing risk: consider stopping the rotor per site procedure; ice throw hazard zone.",
        "aves_ambar" => "Bird activity rising: increase observation and log species and flight height.",
        "aves_vermelho" => "Heavy bird passage: apply the site curtailment rule for protected species.",
        "vibracao_ambar" => "Vibration elevated: schedule drivetrain inspection and trend the sensor.",
        "vibracao_vermelho" => "Vibration high: reduce load and inspect before returning to full operation.",
        "manutencao_ambar" => "Maintenance due soon: book the crew, parts and weather window now.",
        "manutencao_vermelho" => "Maintenance overdue/imminent: do not defer; plan the stop and lockout.",
        _ => "",
    }
}

pub fn avaliacao_json(a: &Avaliacao) -> String {
    let dims: Vec<String> = a
        .dimensoes
        .iter()
        .map(|d| {
            format!(
                "{{\"id\":{},\"score\":{},\"level\":{},\"action\":{},\"action_text\":{}}}",
                json::texto(d.id),
                d.pontuacao,
                json::texto(d.nivel),
                json::texto(d.acao),
                json::texto(acao_texto(d.acao))
            )
        })
        .collect();
    format!(
        "{{\"turbine\":{},\"overall\":{},\"level\":{},\"recommendation\":{},\"dimensions\":[{}],\
         \"note\":\"Heuristic prevention aid only - not a certified safety system; the operator decides.\"}}",
        json::texto(&a.turbina),
        a.geral,
        json::texto(a.nivel),
        json::texto(a.recomendacao),
        dims.join(",")
    )
}

pub fn demo() -> String {
    avaliacao_json(&avaliar(&condicoes_demo()))
}

pub fn avaliar_json(texto: &str) -> Result<String, String> {
    Ok(avaliacao_json(&avaliar(&condicoes_de_json(texto)?)))
}
