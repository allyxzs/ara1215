<p align="center"><img src="assets/demo.gif" alt="Demo de ARA 1215" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo de ARA 1215" width="120"></p>

# ARA 1215 — Gestor de Logística

**Organiza procesos e indicadores de logística — tasa a tiempo, kilómetros, coste por km y factor de carga — solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1215/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1215 es una sala de control local con mapa de rutas para envíos. A partir de cada envío (`id`, `origin`, `destination`, `km`, `kg`, `capacityKg`, `deadlineH`, `durationH`, `cost`) calcula:

- **Indicadores**: tasa a tiempo (parte con `durationH <= deadlineH`), km totales, coste total, coste por km y factor de carga medio (`kg / capacityKg`)
- **Distintivos**: `delayed` (duración por encima del plazo), `at_risk` (a tiempo, pero usando más del 90% del plazo) y `on_time`
- **Ranking por retraso**, peor primero, con **acciones recomendadas** por envío (avisar al cliente, agilizar el siguiente tramo, proteger el margen, consolidar una carga ligera…)
- Interfaz trilingüe EN (por defecto) / PT / ES con preferencia guardada, CLI + API JSON local, demo determinista sin conexión y gráfico SVG generado por el propio código

## Interfaz

![ARA 1215](assets/print.png)

## Gráfico generado por el propio código

![gráfico](assets/grafico.svg)

## Cómo ejecutar

Sin dependencias externas. Solo biblioteca estándar. (Rust, sin crates externos)

```bash
./bin/ara1215 demo                 # también: demo --json, demo --lang pt|es
./bin/ara1215 manage exemplo/remessas.json
./bin/ara1215 grafico assets/grafico.svg
./bin/ara1215 serve                # http://127.0.0.1:12150
make check
```

## Demo determinista

Datos ficticios y fijos (fecha de referencia 2026-12-17), totalmente sin conexión — 5 rutas, 2 retrasadas y 1 en riesgo:

```text
ARA 1215 — Logistics Manager (demo, 2026-12-17)
- SHP-001 Hub Norte   -> Porto Leste delayed  delay +2.5h load  82.0% 420 km cost 3150 -> notify_customer, expedite_next_leg, review_bottleneck
- SHP-002 CD Central  -> Vale Sul    delayed  delay +1.2h load  57.5% 310 km cost 1860 -> notify_customer, expedite_next_leg, review_bottleneck
- SHP-003 Hub Norte   -> Serra Alta  at_risk  delay -0.4h load  97.5% 180 km cost 990 -> priority_dispatch, protect_buffer
- SHP-005 CD Central  -> Litoral     on_time  delay -1.6h load  20.0% 95 km cost 380 -> consolidate_load, keep_schedule
- SHP-004 Porto Leste -> Capital     on_time  delay -2.2h load  60.0% 260 km cost 1560 -> keep_schedule
5 shipments · on-time rate 60% · total km 1265 · cost/km 6.28 · mean load 63.4% · worst delay SHP-001 (2 delayed, 1 at_risk, 2 on_time)
```

## Ejemplo de entrada

Mira [`exemplo/remessas.json`](exemplo/remessas.json) — datos ficticios y fijos, totalmente sin conexión.

## API local

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1215","porta":12150}` |
| GET | `/api/demo` | indicadores de la demo determinista |
| POST | `/api/manage` | gestiona `{"shipments":[...]}` |

## Pruebas

```bash
make test
make check   # pruebas + diff byte a byte del gráfico + demo + ejemplo
```

## Privacidad

Funciona solo en `127.0.0.1:12150`, sin conexión, sin telemetría, sin CDN y sin nube. Tus datos nunca salen de tu máquina. La interfaz es trilingüe (EN por defecto, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Es un organizador local de indicadores a partir de los números que aportas. **Sin seguimiento en vivo**, **sin integración con transportistas o mapas** y sin optimización de rutas. No sustituye tu sistema de gestión de transporte ni a un profesional de logística.

## Licencia

MIT © 2026 allyxzs. Mira [LICENSE](LICENSE).
