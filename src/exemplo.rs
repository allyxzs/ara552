//! Dados fictícios fixos da demonstração (determinísticos, offline).

use crate::json::{analisar_json, Valor};
use crate::nucleo::analisar;

pub const DEMO_JSON: &str = r#"{
  "padaria": "Padaria Trigo Dourado (fictícia)",
  "data": "2026-12-15",
  "producao": [
    {"item": "Pão francês", "produzido": 600, "vendido": 548, "preco": 0.9, "custo": 0.35},
    {"item": "Pão de queijo", "produzido": 300, "vendido": 291, "preco": 3.5, "custo": 1.2},
    {"item": "Brigadeiro", "produzido": 240, "vendido": 228, "preco": 4.5, "custo": 1.4},
    {"item": "Sonho de creme", "produzido": 90, "vendido": 63, "preco": 7.0, "custo": 2.8},
    {"item": "Bolo de cenoura (fatia)", "produzido": 80, "vendido": 73, "preco": 9.0, "custo": 3.2},
    {"item": "Croissant", "produzido": 60, "vendido": 41, "preco": 11.0, "custo": 4.6},
    {"item": "Torta de limão (fatia)", "produzido": 48, "vendido": 30, "preco": 12.0, "custo": 5.1}
  ],
  "encomendas": [
    {"cliente": "Pedro", "item": "100 pães franceses", "quantidade": 100, "horario": "08:00", "retirado": true},
    {"cliente": "Maria", "item": "Bolo de aniversário 2 kg", "quantidade": 1, "horario": "10:00", "retirado": false},
    {"cliente": "Lúcia", "item": "Bolo de chocolate", "quantidade": 1, "horario": "11:15", "retirado": false},
    {"cliente": "João", "item": "Brigadeiros para festa", "quantidade": 50, "horario": "14:30", "retirado": false},
    {"cliente": "Ana", "item": "Torta de morango", "quantidade": 1, "horario": "16:00", "retirado": false}
  ]
}"#;

pub fn dados_demo() -> Valor {
    analisar_json(DEMO_JSON).expect("demo interna é JSON válido")
}

pub fn demo() -> Valor {
    let dados = dados_demo();
    let resumo = analisar(&dados).expect("demo interna analisa");
    Valor::Objeto(vec![
        ("dados".to_string(), dados),
        ("resumo".to_string(), resumo),
    ])
}
