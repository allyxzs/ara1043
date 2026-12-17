# ARA 1043 — Guardián de Energía Eólica

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![Demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="Logo de ARA 1043">

> Protege la turbina, previene el riesgo — un guardián local que
> convierte las condiciones del sitio en una matriz de riesgos con
> semáforos y acciones preventivas.

ARA 1043 puntúa cinco dimensiones de riesgo de una turbina eólica de 0
a 100 — **tormenta, hielo, aves, vibración y mantenimiento** — cada una
con semáforo verde/ámbar/rojo, un riesgo general donde manda la peor
dimensión, una recomendación directa (operar / cautela / reducir carga
/ parar e inspeccionar) y acciones preventivas concretas. Todo corre
localmente en Rust con **cero crates externas**: sin nube, sin
telemetría, sin cuenta. La interfaz web es completa en **inglés,
portugués y español** (EN por defecto, selector guardado en el
navegador).

![Panel](assets/print.png)

## Qué hace

- **Matriz de riesgos** — tormenta (distancia + ráfagas + viento),
  hielo (temperatura × humedad), actividad de aves, vibración del tren
  de potencia y días hasta el mantenimiento, cada uno con una
  heurística transparente.
- **Prevención primero** — toda dimensión ámbar/roja viene con acción:
  vigilar el radar de rayos, revisar sensores de hielo en las palas,
  aplicar la regla de limitación por aves, seguir la vibración,
  reservar el equipo de mantenimiento.
- **Panel-torre interactivo** — UI oscura premium con acento ámbar;
  mueva los controles de condiciones y la matriz, los semáforos y la
  velocidad del rotor reaccionan. Interfaz completa EN/PT/ES con
  preferencia guardada.
- **CLI + API JSON** para scripts e integraciones locales.

## Demo (determinística, datos ficticios)

```sh
./bin/ara1043 demo
```

```json
{"turbine":"T-07","overall":66,"level":"ambar","recommendation":"reduzir","dimensions":[{"id":"tempestade","score":60,"level":"ambar","action":"tempestade_ambar","action_text":"Storm nearby: watch lightning radar, secure loose gear, brief the crew."},{"id":"gelo","score":78,"level":"vermelho","action":"gelo_vermelho","action_text":"High icing risk: consider stopping the rotor per site procedure; ice throw hazard zone."},{"id":"aves","score":48,"level":"ambar","action":"aves_ambar","action_text":"Bird activity rising: increase observation and log species and flight height."},{"id":"vibracao","score":29,"level":"verde","action":"","action_text":""},{"id":"manutencao","score":66,"level":"ambar","action":"manutencao_ambar","action_text":"Maintenance due soon: book the crew, parts and weather window now."}],"note":"Heuristic prevention aid only - not a certified safety system; the operator decides."}
```

Turbina T-07 en una mañana fría y húmeda: hielo en rojo (78), tormenta,
aves y mantenimiento en ámbar, vibración en verde — general 66, reducir
la carga.

![Gráfico de riesgos](assets/grafico.svg)

## Cómo ejecutarlo

Requiere Rust (`cargo`) — no se descarga ninguna crate.

```sh
make build          # cargo build --release
make demo           # demo sin conexión
make serve          # interfaz web en http://127.0.0.1:10430
make test           # suite completa de pruebas
make check          # pruebas + diff del gráfico byte a byte
```

Evalúe sus condiciones (vea `exemplo/condicoes.json`):

```sh
./bin/ara1043 avaliar exemplo/condicoes.json
./bin/ara1043 grafico assets/grafico.svg
./bin/ara1043 --version
```

Campos de entrada (JSON): `turbina`, `vento_ms`, `rajada_ms`,
`temperatura_c`, `umidade_pct`, `distancia_tempestade_km`,
`aves_por_hora`, `vibracao_mm_s`, `dias_manutencao` (negativo =
vencido). Los campos ausentes usan valores tranquilos por defecto; los
valores fuera de rango se rechazan con un error claro.

## API (solo 127.0.0.1:10430)

| Ruta | Descripción |
|---|---|
| `GET /` | Panel trilingüe (EN/PT/ES) |
| `GET /api/health` | `{"ok":true,"agente":"ara1043","porta":10430}` |
| `GET /api/demo` | Evaluación demo determinística |
| `POST /api/avaliar` | Cuerpo: JSON de condiciones → JSON de la matriz de riesgos |

## Pruebas

`cargo test` — 11 pruebas de integración que cubren el núcleo de
puntuación (calma = todo verde, tormenta encima + mantenimiento vencido
= parar, el hielo exige frío **y** humedad, escala de aves/vibración),
validación de JSON, demo y gráfico determinísticos, claves equivalentes
de los diccionarios EN/PT/ES en la página servida y los tres READMEs
enlazados.

## Privacidad

Local y privado por diseño: el servidor escucha solo en
`127.0.0.1:10430`, sin peticiones externas, sin CDN, sin telemetría y
sin cuentas. Los datos de su parque nunca salen de la máquina.

## Límites honestos

Esto es una **ayuda heurística de prevención**, no un sistema de
seguridad certificado. **No** sustituye al operador de la turbina, las
alarmas del SCADA, los procedimientos para rayos y hielo, las reglas de
protección de la fauna ni ningún requisito oficial. Las puntuaciones
son reglas prácticas transparentes sobre los valores que usted escribe:
dato malo, resultado malo. Quien decide es siempre el operador y el
procedimiento del sitio.

## Licencia

MIT © 2026 allyxzs — vea [LICENSE](LICENSE).
