# ARA 1639 · Laboratório de Dureza Mineral

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

![logo](assets/logo.svg)

> Risque, pese, nomeie.

## O que faz

Um laboratório de dureza Mohs e testes minerais: a partir de dureza, peso específico, brilho e reação a ácido, estima margem de risco contra o aço, um proxy estilo Vickers, confiança de identificação e potencial de gema.

Interface: hardness scratch scale · acento `#f472b6` · Rust · trilíngue EN/PT/ES (inglês padrão, seletor + preferência salva).

## Demo (determinística, offline)

Entrada: `mohs_hardness=7`, `specific_gravity=2.65`, `luster_score=6`, `acid_reaction=0`

| | |
|---|---|
| Confiança de identificação | 60 |
| Margem de risco vs aço | 1.5 |
| Proxy estilo Vickers | 882 |
| Índice de classe de densidade | 0 |
| Índice de potencial de gema | 74.7 |

## Print

![print](assets/print.png)

## Gráfico

![grafico](assets/grafico.svg)

## Como rodar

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

## Testes

`make check` roda a suíte completa (incluindo checagens trilíngues), regenera o gráfico e faz diff, e roda a demo e o comando principal no exemplo.

## Privacidade

Local e privado: o servidor escuta só em `127.0.0.1:16390`, sem rede externa, sem CDN, sem telemetria, zero dependências (só biblioteca padrão).

## Limites honestos

Ferramenta educacional com as simplificações declaradas na interface. Não substitui professor, manual de laboratório nem julgamento profissional. Heurística de teste de campo para ensino: confirme espécimes valiosos ou duvidosos com um gemólogo ou laboratório antes de comprar ou lapidar.

## Licença

MIT © 2026 allyxzs
