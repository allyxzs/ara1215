<p align="center"><img src="assets/demo.gif" alt="Demo do ARA 1215" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo do ARA 1215" width="120"></p>

# ARA 1215 — Gestor de Logística

**Organiza processos e indicadores de logística — taxa no prazo, quilómetros, custo por km e fator de carga — só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1215/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1215 é uma sala de controle local com mapa de rotas para remessas. A partir de cada remessa (`id`, `origin`, `destination`, `km`, `kg`, `capacityKg`, `deadlineH`, `durationH`, `cost`), calcula:

- **Indicadores**: taxa no prazo (parcela com `durationH <= deadlineH`), km totais, custo total, custo por km e fator de carga médio (`kg / capacityKg`)
- **Selos**: `delayed` (duração acima do prazo), `at_risk` (no prazo, mas usando mais de 90% do prazo) e `on_time`
- **Ranking por atraso**, pior primeiro, com **ações recomendadas** por remessa (avisar o cliente, agilizar o próximo trecho, proteger a folga, consolidar carga leve…)
- Interface trilíngue EN (padrão) / PT / ES com preferência salva, CLI + API JSON local, demo determinística offline e gráfico SVG gerado pelo próprio código

## Interface

![ARA 1215](assets/print.png)

## Gráfico gerado pelo próprio código

![gráfico](assets/grafico.svg)

## Como rodar

Sem dependências externas. Só biblioteca padrão. (Rust, sem crates externas)

```bash
./bin/ara1215 demo                 # também: demo --json, demo --lang pt|es
./bin/ara1215 manage exemplo/remessas.json
./bin/ara1215 grafico assets/grafico.svg
./bin/ara1215 serve                # http://127.0.0.1:12150
make check
```

## Demo determinística

Dados fictícios e fixos (data de referência 2026-12-17), totalmente offline — 5 rotas, 2 atrasadas e 1 em risco:

```text
ARA 1215 — Logistics Manager (demo, 2026-12-17)
- SHP-001 Hub Norte   -> Porto Leste delayed  delay +2.5h load  82.0% 420 km cost 3150 -> notify_customer, expedite_next_leg, review_bottleneck
- SHP-002 CD Central  -> Vale Sul    delayed  delay +1.2h load  57.5% 310 km cost 1860 -> notify_customer, expedite_next_leg, review_bottleneck
- SHP-003 Hub Norte   -> Serra Alta  at_risk  delay -0.4h load  97.5% 180 km cost 990 -> priority_dispatch, protect_buffer
- SHP-005 CD Central  -> Litoral     on_time  delay -1.6h load  20.0% 95 km cost 380 -> consolidate_load, keep_schedule
- SHP-004 Porto Leste -> Capital     on_time  delay -2.2h load  60.0% 260 km cost 1560 -> keep_schedule
5 shipments · on-time rate 60% · total km 1265 · cost/km 6.28 · mean load 63.4% · worst delay SHP-001 (2 delayed, 1 at_risk, 2 on_time)
```

## Exemplo de entrada

Veja [`exemplo/remessas.json`](exemplo/remessas.json) — dados fictícios e fixos, totalmente offline.

## API local

| Método | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1215","porta":12150}` |
| GET | `/api/demo` | indicadores da demo determinística |
| POST | `/api/manage` | gerencia `{"shipments":[...]}` |

## Testes

```bash
make test
make check   # testes + diff byte a byte do gráfico + demo + exemplo
```

## Privacidade

Roda só em `127.0.0.1:12150`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

É um organizador local de indicadores a partir dos números que você fornece. **Sem rastreamento ao vivo**, **sem integração com transportadora ou mapas** e sem otimização de rotas. Não substitui seu sistema de gestão de transportes nem um profissional de logística.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
