//! Núcleo do ARA 552 Padarias & Confeitarias: produção diária, encomendas
//! com horário, sobra/perda e itens mais vendidos.

use crate::json::Valor;

pub const VERSAO: &str = "1.0.0";
pub const SOBRA_ALERTA_PCT: f64 = 25.0;

fn r2(x: f64) -> f64 {
    (x * 100.0).round() / 100.0
}

fn texto(v: &Valor, chave: &str) -> String {
    v.get(chave)
        .and_then(|x| x.texto())
        .unwrap_or("")
        .to_string()
}

fn numero(v: &Valor, chave: &str) -> Result<f64, String> {
    v.get(chave)
        .and_then(|x| x.numero())
        .ok_or_else(|| format!("campo numérico '{chave}' ausente ou inválido"))
}

fn lista<'a>(dados: &'a Valor, chave: &str) -> Result<&'a Vec<Valor>, String> {
    dados
        .get(chave)
        .and_then(|v| v.lista())
        .ok_or_else(|| format!("campo '{chave}' precisa ser uma lista"))
}

fn obj(pares: Vec<(&str, Valor)>) -> Valor {
    Valor::Objeto(
        pares
            .into_iter()
            .map(|(k, v)| (k.to_string(), v))
            .collect(),
    )
}

#[derive(Debug, Clone)]
pub struct ItemProducao {
    pub item: String,
    pub produzido: f64,
    pub vendido: f64,
    pub preco: f64,
    pub custo: f64,
}

impl ItemProducao {
    pub fn sobra(&self) -> f64 {
        (self.produzido - self.vendido).max(0.0)
    }
    pub fn vendido_pct(&self) -> f64 {
        if self.produzido > 0.0 {
            self.vendido / self.produzido * 100.0
        } else {
            0.0
        }
    }
    pub fn receita(&self) -> f64 {
        self.vendido * self.preco
    }
    pub fn perda(&self) -> f64 {
        self.sobra() * self.custo
    }
    pub fn lucro(&self) -> f64 {
        self.receita() - self.produzido * self.custo
    }
}

pub fn ler_producao(dados: &Valor) -> Result<Vec<ItemProducao>, String> {
    let mut itens = Vec::new();
    for bruto in lista(dados, "producao")? {
        let item = ItemProducao {
            item: texto(bruto, "item"),
            produzido: numero(bruto, "produzido")?,
            vendido: numero(bruto, "vendido")?,
            preco: numero(bruto, "preco")?,
            custo: numero(bruto, "custo")?,
        };
        if item.item.is_empty() || item.produzido < 0.0 || item.vendido < 0.0 {
            return Err(format!("item de produção inválido: {}", item.item));
        }
        if item.vendido > item.produzido {
            return Err(format!(
                "'{}' vendeu mais do que produziu ({} > {})",
                item.item, item.vendido, item.produzido
            ));
        }
        itens.push(item);
    }
    Ok(itens)
}

pub fn analisar(dados: &Valor) -> Result<Valor, String> {
    let producao = ler_producao(dados)?;
    let encomendas = lista(dados, "encomendas")?;

    let mut itens_json: Vec<Valor> = producao
        .iter()
        .map(|i| {
            obj(vec![
                ("item", Valor::Texto(i.item.clone())),
                ("produzido", Valor::Num(i.produzido)),
                ("vendido", Valor::Num(i.vendido)),
                ("sobra", Valor::Num(i.sobra())),
                ("vendido_pct", Valor::Num(r2(i.vendido_pct()))),
                ("preco", Valor::Num(r2(i.preco))),
                ("receita", Valor::Num(r2(i.receita()))),
                ("perda_sobra", Valor::Num(r2(i.perda()))),
                ("lucro", Valor::Num(r2(i.lucro()))),
                (
                    "alerta_sobra",
                    Valor::Bool(100.0 - i.vendido_pct() > SOBRA_ALERTA_PCT),
                ),
            ])
        })
        .collect();
    itens_json.sort_by(|a, b| {
        let ra = a.get("receita").and_then(|v| v.numero()).unwrap_or(0.0);
        let rb = b.get("receita").and_then(|v| v.numero()).unwrap_or(0.0);
        rb.partial_cmp(&ra).unwrap_or(std::cmp::Ordering::Equal)
    });

    let mut ranking: Vec<&ItemProducao> = producao.iter().collect();
    ranking.sort_by(|a, b| b.vendido.partial_cmp(&a.vendido).unwrap());
    let mais_vendidos: Vec<Valor> = ranking
        .iter()
        .take(3)
        .map(|i| {
            obj(vec![
                ("item", Valor::Texto(i.item.clone())),
                ("vendido", Valor::Num(i.vendido)),
            ])
        })
        .collect();

    let mut pendentes: Vec<Valor> = encomendas
        .iter()
        .filter(|e| !e.get("retirado").map(|v| v.bool_()).unwrap_or(false))
        .map(|e| {
            obj(vec![
                ("cliente", Valor::Texto(texto(e, "cliente"))),
                ("item", Valor::Texto(texto(e, "item"))),
                (
                    "quantidade",
                    Valor::Num(e.get("quantidade").and_then(|v| v.numero()).unwrap_or(1.0)),
                ),
                ("horario", Valor::Texto(texto(e, "horario"))),
            ])
        })
        .collect();
    pendentes.sort_by(|a, b| texto(a, "horario").cmp(&texto(b, "horario")));
    let proxima = pendentes.first().cloned().unwrap_or(Valor::Nulo);

    let receita: f64 = producao.iter().map(|i| i.receita()).sum();
    let perda: f64 = producao.iter().map(|i| i.perda()).sum();
    let lucro: f64 = producao.iter().map(|i| i.lucro()).sum();
    let sobra_total: f64 = producao.iter().map(|i| i.sobra()).sum();

    let mut alertas: Vec<Valor> = Vec::new();
    for i in &producao {
        let sobra_pct = 100.0 - i.vendido_pct();
        if sobra_pct > SOBRA_ALERTA_PCT {
            alertas.push(Valor::Texto(format!(
                "sobra alta: {} — {:.0}% da produção não vendeu ({} un, perda de R$ {:.2})",
                i.item,
                sobra_pct,
                i.sobra() as i64,
                i.perda()
            )));
        }
    }

    Ok(obj(vec![
        ("padaria", Valor::Texto(texto(dados, "padaria"))),
        ("data", Valor::Texto(texto(dados, "data"))),
        ("producao", Valor::Lista(itens_json)),
        ("mais_vendidos", Valor::Lista(mais_vendidos)),
        (
            "encomendas",
            obj(vec![
                ("total", Valor::Num(encomendas.len() as f64)),
                ("pendentes", Valor::Lista(pendentes)),
                ("proxima", proxima),
            ]),
        ),
        ("receita_dia", Valor::Num(r2(receita))),
        ("perda_sobra_dia", Valor::Num(r2(perda))),
        ("lucro_dia", Valor::Num(r2(lucro))),
        ("sobra_total_unidades", Valor::Num(sobra_total)),
        ("alertas", Valor::Lista(alertas)),
    ]))
}
