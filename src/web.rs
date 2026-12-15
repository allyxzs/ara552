//! UI-objeto do ARA 552: vitrine de doces de vidro, com bandejas e
//! plaquinhas de preço. Servidor HTTP mínimo só com stdlib, só 127.0.0.1.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::exemplo::demo;
use crate::json::{analisar_json, Valor};
use crate::nucleo::{analisar, VERSAO};

pub const PORTA_PADRAO: u16 = 5520;

pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 552 — Padarias &amp; Confeitarias · vitrine</title>
<style>
*{box-sizing:border-box}
body{margin:0;font-family:Georgia,'Times New Roman',serif;color:#6b3a2a;
background:repeating-linear-gradient(0deg,#f3e2cf 0 46px,#ecd7bd 46px 48px);
min-height:100vh;padding:26px 14px 44px}
h1{text-align:center;margin:0;font-size:30px;letter-spacing:2px}
.sub{text-align:center;margin:6px 0 20px;font-style:italic;color:#96684f}
.vitrine{max-width:980px;margin:0 auto;background:linear-gradient(160deg,#fffaf2,#fdeeda);
border:10px solid #8a5a3b;border-radius:18px 18px 8px 8px;padding:22px 26px 26px;
box-shadow:inset 0 0 0 4px #d9b48c,0 18px 42px rgba(107,58,42,.35);position:relative}
.vitrine:before{content:"";position:absolute;inset:0;border-radius:8px;pointer-events:none;
background:linear-gradient(115deg,transparent 30%,rgba(255,255,255,.45) 42%,transparent 55%)}
.toldo{max-width:980px;margin:0 auto;height:34px;border-radius:18px 18px 0 0;
background:repeating-linear-gradient(90deg,#b3402e 0 54px,#fdf6ec 54px 108px);
border:4px solid #8a5a3b;border-bottom:none}
.prateleira{border-bottom:8px solid #c99a68;padding:14px 4px 16px;margin-bottom:8px;
background:linear-gradient(rgba(255,255,255,.0),rgba(201,154,104,.14))}
.bandejas{display:grid;grid-template-columns:repeat(auto-fit,minmax(190px,1fr));gap:18px}
.bandeja{text-align:center}
.doces{display:flex;justify-content:center;gap:5px;flex-wrap:wrap;min-height:44px;align-items:flex-end}
.doce{width:26px;height:22px;border-radius:50% 50% 42% 42%;border:2px solid rgba(107,58,42,.35)}
.plaquinha{display:inline-block;background:#fffdf6;border:1.5px solid #b98a5e;border-radius:3px;
padding:4px 12px;margin-top:8px;transform:rotate(-1.2deg);box-shadow:2px 2px 0 rgba(107,58,42,.18);
font-size:15px}
.plaquinha b{display:block;font-size:17px}
.plaquinha small{color:#96684f}
.plaquinha.alerta{border-color:#b3402e;color:#b3402e}
.colunas{display:grid;grid-template-columns:1fr 1fr;gap:30px;margin-top:10px}
@media(max-width:760px){.colunas{grid-template-columns:1fr}}
h2{font-size:18px;letter-spacing:2px;margin:8px 0 10px}
.linha{display:flex;justify-content:space-between;gap:12px;padding:6px 2px;
border-bottom:1px dashed #d9b48c;font-size:15px}
.cartaozinho{background:#fffdf6;border:1.5px solid #b98a5e;border-radius:4px;padding:8px 12px;
margin-bottom:9px;box-shadow:2px 2px 0 rgba(107,58,42,.15)}
.cartaozinho .hora{font-weight:bold;color:#b3402e}
textarea{width:100%;height:150px;margin-top:16px;background:#fffdf6;color:#6b3a2a;
border:1.5px dashed #b98a5e;border-radius:4px;padding:10px;font:13px/1.5 monospace}
button{font:inherit;font-size:15px;margin-top:10px;padding:8px 20px;cursor:pointer;
background:#b3402e;color:#fdf6ec;border:2px solid #8c2f20;border-radius:20px;font-weight:bold}
.erro{color:#b3402e}
</style></head><body>
<h1>ARA 552 · PADARIAS &amp; CONFEITARIAS</h1>
<p class="sub">a vitrine do dia: produção, sobra, encomendas e os mais vendidos — só nesta máquina</p>
<div class="toldo"></div>
<div class="vitrine">
  <div class="prateleira"><div class="bandejas" id="bandejas">arrumando a vitrine…</div></div>
  <div class="colunas">
    <section>
      <h2>ENCOMENDAS DE HOJE</h2>
      <div id="encomendas"></div>
    </section>
    <section>
      <h2>FECHAMENTO DO DIA</h2>
      <div id="fechamento"></div>
      <div id="alertas"></div>
    </section>
  </div>
  <textarea id="entrada" aria-label="JSON da padaria"></textarea>
  <button id="analisar">Rearrumar a vitrine</button>
  <p id="erro" class="erro"></p>
</div>
<script>
const fmt = v => "R$ " + Number(v).toFixed(2).replace(".", ",");
const CORES = ["#e8a2b4","#a05a2c","#f2c14e","#8a4b2a","#d96c4f","#f7e3b0","#b3402e"];
function desenhar(r) {
  document.getElementById("bandejas").innerHTML = r.producao.map((i, idx) => {
    const n = Math.max(2, Math.min(10, Math.round(i.vendido_pct / 12)));
    const doces = Array.from({length: n}, (_, k) =>
      `<span class="doce" style="background:${CORES[(idx + k) % CORES.length]}"></span>`).join("");
    return `<div class="bandeja"><div class="doces">${doces}</div>` +
      `<span class="plaquinha ${i.alerta_sobra ? "alerta" : ""}"><b>${i.item}</b>${fmt(i.preco)}` +
      `<small> · ${i.vendido}/${i.produzido} vendidos · sobra ${i.sobra}</small></span></div>`;
  }).join("");
  document.getElementById("encomendas").innerHTML =
    r.encomendas.pendentes.map(e =>
      `<div class="cartaozinho"><span class="hora">${e.horario}</span> · <b>${e.cliente}</b><br>${e.quantidade}× ${e.item}</div>`).join("") ||
    "<p>nenhuma encomenda pendente 🎉</p>";
  document.getElementById("fechamento").innerHTML =
    `<div class="linha"><span>receita do dia</span><b>${fmt(r.receita_dia)}</b></div>` +
    `<div class="linha"><span>perda com sobra</span><b>${fmt(r.perda_sobra_dia)}</b></div>` +
    `<div class="linha"><span>lucro do dia</span><b>${fmt(r.lucro_dia)}</b></div>` +
    `<div class="linha"><span>sobra total</span><b>${r.sobra_total_unidades} unidades</b></div>` +
    `<div class="linha"><span>mais vendidos</span><span>${r.mais_vendidos.map(m => m.item + " (" + m.vendido + ")").join(" · ")}</span></div>`;
  document.getElementById("alertas").innerHTML = r.alertas.map(a =>
    `<div class="linha" style="color:#b3402e"><span>⚠ ${a}</span></div>`).join("");
}
fetch("/api/demo").then(r => r.json()).then(d => {
  document.getElementById("entrada").value = JSON.stringify(d.dados, null, 2);
  desenhar(d.resumo);
});
document.getElementById("analisar").onclick = async () => {
  const erro = document.getElementById("erro");
  try {
    const dados = JSON.parse(document.getElementById("entrada").value);
    const r = await fetch("/api/analisar", {method: "POST",
      headers: {"Content-Type": "application/json"}, body: JSON.stringify(dados)});
    const corpo = await r.json();
    if (!r.ok) throw new Error(corpo.erro || "erro");
    erro.textContent = "";
    desenhar(corpo);
  } catch (e) { erro.textContent = "Não deu para arrumar: " + e.message; }
};
</script></body></html>
"##;

fn responder(stream: &mut TcpStream, codigo: u16, tipo: &str, corpo: &str) {
    let status = match codigo {
        200 => "200 OK",
        400 => "400 Bad Request",
        _ => "404 Not Found",
    };
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = stream.write_all(resposta.as_bytes());
}

fn json_erro(mensagem: &str) -> String {
    Valor::Objeto(vec![(
        "erro".to_string(),
        Valor::Texto(mensagem.to_string()),
    )])
    .serializar()
}

fn atender(mut stream: TcpStream) {
    let mut buffer = Vec::new();
    let mut pedaco = [0u8; 4096];
    let mut cabecalho_fim = None;
    loop {
        match stream.read(&mut pedaco) {
            Ok(0) => break,
            Ok(n) => {
                buffer.extend_from_slice(&pedaco[..n]);
                if cabecalho_fim.is_none() {
                    cabecalho_fim = buffer
                        .windows(4)
                        .position(|j| j == b"\r\n\r\n")
                        .map(|p| p + 4);
                }
                if let Some(fim) = cabecalho_fim {
                    let cabecalho = String::from_utf8_lossy(&buffer[..fim]).to_lowercase();
                    let tamanho: usize = cabecalho
                        .lines()
                        .find_map(|l| l.strip_prefix("content-length:"))
                        .and_then(|v| v.trim().parse().ok())
                        .unwrap_or(0);
                    if buffer.len() >= fim + tamanho || tamanho > 1_000_000 {
                        break;
                    }
                }
                if buffer.len() > 1_100_000 {
                    break;
                }
            }
            Err(_) => return,
        }
    }
    let texto = String::from_utf8_lossy(&buffer).to_string();
    let mut partes = texto.splitn(2, "\r\n\r\n");
    let cabecalho = partes.next().unwrap_or("");
    let corpo = partes.next().unwrap_or("");
    let mut linha = cabecalho.lines().next().unwrap_or("").split_whitespace();
    let metodo = linha.next().unwrap_or("");
    let caminho = linha.next().unwrap_or("/");

    match (metodo, caminho) {
        ("GET", "/") => responder(&mut stream, 200, "text/html; charset=utf-8", PAGINA),
        ("GET", "/api/health") => {
            let corpo = Valor::Objeto(vec![
                ("ok".to_string(), Valor::Bool(true)),
                ("agente".to_string(), Valor::Texto("ara552".into())),
                ("porta".to_string(), Valor::Num(PORTA_PADRAO as f64)),
                ("versao".to_string(), Valor::Texto(VERSAO.into())),
            ])
            .serializar();
            responder(&mut stream, 200, "application/json; charset=utf-8", &corpo);
        }
        ("GET", "/api/demo") => responder(
            &mut stream,
            200,
            "application/json; charset=utf-8",
            &demo().serializar(),
        ),
        ("POST", "/api/analisar") => {
            let resultado = if corpo.trim().is_empty() || corpo.trim() == "{}" {
                analisar(&crate::exemplo::dados_demo())
            } else {
                analisar_json(corpo).and_then(|dados| analisar(&dados))
            };
            match resultado {
                Ok(resumo) => responder(
                    &mut stream,
                    200,
                    "application/json; charset=utf-8",
                    &resumo.serializar(),
                ),
                Err(e) => responder(
                    &mut stream,
                    400,
                    "application/json; charset=utf-8",
                    &json_erro(&e),
                ),
            }
        }
        _ => responder(
            &mut stream,
            404,
            "application/json; charset=utf-8",
            &json_erro("rota não encontrada"),
        ),
    }
}

pub fn atender_listener(listener: TcpListener) {
    for stream in listener.incoming() {
        if let Ok(stream) = stream {
            std::thread::spawn(move || atender(stream));
        }
    }
}

pub fn servir(porta: u16) {
    let listener = TcpListener::bind(("127.0.0.1", porta))
        .unwrap_or_else(|e| panic!("não consegui escutar em 127.0.0.1:{porta}: {e}"));
    println!("ARA 552 Padarias & Confeitarias em http://127.0.0.1:{porta} (Ctrl+C para parar)");
    atender_listener(listener);
}
