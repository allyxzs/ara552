<p align="center"><img src="assets/demo.gif" alt="ARA 552 Padarias & Confeitarias em ação" width="760"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo ARA 552" width="110"></p>

# ARA 552 · Padarias & Confeitarias

**A vitrine da sua padaria: produção do dia, encomendas com horário, sobra e os mais vendidos.**

Um assistente completo e privado para padarias e confeitarias. A interface é uma **vitrine de doces de vidro com toldo listrado**: cada item vira uma **bandeja com docinhos e plaquinha de preço** — plaquinha vermelha quando a sobra passa do ponto. As encomendas viram cartõezinhos com horário, na ordem de retirada.

Família ARA 5xx (Agentes de Domínio) · roda 100% na sua máquina, em
`127.0.0.1:5520`, sem mandar nada para a nuvem, sem conta e sem telemetria.

## O que faz

- **Produção diária por item** — produzido, vendido, sobra, % vendido, receita, perda com a sobra e lucro por item.
- **Sobra/perda sob controle** — alerta quando mais de 25% da produção não vende, com a perda em R$ para ajustar a fornada de amanhã.
- **Encomendas com horário** — pendentes ordenadas pela hora de retirada e a próxima encomenda em destaque.
- **Itens mais vendidos** — ranking do dia para decidir o que reforçar na vitrine.
- **CLI + API JSON** — `demo`, `analisar arquivo.json`, `grafico`, `serve`, `--version`; `GET /api/health`, `GET /api/demo`, `POST /api/analisar`. Rust só com stdlib, zero crates.

## Exemplo conferido (demo determinística)

Saída real de `./bin/ara552 demo` com os dados fictícios fixos de
15/12/2026 (resumida):

```text
receita do dia ......... R$ 4.446,70 · lucro R$ 2.511,90
sobra total ............ 144 unidades · perda R$ 323,00
mais vendidos .......... Pão francês (548) · Pão de queijo (291) · Brigadeiro (228)
próxima encomenda ...... 10:00 — Maria, bolo de aniversário 2 kg
alertas ................ sobra alta: Torta de limão 38% (perda R$ 91,80)
                         sobra alta: Croissant 32% · Sonho de creme 30%
```

## A interface

<p align="center"><img src="assets/print.png" alt="Print da interface do ARA 552" width="760"></p>

## Gráfico gerado pelo próprio código

<p align="center"><img src="assets/grafico.svg" alt="Gráfico do ARA 552" width="700"></p>

## Como rodar

```bash
./bin/ara552 demo                          # demonstração offline
./bin/ara552 analisar exemplo/padaria.json
./bin/ara552 serve                         # vitrine em 127.0.0.1:5520
```

Depois abra <http://127.0.0.1:5520> no navegador.

## API JSON (só localhost)

- `GET /api/health` → `{"ok":true,"agente":"ara552","porta":5520,...}`
- `GET /api/demo` → dados fictícios + resumo analisado
- `POST /api/analisar` → corpo JSON com `producao` e `encomendas`

## Testes

```bash
make check        # 6 testes (cargo test) + demo + gráfico byte a byte
```

`make check` roda os testes, a demo, o comando principal no arquivo de
exemplo e confere o `assets/grafico.svg` byte a byte contra o comando
`grafico`.

## Privacidade

Tudo local: o servidor escuta só em `127.0.0.1`, não há chamadas de rede,
CDN, fontes externas nem telemetria. Seus dados ficam no arquivo JSON que
você apontar.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
