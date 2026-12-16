# Esquema de preferências persistidas — TASK-E02-14

Fonte: chamadas `localStorage.getItem`/`setItem` do pin `0d9860b901510021bcca4c31a25014373ea7c452`; o método reproduzível está em `inventario.json`. IDs SVG e IndexedDB não são localStorage.

| Chave | Default | Tipo | Migração |
|---|---|---|---|
| `vynamp-advanced-eq-v1` | `null` (ausente) | JSON/string conforme consumidor | valor inválido ou ausente volta ao default; preservar chave desconhecida |
| `vynamp-brand-settings-v1` | `null` (ausente) | JSON/string conforme consumidor | valor inválido ou ausente volta ao default; preservar chave desconhecida |
| `vynamp-dsp-presets-v1` | `null` (ausente) | JSON/string conforme consumidor | valor inválido ou ausente volta ao default; preservar chave desconhecida |
| `vynamp-dsp-ui-v1` | `null` (ausente) | JSON/string conforme consumidor | valor inválido ou ausente volta ao default; preservar chave desconhecida |
| `vynamp-favorites-v1` | `null` (ausente) | JSON/string conforme consumidor | valor inválido ou ausente volta ao default; preservar chave desconhecida |
| `vynamp-faithful-layout-v1` | `null` (ausente) | JSON/string conforme consumidor | valor inválido ou ausente volta ao default; preservar chave desconhecida |
| `vynamp-faithful-layout-v2` | `null` (ausente) | JSON/string conforme consumidor | valor inválido ou ausente volta ao default; preservar chave desconhecida |
| `vynamp-folders-v1` | `null` (ausente) | JSON/string conforme consumidor | valor inválido ou ausente volta ao default; preservar chave desconhecida |
| `vynamp-graph-before-dsp36-v1` | `null` (ausente) | JSON/string conforme consumidor | valor inválido ou ausente volta ao default; preservar chave desconhecida |
| `vynamp-graph-before-shared-eq-v1` | `null` (ausente) | JSON/string conforme consumidor | valor inválido ou ausente volta ao default; preservar chave desconhecida |
| `vynamp-graph-before-views-v1` | `null` (ausente) | JSON/string conforme consumidor | valor inválido ou ausente volta ao default; preservar chave desconhecida |
| `vynamp-graph-before-primary-eq-v1` | `null` (ausente) | JSON/string conforme consumidor | valor inválido ou ausente volta ao default; preservar chave desconhecida |
| `vynamp-inline-lyrics-v1` | `null` (ausente) | JSON/string conforme consumidor | valor inválido ou ausente volta ao default; preservar chave desconhecida |
| `vynamp-instrument-finish-v1` | `null` (ausente) | JSON/string conforme consumidor | valor inválido ou ausente volta ao default; preservar chave desconhecida |
| `vynamp-library` | `null` (ausente) | JSON/string conforme consumidor | valor inválido ou ausente volta ao default; preservar chave desconhecida |
| `vynamp-modular-graph-v1` | `null` (ausente) | JSON/string conforme consumidor | valor inválido ou ausente volta ao default; preservar chave desconhecida |
| `vynamp-modular-graph-views-v1` | `null` (ausente) | JSON/string conforme consumidor | valor inválido ou ausente volta ao default; preservar chave desconhecida |
| `vynamp-neon-colours-v1` | `null` (ausente) | JSON/string conforme consumidor | valor inválido ou ausente volta ao default; preservar chave desconhecida |
| `vynamp-playlists-v1` | `null` (ausente) | JSON/string conforme consumidor | valor inválido ou ausente volta ao default; preservar chave desconhecida |
| `vynamp-properties-window37` | `null` (ausente) | JSON/string conforme consumidor | valor inválido ou ausente volta ao default; preservar chave desconhecida |
| `vynamp-radio-catalog-cache-v1` | `null` (ausente) | JSON/string conforme consumidor | valor inválido ou ausente volta ao default; preservar chave desconhecida |
| `vynamp-radio-catalog-url-v1` | `null` (ausente) | JSON/string conforme consumidor | valor inválido ou ausente volta ao default; preservar chave desconhecida |
| `vynamp-reference-settings` | `null` (ausente) | JSON/string conforme consumidor | valor inválido ou ausente volta ao default; preservar chave desconhecida |
| `vynamp-restore-compare-v1` | `null` (ausente) | JSON/string conforme consumidor | valor inválido ou ausente volta ao default; preservar chave desconhecida |
| `vynamp-restore-guide-v1` | `null` (ausente) | JSON/string conforme consumidor | valor inválido ou ausente volta ao default; preservar chave desconhecida |
| `vynamp-restore-prefs-v1` | `null` (ausente) | JSON/string conforme consumidor | valor inválido ou ausente volta ao default; preservar chave desconhecida |
| `vynamp-restore-presets-v1` | `null` (ausente) | JSON/string conforme consumidor | valor inválido ou ausente volta ao default; preservar chave desconhecida |
| `vynamp-restore-projects-v1` | `null` (ausente) | JSON/string conforme consumidor | valor inválido ou ausente volta ao default; preservar chave desconhecida |
| `vynamp-visualizer-favorites-v1` | `null` (ausente) | JSON/string conforme consumidor | valor inválido ou ausente volta ao default; preservar chave desconhecida |
| `vynamp-vinyl-history37` | `null` (ausente) | JSON/string conforme consumidor | valor inválido ou ausente volta ao default; preservar chave desconhecida |
| `vynamp-waveform-config-v1` | `null` (ausente) | JSON/string conforme consumidor | valor inválido ou ausente volta ao default; preservar chave desconhecida |
| `vynamp-waveform-style-v1` | `null` (ausente) | JSON/string conforme consumidor | valor inválido ou ausente volta ao default; preservar chave desconhecida |
| `vynamp-web-radios-v1` | `null` (ausente) | JSON/string conforme consumidor | valor inválido ou ausente volta ao default; preservar chave desconhecida |

## Campos de `vynamp-reference-settings`

| Campo | Default | Tipo | Migração |
|---|---|---|---|
| `theme` | `0` | inteiro | limitar catálogo |
| `meter` | `0` | inteiro | limitar catálogo |
| `volume` | `0` | número 0..1 | limitar intervalo |
| `meterOff` | `false` | booleano | falso se inválido |
| `density` | `comfortable` | enum | fora do enum vira comfortable |
| `fontScale` | `100` | enum 100/125/150/200 | fora do enum vira 100 |
| `touch` | `false` | booleano | falso se inválido |
| `reducedMotion` | `false` | booleano | falso se inválido |
| `fps` | `30` | enum 10/30/60 | fora do enum vira 30 |
| `eqEnabled` | `false` | booleano | falso se inválido |
| `eqBands` | `dez zeros` | array de 10 números | limitar -12..12 |
| `eqPreamp` | `0` | número -24..12 | limitar intervalo |

O teste `tests/e02_14.rs` confronta inventário, roteiros e esquema. A gravação/migração do produto são escopo da TASK-E02-06.
