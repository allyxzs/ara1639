# ARA 1639 · Laboratorio de Dureza Mineral

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

![logo](assets/logo.svg)

> Ráyalo, pésalo, nómbralo.

## Qué hace

Un laboratorio de dureza Mohs y pruebas minerales: desde dureza, peso específico, brillo y reacción al ácido, estima margen de rayado contra el acero, un proxy estilo Vickers, confianza de identificación y potencial de gema.

Interfaz: hardness scratch scale · acento `#f472b6` · Rust · trilingüe EN/PT/ES (inglés por defecto, selector + preferencia guardada).

## Demo (determinista, sin conexión)

Entrada: `mohs_hardness=7`, `specific_gravity=2.65`, `luster_score=6`, `acid_reaction=0`

| | |
|---|---|
| Confianza de identificación | 60 |
| Margen de rayado vs acero | 1.5 |
| Proxy estilo Vickers | 882 |
| Índice de clase de densidad | 0 |
| Índice de potencial de gema | 74.7 |

## Captura

![print](assets/print.png)

## Gráfico

![grafico](assets/grafico.svg)

## Cómo ejecutar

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

## Pruebas

`make check` ejecuta la suite completa (incluidas comprobaciones trilingües), regenera el gráfico y lo compara, y ejecuta la demo y el comando principal en el ejemplo.

## Privacidad

Local y privado: el servidor escucha solo en `127.0.0.1:16390`, sin red externa, sin CDN, sin telemetría, cero dependencias (solo biblioteca estándar).

## Límites honestos

Herramienta educativa con las simplificaciones declaradas en la interfaz. No sustituye a un profesor, manual de laboratorio ni juicio profesional. Heurística de prueba de campo para enseñar: confirma especímenes valiosos o dudosos con un gemólogo o laboratorio antes de comprar o tallar.

## Licencia

MIT © 2026 allyxzs
