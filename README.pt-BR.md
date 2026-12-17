# ARA 1043 — Guardião de Energia Eólica

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![Demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="Logo do ARA 1043">

> Protege a turbina, previne o risco — um guardião local que transforma
> as condições do local numa matriz de riscos com semáforos e ações
> preventivas.

O ARA 1043 pontua cinco dimensões de risco de uma turbina eólica de 0 a
100 — **tempestade, gelo, aves, vibração e manutenção** — cada uma com
semáforo verde/âmbar/vermelho, um risco geral em que a pior dimensão
manda, uma recomendação direta (operar / cautela / reduzir carga /
parar e inspecionar) e ações preventivas concretas. Tudo roda local em
Rust com **zero crates externas**: sem nuvem, sem telemetria, sem conta.
A interface web é completa em **inglês, português e espanhol** (EN
padrão, seletor salvo no navegador).

![Painel](assets/print.png)

## O que ele faz

- **Matriz de riscos** — tempestade (distância + rajadas + vento), gelo
  (temperatura × umidade), atividade de aves, vibração do trem de força
  e dias até a manutenção, cada um com heurística transparente.
- **Prevenção primeiro** — toda dimensão âmbar/vermelha vem com ação:
  acompanhar o radar de raios, conferir sensores de gelo nas pás,
  aplicar a regra de limitação por aves, acompanhar a vibração,
  reservar a equipe de manutenção.
- **Painel-torre interativo** — UI escura premium com acento âmbar;
  mova os controles de condições e a matriz, os semáforos e a velocidade
  do rotor reagem. Interface completa EN/PT/ES com preferência salva.
- **CLI + API JSON** para scripts e integrações locais.

## Demo (determinística, dados fictícios)

```sh
./bin/ara1043 demo
```

```json
{"turbine":"T-07","overall":66,"level":"ambar","recommendation":"reduzir","dimensions":[{"id":"tempestade","score":60,"level":"ambar","action":"tempestade_ambar","action_text":"Storm nearby: watch lightning radar, secure loose gear, brief the crew."},{"id":"gelo","score":78,"level":"vermelho","action":"gelo_vermelho","action_text":"High icing risk: consider stopping the rotor per site procedure; ice throw hazard zone."},{"id":"aves","score":48,"level":"ambar","action":"aves_ambar","action_text":"Bird activity rising: increase observation and log species and flight height."},{"id":"vibracao","score":29,"level":"verde","action":"","action_text":""},{"id":"manutencao","score":66,"level":"ambar","action":"manutencao_ambar","action_text":"Maintenance due soon: book the crew, parts and weather window now."}],"note":"Heuristic prevention aid only - not a certified safety system; the operator decides."}
```

Turbina T-07 numa manhã fria e úmida: gelo vermelho (78), tempestade,
aves e manutenção em âmbar, vibração verde — geral 66, reduzir a carga.

![Gráfico de riscos](assets/grafico.svg)

## Como rodar

Requer Rust (`cargo`) — nenhuma crate é baixada.

```sh
make build          # cargo build --release
make demo           # demo offline
make serve          # interface web em http://127.0.0.1:10430
make test           # suíte completa de testes
make check          # testes + diff do gráfico byte a byte
```

Avalie suas condições (veja `exemplo/condicoes.json`):

```sh
./bin/ara1043 avaliar exemplo/condicoes.json
./bin/ara1043 grafico assets/grafico.svg
./bin/ara1043 --version
```

Campos de entrada (JSON): `turbina`, `vento_ms`, `rajada_ms`,
`temperatura_c`, `umidade_pct`, `distancia_tempestade_km`,
`aves_por_hora`, `vibracao_mm_s`, `dias_manutencao` (negativo =
vencida). Campos ausentes usam padrões calmos; valores fora da faixa
são rejeitados com erro claro.

## API (só 127.0.0.1:10430)

| Rota | Descrição |
|---|---|
| `GET /` | Painel trilíngue (EN/PT/ES) |
| `GET /api/health` | `{"ok":true,"agente":"ara1043","porta":10430}` |
| `GET /api/demo` | Avaliação demo determinística |
| `POST /api/avaliar` | Corpo: JSON de condições → JSON da matriz de riscos |

## Testes

`cargo test` — 11 testes de integração cobrindo o núcleo de pontuação
(calmo = tudo verde, tempestade em cima + manutenção vencida = parar,
gelo exige frio **e** umidade, escala de aves/vibração), validação de
JSON, demo e gráfico determinísticos, chaves equivalentes dos
dicionários EN/PT/ES na página servida e os três READMEs linkados.

## Privacidade

Local e privado por desenho: o servidor escuta só em `127.0.0.1:10430`,
sem requisições externas, sem CDN, sem telemetria e sem contas. Os
dados do seu parque nunca saem da máquina.

## Limites honestos

Isto é uma **ajuda heurística de prevenção**, não um sistema de
segurança certificado. **Não** substitui o operador da turbina, os
alarmes do SCADA, os procedimentos para raios e gelo, as regras de
proteção da fauna nem qualquer exigência oficial. As pontuações são
regras práticas transparentes sobre os valores que você digita — dado
ruim, resultado ruim. Quem decide é sempre o operador e o procedimento
do local.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
