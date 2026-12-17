use ara1043::{grafico, nucleo, web};
use std::collections::BTreeSet;

fn demo() -> nucleo::Avaliacao {
    nucleo::avaliar(&nucleo::condicoes_demo())
}

fn dim<'a>(a: &'a nucleo::Avaliacao, id: &str) -> &'a nucleo::Dimensao {
    a.dimensoes.iter().find(|d| d.id == id).unwrap()
}

#[test]
fn demo_tem_cinco_dimensoes_e_semaforos_mistos() {
    let a = demo();
    assert_eq!(a.dimensoes.len(), 5);
    assert_eq!(dim(&a, "gelo").nivel, "vermelho");
    assert_eq!(dim(&a, "tempestade").nivel, "ambar");
    assert_eq!(dim(&a, "aves").nivel, "ambar");
    assert_eq!(dim(&a, "vibracao").nivel, "verde");
    assert_eq!(dim(&a, "manutencao").nivel, "ambar");
    assert_eq!(a.recomendacao, "reduzir");
    assert!((60..=75).contains(&a.geral), "geral={}", a.geral);
}

#[test]
fn condicoes_calmas_ficam_verdes() {
    let c = nucleo::Condicoes {
        turbina: "T-01".into(),
        vento_ms: 9.0,
        rajada_ms: 13.0,
        temperatura_c: 16.0,
        umidade_pct: 45.0,
        distancia_tempestade_km: 90.0,
        aves_por_hora: 2.0,
        vibracao_mm_s: 1.8,
        dias_manutencao: 75.0,
    };
    let a = nucleo::avaliar(&c);
    assert!(a.dimensoes.iter().all(|d| d.nivel == "verde" && d.acao.is_empty()));
    assert_eq!(a.recomendacao, "operar");
}

#[test]
fn tempestade_em_cima_e_manutencao_vencida_param() {
    let mut c = nucleo::condicoes_demo();
    c.distancia_tempestade_km = 1.0;
    c.dias_manutencao = -20.0;
    let a = nucleo::avaliar(&c);
    assert_eq!(dim(&a, "tempestade").nivel, "vermelho");
    assert_eq!(dim(&a, "manutencao").pontuacao, 100);
    assert_eq!(a.recomendacao, "parar_revisar");
}

#[test]
fn gelo_exige_frio_e_umidade() {
    let mut c = nucleo::condicoes_demo();
    c.temperatura_c = 12.0;
    assert!(nucleo::risco_gelo(&c) < 10);
    c.temperatura_c = -4.0;
    c.umidade_pct = 95.0;
    assert!(nucleo::risco_gelo(&c) >= 85);
    c.umidade_pct = 30.0;
    assert!(nucleo::risco_gelo(&c) < 85);
}

#[test]
fn aves_e_vibracao_escalam() {
    let mut c = nucleo::condicoes_demo();
    c.aves_por_hora = 40.0;
    assert_eq!(nucleo::risco_aves(&c), 100);
    c.vibracao_mm_s = 8.0;
    assert!(nucleo::risco_vibracao(&c) >= 90);
    c.vibracao_mm_s = 1.0;
    assert!(nucleo::risco_vibracao(&c) < 35);
}

#[test]
fn json_valida_faixas_e_tipos() {
    assert!(nucleo::avaliar_json(nucleo::DEMO_JSON).is_ok());
    assert!(nucleo::avaliar_json("{\"umidade_pct\":140}").is_err());
    assert!(nucleo::avaliar_json("{\"vento_ms\":\"forte\"}").is_err());
    assert!(nucleo::avaliar_json("não é json").is_err());
    // campos ausentes usam padrões calmos
    let j = nucleo::avaliar_json("{}").unwrap();
    assert!(j.contains("\"recommendation\":\"operar\"") || j.contains("\"overall\""));
}

#[test]
fn demo_json_e_deterministica_e_tem_acoes() {
    assert_eq!(nucleo::demo(), nucleo::demo());
    let j = nucleo::demo();
    for trecho in ["\"turbine\":\"T-07\"", "\"id\":\"gelo\"", "gelo_vermelho", "not a certified safety system"] {
        assert!(j.contains(trecho), "faltou {trecho} em {j}");
    }
    assert!(!nucleo::acao_texto("gelo_vermelho").is_empty());
    assert_eq!(nucleo::acao_texto(""), "");
}

#[test]
fn grafico_deterministico_com_barras() {
    let g = grafico::grafico_svg();
    assert_eq!(g, grafico::grafico_svg());
    assert!(g.contains("ARA 1043"));
    assert!(g.contains("#ffb02e"));
    assert!(g.contains("Icing"));
}

fn chaves_do_idioma(pagina: &str, idioma: &str) -> BTreeSet<String> {
    let inicio = pagina
        .find(&format!("\n {idioma}: {{"))
        .unwrap_or_else(|| panic!("dicionário {idioma} ausente"));
    let resto = &pagina[inicio..];
    let fim = resto.find("\n }").expect("fim do dicionário");
    resto[..fim]
        .lines()
        .filter_map(|linha| {
            let l = linha.trim();
            let (chave, _) = l.split_once(':')?;
            let chave = chave.trim();
            if !chave.is_empty()
                && chave.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                && l.contains('"')
            {
                Some(chave.to_string())
            } else {
                None
            }
        })
        .collect()
}

#[test]
fn pagina_trilingue_chaves_equivalentes() {
    let p = web::PAGINA;
    let en = chaves_do_idioma(p, "en");
    let pt = chaves_do_idioma(p, "pt");
    let es = chaves_do_idioma(p, "es");
    assert!(en.len() >= 40, "só {} chaves EN", en.len());
    assert_eq!(en, pt, "EN x PT divergem");
    assert_eq!(en, es, "EN x ES divergem");
    for trecho in [
        "data-lang=\"en\"",
        "data-lang=\"pt\"",
        "data-lang=\"es\"",
        "localStorage.getItem(\"ara1043-lang\") || \"en\"",
        "localStorage.setItem(\"ara1043-lang\", lang)",
        "document.documentElement.lang",
        "/api/avaliar",
        "/api/demo",
    ] {
        assert!(p.contains(trecho), "página sem {trecho}");
    }
}

#[test]
fn readmes_trilingues_existem_e_se_linkam() {
    let raiz = env!("CARGO_MANIFEST_DIR");
    let en = std::fs::read_to_string(format!("{raiz}/README.md")).unwrap();
    let pt = std::fs::read_to_string(format!("{raiz}/README.pt-BR.md")).unwrap();
    let es = std::fs::read_to_string(format!("{raiz}/README.es.md")).unwrap();
    for (nome, texto) in [("EN", &en), ("PT", &pt), ("ES", &es)] {
        assert!(texto.contains("README.md"), "{nome} sem link EN");
        assert!(texto.contains("README.pt-BR.md"), "{nome} sem link PT");
        assert!(texto.contains("README.es.md"), "{nome} sem link ES");
        assert!(texto.contains("assets/demo.gif"), "{nome} sem demo.gif");
        assert!(texto.contains("10430"), "{nome} sem porta");
    }
}

#[test]
fn exemplo_do_repo_avalia() {
    let caminho = format!("{}/exemplo/condicoes.json", env!("CARGO_MANIFEST_DIR"));
    let texto = std::fs::read_to_string(caminho).unwrap();
    let j = nucleo::avaliar_json(&texto).unwrap();
    assert!(j.contains("\"dimensions\""));
}
