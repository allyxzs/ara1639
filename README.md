# ARA 1639 · Mineral Hardness Lab

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

![logo](assets/logo.svg)

> Scratch it, weigh it, name it.

## What it does

A laboratory for Mohs hardness and mineral tests: from hardness, specific gravity, luster and acid reaction it estimates scratch margin against steel, a Vickers-style proxy, identification confidence and gem potential.

Interface: hardness scratch scale · accent `#f472b6` · Rust · trilingual EN/PT/ES (English default, selector + saved preference).

## Demo (deterministic, offline)

Input: `mohs_hardness=7`, `specific_gravity=2.65`, `luster_score=6`, `acid_reaction=0`

| | |
|---|---|
| Identification confidence | 60 |
| Scratch margin vs steel | 1.5 |
| Vickers-style proxy | 882 |
| Density-class index | 0 |
| Gem-potential index | 74.7 |

## Screenshot

![print](assets/print.png)

## Chart

![grafico](assets/grafico.svg)

## Run

```sh
./bin/ara1639 demo
./bin/ara1639 analyze exemplo/entrada.json
./bin/ara1639 grafico assets/grafico.svg
./bin/ara1639 serve   # http://127.0.0.1:16390
./bin/ara1639 --version
```

## API

- `GET /api/health` → `{"ok":true,"agente":"ara1639","porta":16390}`
- `GET /api/demo`
- `POST /api/analyze` with a JSON body like `exemplo/entrada.json`

## Tests

`make check` runs the full test suite (including trilingual checks), regenerates the chart and diffs it, and runs the demo and the main command on the example.

## Privacy

Local and private: the server binds only to `127.0.0.1:16390`, no external network, no CDN, no telemetry, zero dependencies (standard library only).

## Honest limits

Educational tool with the simplifications stated in the interface. It does not replace a teacher, laboratory manual or professional judgement. Field-test heuristic for teaching: confirm valuable or doubtful specimens with a gemmologist or laboratory before buying or cutting.

## License

MIT © 2026 allyxzs
