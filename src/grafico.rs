//! Gráfico SVG gerado pelo próprio código: unidades vendidas x sobra.

use crate::exemplo::dados_demo;
use crate::json::{escapar, Valor};
use crate::nucleo::ler_producao;

pub fn grafico_svg(dados: Option<&Valor>) -> String {
    let padrao = dados_demo();
    let dados = dados.unwrap_or(&padrao);
    let mut itens = ler_producao(dados).unwrap_or_default();
    itens.sort_by(|a, b| b.vendido.partial_cmp(&a.vendido).unwrap());
    let largura = 760;
    let altura = 76 + 36 * itens.len();
    let maximo = itens.iter().map(|i| i.produzido).fold(1.0f64, f64::max);
    let mut linhas = vec![
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{largura}\" height=\"{altura}\" viewBox=\"0 0 {largura} {altura}\">"
        ),
        "<rect width=\"100%\" height=\"100%\" fill=\"#fdf6ec\"/>".to_string(),
        "<text x=\"24\" y=\"34\" font-family=\"Georgia,serif\" font-size=\"20\" fill=\"#6b3a2a\">Produção do dia: vendido (marrom) e sobra (rosa)</text>".to_string(),
    ];
    for (idx, item) in itens.iter().enumerate() {
        let y = 54 + idx * 36;
        let vendido = 340.0 * item.vendido / maximo;
        let sobra = 340.0 * item.sobra() / maximo;
        linhas.push(format!(
            "<text x=\"24\" y=\"{}\" font-family=\"Georgia,serif\" font-size=\"14\" fill=\"#6b3a2a\">{}</text>",
            y + 16,
            escapar(&item.item)
        ));
        linhas.push(format!(
            "<rect x=\"270\" y=\"{y}\" width=\"{vendido:.1}\" height=\"20\" fill=\"#a05a2c\"/>"
        ));
        if sobra > 0.5 {
            linhas.push(format!(
                "<rect x=\"{:.1}\" y=\"{y}\" width=\"{sobra:.1}\" height=\"20\" fill=\"#e8a2b4\"/>",
                270.0 + vendido
            ));
        }
        linhas.push(format!(
            "<text x=\"{:.1}\" y=\"{}\" font-family=\"Georgia,serif\" font-size=\"14\" fill=\"#6b3a2a\">{} vendidos · {} sobra</text>",
            278.0 + vendido + sobra,
            y + 16,
            item.vendido as i64,
            item.sobra() as i64
        ));
    }
    linhas.push("</svg>".to_string());
    linhas.join("\n") + "\n"
}
