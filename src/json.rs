//! JSON mínimo só com stdlib: parser recursivo + serialização.
//! Suficiente para os dados do domínio (objetos, listas, textos, números).

#[derive(Debug, Clone, PartialEq)]
pub enum Valor {
    Nulo,
    Bool(bool),
    Num(f64),
    Texto(String),
    Lista(Vec<Valor>),
    Objeto(Vec<(String, Valor)>),
}

impl Valor {
    pub fn get(&self, chave: &str) -> Option<&Valor> {
        match self {
            Valor::Objeto(pares) => pares.iter().find(|(k, _)| k == chave).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn texto(&self) -> Option<&str> {
        match self {
            Valor::Texto(s) => Some(s),
            _ => None,
        }
    }
    pub fn numero(&self) -> Option<f64> {
        match self {
            Valor::Num(n) => Some(*n),
            _ => None,
        }
    }
    pub fn lista(&self) -> Option<&Vec<Valor>> {
        match self {
            Valor::Lista(l) => Some(l),
            _ => None,
        }
    }
    pub fn bool_(&self) -> bool {
        matches!(self, Valor::Bool(true))
    }
}

pub fn escapar(s: &str) -> String {
    let mut saida = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => saida.push_str("\\\""),
            '\\' => saida.push_str("\\\\"),
            '\n' => saida.push_str("\\n"),
            '\r' => saida.push_str("\\r"),
            '\t' => saida.push_str("\\t"),
            c if (c as u32) < 0x20 => saida.push_str(&format!("\\u{:04x}", c as u32)),
            c => saida.push(c),
        }
    }
    saida
}

fn fmt_numero(n: f64) -> String {
    if n == n.trunc() && n.abs() < 1e15 {
        format!("{:.1}", n)
    } else {
        let s = format!("{:.4}", n);
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

impl Valor {
    pub fn serializar(&self) -> String {
        match self {
            Valor::Nulo => "null".to_string(),
            Valor::Bool(b) => b.to_string(),
            Valor::Num(n) => fmt_numero(*n),
            Valor::Texto(s) => format!("\"{}\"", escapar(s)),
            Valor::Lista(l) => {
                let itens: Vec<String> = l.iter().map(|v| v.serializar()).collect();
                format!("[{}]", itens.join(","))
            }
            Valor::Objeto(pares) => {
                let itens: Vec<String> = pares
                    .iter()
                    .map(|(k, v)| format!("\"{}\":{}", escapar(k), v.serializar()))
                    .collect();
                format!("{{{}}}", itens.join(","))
            }
        }
    }
}

struct Parser<'a> {
    chars: Vec<char>,
    pos: usize,
    _origem: &'a str,
}

impl<'a> Parser<'a> {
    fn espiar(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }
    fn avancar(&mut self) -> Option<char> {
        let c = self.espiar();
        if c.is_some() {
            self.pos += 1;
        }
        c
    }
    fn espacos(&mut self) {
        while matches!(self.espiar(), Some(c) if c.is_whitespace()) {
            self.pos += 1;
        }
    }
    fn esperar(&mut self, esperado: char) -> Result<(), String> {
        self.espacos();
        if self.avancar() == Some(esperado) {
            Ok(())
        } else {
            Err(format!("esperado '{esperado}' na posição {}", self.pos))
        }
    }
    fn valor(&mut self) -> Result<Valor, String> {
        self.espacos();
        match self.espiar() {
            Some('{') => {
                self.avancar();
                let mut pares = Vec::new();
                self.espacos();
                if self.espiar() == Some('}') {
                    self.avancar();
                    return Ok(Valor::Objeto(pares));
                }
                loop {
                    let chave = match self.valor()? {
                        Valor::Texto(s) => s,
                        _ => return Err("chave de objeto precisa ser texto".into()),
                    };
                    self.esperar(':')?;
                    let v = self.valor()?;
                    pares.push((chave, v));
                    self.espacos();
                    match self.avancar() {
                        Some(',') => continue,
                        Some('}') => break,
                        outro => return Err(format!("esperado ',' ou '}}', veio {outro:?}")),
                    }
                }
                Ok(Valor::Objeto(pares))
            }
            Some('[') => {
                self.avancar();
                let mut itens = Vec::new();
                self.espacos();
                if self.espiar() == Some(']') {
                    self.avancar();
                    return Ok(Valor::Lista(itens));
                }
                loop {
                    itens.push(self.valor()?);
                    self.espacos();
                    match self.avancar() {
                        Some(',') => continue,
                        Some(']') => break,
                        outro => return Err(format!("esperado ',' ou ']', veio {outro:?}")),
                    }
                }
                Ok(Valor::Lista(itens))
            }
            Some('"') => Ok(Valor::Texto(self.texto()?)),
            Some('t') => self.literal("true", Valor::Bool(true)),
            Some('f') => self.literal("false", Valor::Bool(false)),
            Some('n') => self.literal("null", Valor::Nulo),
            Some(c) if c == '-' || c.is_ascii_digit() => self.numero(),
            outro => Err(format!("valor JSON inesperado: {outro:?}")),
        }
    }
    fn literal(&mut self, palavra: &str, valor: Valor) -> Result<Valor, String> {
        for esperado in palavra.chars() {
            if self.avancar() != Some(esperado) {
                return Err(format!("literal inválido, esperado {palavra}"));
            }
        }
        Ok(valor)
    }
    fn texto(&mut self) -> Result<String, String> {
        self.esperar('"')?;
        let mut s = String::new();
        loop {
            match self.avancar() {
                None => return Err("texto JSON sem fechamento".into()),
                Some('"') => return Ok(s),
                Some('\\') => match self.avancar() {
                    Some('"') => s.push('"'),
                    Some('\\') => s.push('\\'),
                    Some('/') => s.push('/'),
                    Some('n') => s.push('\n'),
                    Some('r') => s.push('\r'),
                    Some('t') => s.push('\t'),
                    Some('b') => s.push('\u{0008}'),
                    Some('f') => s.push('\u{000c}'),
                    Some('u') => {
                        let hex: String = (0..4).filter_map(|_| self.avancar()).collect();
                        let codigo = u32::from_str_radix(&hex, 16)
                            .map_err(|_| "escape \\u inválido".to_string())?;
                        // pares substitutos (surrogate) fora do escopo: BMP basta aqui
                        s.push(char::from_u32(codigo).unwrap_or('\u{fffd}'));
                    }
                    outro => return Err(format!("escape inválido: {outro:?}")),
                },
                Some(c) => s.push(c),
            }
        }
    }
    fn numero(&mut self) -> Result<Valor, String> {
        let inicio = self.pos;
        while matches!(self.espiar(), Some(c) if c.is_ascii_digit() || "+-.eE".contains(c)) {
            self.pos += 1;
        }
        let trecho: String = self.chars[inicio..self.pos].iter().collect();
        trecho
            .parse::<f64>()
            .map(Valor::Num)
            .map_err(|_| format!("número inválido: {trecho}"))
    }
}

pub fn analisar_json(origem: &str) -> Result<Valor, String> {
    let mut parser = Parser {
        chars: origem.chars().collect(),
        pos: 0,
        _origem: origem,
    };
    let valor = parser.valor()?;
    parser.espacos();
    if parser.pos != parser.chars.len() {
        return Err("conteúdo extra depois do JSON".into());
    }
    Ok(valor)
}
