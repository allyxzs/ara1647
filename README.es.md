<p align="center"><img src="assets/demo.gif" alt="ARA 1647 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1647 logo" width="120"></p>

# ARA 1647 — Cuaderno de Registro de Datos

**Canales de sensores, calibración y deriva — registrado sin conexión, solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1647/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1647 lleva un cuaderno sin conexión de canales de sensores: aplica la calibración de cada canal (corregido = bruto × ganancia + offset), calcula media/mín/máx/desviación, la deriva de la primera a la última muestra y cuenta muestras fuera del rango seguro que declaras.

- Franjas de canales de sensores con minigráficos; haz clic en una franja para inspeccionarla
- Notas de calibración por canal (ganancia + offset) aplicadas antes de las estadísticas
- Interfaz trilingüe EN (por defecto) / PT / ES con preferencia guardada
- CLI + API JSON local, demo sin conexión determinística, cero crates

## Interfaz

![ARA 1647](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Ejecutar localmente

Sin dependencias externas. Solo biblioteca estándar.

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

## Entrada de ejemplo

Datos ficticios y fijos (fecha de referencia 2026-12-18), totalmente sin conexión. Ver [`exemplo/`](exemplo/)

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1647","porta":16470}` |
| GET | `/api/demo` | registro de la demo determinística |
| POST | `/api/log` | analiza `{"channels":[{"name":"temperature","unit":"C","offset":0.4,"gain":1.02,"min":-10,"max":50,"samples":[...]}]}` |

## Pruebas

```bash
make test
make check   # pruebas + diff del gráfico byte a byte + demo + ejemplo
```

## Privacidad

Funciona solo en `127.0.0.1`, sin conexión, sin telemetría, sin CDN y sin nube. Tus datos nunca salen de tu máquina. La interfaz es trilingüe (EN por defecto, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Registra números que pegas — no habla con sensores reales, y la calibración vale la ganancia/offset que mediste. Los rangos seguros son tuyos; no sustituye instrumentos calibrados ni monitoreo oficial.

## Licencia

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
