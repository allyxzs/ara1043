//! ARA 1043 — Wind Energy Guardian (CLI + local server 127.0.0.1:10430).

use ara1043::{grafico, json, nucleo, web};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::ExitCode;

const AJUDA: &str = "\
ARA 1043 Wind Energy Guardian — protects turbines, prevents risk.

Usage: ara1043 <command> [options]

Commands:
  demo                          offline deterministic demo (fictional data)
  avaliar FILE.json             risk matrix + preventive actions (JSON)
                                fields: turbina, vento_ms, rajada_ms,
                                temperatura_c, umidade_pct,
                                distancia_tempestade_km, aves_por_hora,
                                vibracao_mm_s, dias_manutencao
  grafico [FILE]                writes assets/grafico.svg (or given path)
  serve [--porta N]             web UI at 127.0.0.1:10430 (EN/PT/ES)
  --version / --help

Heuristic prevention aid only: not a certified safety system and no
substitute for the turbine operator, SCADA alarms or site procedures.
Demo, tests and CI are 100% offline; nothing leaves the machine.
";

fn opcao(args: &[String], nome: &str) -> Option<String> {
    args.windows(2).find(|j| j[0] == nome).map(|j| j[1].clone())
}

fn responder(fluxo: &mut TcpStream, status: &str, tipo: &str, corpo: &str) {
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = fluxo.write_all(resposta.as_bytes());
}

fn atender(mut fluxo: TcpStream) {
    let mut buf = [0u8; 65536];
    let lidos = fluxo.read(&mut buf).unwrap_or(0);
    let pedido = String::from_utf8_lossy(&buf[..lidos]).to_string();
    let mut partes = pedido.splitn(2, "\r\n\r\n");
    let cabecalho = partes.next().unwrap_or("");
    let corpo = partes.next().unwrap_or("").to_string();
    let mut linha = cabecalho.split_whitespace();
    let (metodo, caminho) = (linha.next().unwrap_or(""), linha.next().unwrap_or(""));
    match (metodo, caminho) {
        ("GET", "/") => responder(&mut fluxo, "200 OK", "text/html; charset=utf-8", web::PAGINA),
        ("GET", "/api/health") => responder(
            &mut fluxo,
            "200 OK",
            "application/json; charset=utf-8",
            "{\"ok\":true,\"agente\":\"ara1043\",\"porta\":10430}",
        ),
        ("GET", "/api/demo") => {
            responder(&mut fluxo, "200 OK", "application/json; charset=utf-8", &nucleo::demo())
        }
        ("POST", "/api/avaliar") => match nucleo::avaliar_json(&corpo) {
            Ok(j) => responder(&mut fluxo, "200 OK", "application/json; charset=utf-8", &j),
            Err(e) => responder(
                &mut fluxo,
                "400 Bad Request",
                "application/json; charset=utf-8",
                &format!("{{\"erro\":{}}}", json::texto(&e)),
            ),
        },
        _ => responder(
            &mut fluxo,
            "404 Not Found",
            "application/json; charset=utf-8",
            "{\"erro\":\"route not found\"}",
        ),
    }
}

fn servir(porta: u16) -> Result<(), String> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))
        .map_err(|e| format!("could not open 127.0.0.1:{porta}: {e}"))?;
    println!("ARA 1043 Wind Energy Guardian at http://127.0.0.1:{porta} (Ctrl+C to stop)");
    for fluxo in ouvinte.incoming() {
        if let Ok(fluxo) = fluxo {
            std::thread::spawn(move || atender(fluxo));
        }
    }
    Ok(())
}

fn executar(args: &[String]) -> Result<(), String> {
    let comando = args.first().map(|s| s.as_str()).unwrap_or("--help");
    let resto = &args[1.min(args.len())..];
    match comando {
        "--help" | "-h" | "help" => {
            print!("{AJUDA}");
            Ok(())
        }
        "--version" | "version" => {
            println!("ara1043 {}", nucleo::VERSAO);
            Ok(())
        }
        "demo" => {
            println!("{}", nucleo::demo());
            Ok(())
        }
        "avaliar" => {
            let caminho = resto.first().ok_or("give the conditions .json file")?;
            let texto = std::fs::read_to_string(caminho)
                .map_err(|e| format!("could not read {caminho}: {e}"))?;
            println!("{}", nucleo::avaliar_json(&texto)?);
            Ok(())
        }
        "grafico" => {
            let destino = resto.first().map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            if let Some(pai) = std::path::Path::new(destino).parent() {
                if !pai.as_os_str().is_empty() {
                    std::fs::create_dir_all(pai).map_err(|e| e.to_string())?;
                }
            }
            std::fs::write(destino, grafico::grafico_svg()).map_err(|e| e.to_string())?;
            println!("chart at {destino}");
            Ok(())
        }
        "serve" => {
            let porta: u16 = opcao(resto, "--porta")
                .and_then(|p| p.parse().ok())
                .unwrap_or(nucleo::PORTA);
            servir(porta)
        }
        outro => Err(format!("unknown command: {outro}\n\n{AJUDA}")),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match executar(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(1)
        }
    }
}
