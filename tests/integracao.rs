use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use ara552::exemplo::{dados_demo, demo, DEMO_JSON};
use ara552::grafico::grafico_svg;
use ara552::json::{analisar_json, Valor};
use ara552::nucleo::analisar;
use ara552::web::atender_listener;

fn num(v: &Valor, chave: &str) -> f64 {
    v.get(chave).and_then(|x| x.numero()).unwrap()
}

#[test]
fn producao_sobra_e_perda() {
    let resumo = analisar(&dados_demo()).unwrap();
    let itens = resumo.get("producao").unwrap().lista().unwrap();
    let pao = itens
        .iter()
        .find(|i| i.get("item").unwrap().texto() == Some("Pão francês"))
        .unwrap();
    assert_eq!(num(pao, "sobra"), 52.0);
    assert_eq!(num(pao, "receita"), 493.2);
    assert_eq!(num(pao, "perda_sobra"), 18.2);
    let torta = itens
        .iter()
        .find(|i| i.get("item").unwrap().texto().unwrap().contains("Torta"))
        .unwrap();
    assert_eq!(torta.get("alerta_sobra"), Some(&Valor::Bool(true)));
}

#[test]
fn fechamento_do_dia() {
    let resumo = analisar(&dados_demo()).unwrap();
    assert_eq!(num(&resumo, "receita_dia"), 4446.7);
    assert_eq!(num(&resumo, "perda_sobra_dia"), 323.0);
    assert_eq!(num(&resumo, "sobra_total_unidades"), 144.0);
    let alertas = resumo.get("alertas").unwrap().lista().unwrap();
    assert_eq!(alertas.len(), 3);
}

#[test]
fn mais_vendidos_e_encomendas() {
    let resumo = analisar(&dados_demo()).unwrap();
    let ranking = resumo.get("mais_vendidos").unwrap().lista().unwrap();
    assert_eq!(
        ranking[0].get("item").unwrap().texto(),
        Some("Pão francês")
    );
    assert_eq!(num(&ranking[0], "vendido"), 548.0);
    let encomendas = resumo.get("encomendas").unwrap();
    let pendentes = encomendas.get("pendentes").unwrap().lista().unwrap();
    assert_eq!(pendentes.len(), 4);
    assert_eq!(
        pendentes[0].get("cliente").unwrap().texto(),
        Some("Maria")
    );
    assert_eq!(
        encomendas
            .get("proxima")
            .unwrap()
            .get("horario")
            .unwrap()
            .texto(),
        Some("10:00")
    );
}

#[test]
fn vendido_maior_que_produzido_e_erro() {
    let dados = analisar_json(
        r#"{"producao":[{"item":"X","produzido":10,"vendido":11,"preco":1,"custo":1}],"encomendas":[]}"#,
    )
    .unwrap();
    assert!(analisar(&dados).is_err());
}

#[test]
fn demo_e_grafico_deterministicos() {
    assert_eq!(demo().serializar(), demo().serializar());
    assert_eq!(grafico_svg(None), grafico_svg(None));
    assert!(grafico_svg(None).contains("Pão francês"));
    assert!(analisar_json(DEMO_JSON).is_ok());
}

fn requisicao(porta: u16, pedido: &str) -> String {
    let mut stream = TcpStream::connect(("127.0.0.1", porta)).unwrap();
    stream.write_all(pedido.as_bytes()).unwrap();
    let mut resposta = String::new();
    stream.read_to_string(&mut resposta).unwrap();
    resposta
}

#[test]
fn servidor_health_demo_post_pagina() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let porta = listener.local_addr().unwrap().port();
    std::thread::spawn(move || atender_listener(listener));

    let health = requisicao(porta, "GET /api/health HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(health.contains("\"agente\":\"ara552\""), "{health}");
    assert!(health.contains("\"porta\":5520.0"), "{health}");

    let demo_resp = requisicao(porta, "GET /api/demo HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(demo_resp.contains("Pão francês"), "{demo_resp}");

    let pagina = requisicao(porta, "GET / HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(pagina.contains("ENCOMENDAS DE HOJE"), "{pagina}");

    let corpo = DEMO_JSON;
    let post = requisicao(
        porta,
        &format!(
            "POST /api/analisar HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            corpo.len(),
            corpo
        ),
    );
    assert!(post.contains("\"receita_dia\":4446.7"), "{post}");
}
