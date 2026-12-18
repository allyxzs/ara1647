<p align="center"><img src="assets/demo.gif" alt="ARA 1647 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1647 logo" width="120"></p>

# ARA 1647 — Caderno de Registro de Dados

**Canais de sensores, calibração e deriva — registrado offline, só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1647/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1647 mantém um caderno offline de canais de sensores: aplica a calibração de cada canal (corrigido = bruto × ganho + offset), calcula média/mín/máx/desvio, a deriva da primeira à última amostra e conta amostras fora da faixa segura que você declara.

- Faixas de canais de sensores com mini-gráficos; clique numa faixa para inspecionar
- Notas de calibração por canal (ganho + offset) aplicadas antes das estatísticas
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo offline determinística, zero crates

## Interface

![ARA 1647](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Rodar localmente

Sem dependências externas. Só biblioteca padrão.

```bash
./bin/ara1647 demo
./bin/ara1647 analyze exemplo/sensores.json
./bin/ara1647 grafico assets/grafico.svg
./bin/ara1647 serve   # http://127.0.0.1:16470
make check
```

## Demo determinística

```text
ARA 1647 — Data Logger Notebook (demo, 2026-12-18)
- temperature  mean 25.32 C   min 22.84 max 27.94 drift +5.10 out 0 ok
- humidity     mean 57.14 %   min 55.00 max 60.00 drift +2.00 out 0 ok
4 channels · 28 samples · 0 out of range
```

## Entrada de exemplo

Dados fictícios e fixos (data de referência 2026-12-18), totalmente offline. Veja [`exemplo/`](exemplo/)

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1647","porta":16470}` |
| GET | `/api/demo` | registro da demo determinística |
| POST | `/api/log` | analisa `{"channels":[{"name":"temperature","unit":"C","offset":0.4,"gain":1.02,"min":-10,"max":50,"samples":[...]}]}` |

## Testes

```bash
make test
make check   # testes + diff do gráfico byte a byte + demo + exemplo
```

## Privacidade

Roda só em `127.0.0.1`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

Ele registra números que você cola — não conversa com sensores reais, e a calibração vale o ganho/offset que você mediu. As faixas seguras são suas; não substitui instrumentos calibrados nem monitoramento oficial.

## Licença

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
