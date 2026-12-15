//! CLI do ARA 552 Padarias & Confeitarias.

use std::process::ExitCode;

use ara552::exemplo::demo;
use ara552::grafico::grafico_svg;
use ara552::json::analisar_json;
use ara552::nucleo::{analisar, VERSAO};
use ara552::web::{servir, PORTA_PADRAO};

fn imprimir_json_serializado(texto: &str) {
    // imprime com indentação simples a partir do JSON compacto
    let mut nivel = 0usize;
    let mut em_texto = false;
    let mut escapado = false;
    let mut saida = String::new();
    for c in texto.chars() {
        if em_texto {
            saida.push(c);
            if escapado {
                escapado = false;
            } else if c == '\\' {
                escapado = true;
            } else if c == '"' {
                em_texto = false;
            }
            continue;
        }
        match c {
            '"' => {
                em_texto = true;
                saida.push(c);
            }
            '{' | '[' => {
                nivel += 1;
                saida.push(c);
                saida.push('\n');
                saida.push_str(&"  ".repeat(nivel));
            }
            '}' | ']' => {
                nivel -= 1;
                saida.push('\n');
                saida.push_str(&"  ".repeat(nivel));
                saida.push(c);
            }
            ',' => {
                saida.push(c);
                saida.push('\n');
                saida.push_str(&"  ".repeat(nivel));
            }
            ':' => saida.push_str(": "),
            outro => saida.push(outro),
        }
    }
    println!("{saida}");
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("demo");
    let resultado: Result<(), String> = (|| {
        match comando {
            "--version" | "-V" => println!("ara552 {VERSAO}"),
            "demo" => {
                let d = demo();
                let resumo = d.get("resumo").cloned().unwrap();
                imprimir_json_serializado(&resumo.serializar());
            }
            "analisar" => {
                let caminho = args
                    .get(1)
                    .ok_or("uso: ara552 analisar <arquivo.json>")?;
                let conteudo = std::fs::read_to_string(caminho)
                    .map_err(|e| format!("não li {caminho}: {e}"))?;
                let dados = analisar_json(&conteudo)?;
                let resumo = analisar(&dados)?;
                imprimir_json_serializado(&resumo.serializar());
            }
            "grafico" => {
                let caminho = args
                    .get(1)
                    .map(|s| s.as_str())
                    .unwrap_or("assets/grafico.svg");
                std::fs::write(caminho, grafico_svg(None))
                    .map_err(|e| format!("não gravei {caminho}: {e}"))?;
                println!("gráfico gravado em {caminho}");
            }
            "serve" => {
                let porta = args
                    .iter()
                    .position(|a| a == "--porta")
                    .and_then(|i| args.get(i + 1))
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(PORTA_PADRAO);
                servir(porta);
            }
            outro => {
                return Err(format!(
                    "comando desconhecido '{outro}' (use demo, analisar, grafico, serve ou --version)"
                ));
            }
        }
        Ok(())
    })();
    match resultado {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("erro: {e}");
            ExitCode::FAILURE
        }
    }
}
