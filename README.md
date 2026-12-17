# ARA 1043 — Wind Energy Guardian

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![Demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="ARA 1043 logo">

> Protects the turbine, prevents the risk — a local guardian that turns
> site conditions into a traffic-light risk matrix and preventive actions.

ARA 1043 scores five wind-turbine risk dimensions from 0 to 100 —
**storm, icing, birds, vibration and maintenance** — each with a
green/amber/red traffic light, an overall risk where the worst dimension
dominates, a plain recommendation (operate / caution / reduce load /
stop and inspect) and concrete preventive actions. Everything runs
locally in Rust with **zero external crates**: no cloud, no telemetry,
no account. The web interface is complete in **English, Portuguese and
Spanish** (EN default, selector saved in your browser).

![Dashboard](assets/print.png)

## What it does

- **Risk matrix** — storm (distance + gusts + wind), icing (temperature
  × humidity), bird activity, drivetrain vibration and days until
  maintenance, each scored with a transparent heuristic.
- **Prevention first** — every amber/red dimension comes with an action:
  watch the lightning radar, check blade icing sensors, apply bird
  curtailment rules, trend vibration, book the maintenance crew.
- **Interactive tower dashboard** — dark premium UI with amber accent;
  move the condition sliders and the matrix, traffic lights and rotor
  speed react. Full EN/PT/ES interface with saved preference.
- **CLI + JSON API** for scripts and local integrations.

## Demo (deterministic, fictional data)

```sh
./bin/ara1043 demo
```

```json
{"turbine":"T-07","overall":66,"level":"ambar","recommendation":"reduzir","dimensions":[{"id":"tempestade","score":60,"level":"ambar","action":"tempestade_ambar","action_text":"Storm nearby: watch lightning radar, secure loose gear, brief the crew."},{"id":"gelo","score":78,"level":"vermelho","action":"gelo_vermelho","action_text":"High icing risk: consider stopping the rotor per site procedure; ice throw hazard zone."},{"id":"aves","score":48,"level":"ambar","action":"aves_ambar","action_text":"Bird activity rising: increase observation and log species and flight height."},{"id":"vibracao","score":29,"level":"verde","action":"","action_text":""},{"id":"manutencao","score":66,"level":"ambar","action":"manutencao_ambar","action_text":"Maintenance due soon: book the crew, parts and weather window now."}],"note":"Heuristic prevention aid only - not a certified safety system; the operator decides."}
```

Turbine T-07 on a cold, humid morning: icing is red (78), storm, birds
and maintenance are amber, vibration is green — overall 66, reduce load.

![Risk chart](assets/grafico.svg)

## Run it

Requires Rust (`cargo`) — no crates are downloaded.

```sh
make build          # cargo build --release
make demo           # offline demo
make serve          # web UI at http://127.0.0.1:10430
make test           # full test suite
make check          # tests + byte-for-byte chart diff
```

Evaluate your own conditions (see `exemplo/condicoes.json`):

```sh
./bin/ara1043 avaliar exemplo/condicoes.json
./bin/ara1043 grafico assets/grafico.svg
./bin/ara1043 --version
```

Input fields (JSON): `turbina`, `vento_ms`, `rajada_ms`,
`temperatura_c`, `umidade_pct`, `distancia_tempestade_km`,
`aves_por_hora`, `vibracao_mm_s`, `dias_manutencao` (negative =
overdue). Missing fields use calm defaults; out-of-range values are
rejected with a clear error.

## API (127.0.0.1:10430 only)

| Route | Description |
|---|---|
| `GET /` | Trilingual dashboard (EN/PT/ES) |
| `GET /api/health` | `{"ok":true,"agente":"ara1043","porta":10430}` |
| `GET /api/demo` | Deterministic demo assessment |
| `POST /api/avaliar` | Body: conditions JSON → risk matrix JSON |

## Tests

`cargo test` — 11 integration tests covering the scoring core (calm =
all green, storm overhead + overdue maintenance = stop, icing needs
cold **and** humidity, bird/vibration scaling), JSON validation, the
deterministic demo and chart, equivalent EN/PT/ES dictionary keys in
the served page, and the three linked READMEs.

## Privacy

Local and private by design: the server binds only to `127.0.0.1:10430`,
there are no external requests, no CDN, no telemetry and no accounts.
Your site data never leaves the machine.

## Honest limits

This is a **heuristic prevention aid**, not a certified safety system.
It does **not** replace the turbine operator, SCADA alarms, lightning
and icing procedures, wildlife-protection rules or any official
requirement. Scores are transparent rules of thumb over the values you
type in — garbage in, garbage out. The operator and the site procedure
always decide.

## License

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
