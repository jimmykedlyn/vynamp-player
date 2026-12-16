# Esquema de preferências persistidas — TASK-E02-14

Fonte: chamadas `localStorage` no pin `0d9860b901510021bcca4c31a25014373ea7c452`.

| Chave | Default | Tipo | Migração |
|---|---|---|---|
| `vynamp-boot-background` | `null` | JSON conforme consumidor | inválido/ausente usa default; desconhecido é preservado |
| `vynamp-faithful-layout-v1` | `null` | JSON conforme consumidor | inválido/ausente usa default; desconhecido é preservado |
| `vynamp-faithful-layout-v2` | `null` | JSON conforme consumidor | inválido/ausente usa default; desconhecido é preservado |
| `vynamp-favorites-v1` | `null` | JSON conforme consumidor | inválido/ausente usa default; desconhecido é preservado |
| `vynamp-graph-before-dsp36-v1` | `null` | JSON conforme consumidor | inválido/ausente usa default; desconhecido é preservado |
| `vynamp-graph-before-shared-eq-v1` | `null` | JSON conforme consumidor | inválido/ausente usa default; desconhecido é preservado |
| `vynamp-meter-before-curation-v1` | `null` | JSON conforme consumidor | inválido/ausente usa default; desconhecido é preservado |
| `vynamp-properties-window37` | `null` | JSON conforme consumidor | inválido/ausente usa default; desconhecido é preservado |
| `vynamp-radio-catalog-cache-v1` | `null` | JSON conforme consumidor | inválido/ausente usa default; desconhecido é preservado |
| `vynamp-radio-catalog-url-v1` | `null` | JSON conforme consumidor | inválido/ausente usa default; desconhecido é preservado |
| `vynamp-reference-settings` | `null` | JSON conforme consumidor | inválido/ausente usa default; desconhecido é preservado |
| `vynamp-restore-projects-v1` | `null` | JSON conforme consumidor | inválido/ausente usa default; desconhecido é preservado |
| `vynamp-restore-presets-v1` | `null` | JSON conforme consumidor | inválido/ausente usa default; desconhecido é preservado |
| `vynamp-restore-prefs-v1` | `null` | JSON conforme consumidor | inválido/ausente usa default; desconhecido é preservado |
| `vynamp-restore-guide-v1` | `null` | JSON conforme consumidor | inválido/ausente usa default; desconhecido é preservado |
| `vynamp-restore-compare-v1` | `null` | JSON conforme consumidor | inválido/ausente usa default; desconhecido é preservado |
| `vynamp-web-radios-v1` | `null` | JSON conforme consumidor | inválido/ausente usa default; desconhecido é preservado |
| `vynamp-waveform-style-v1` | `null` | JSON conforme consumidor | inválido/ausente usa default; desconhecido é preservado |
| `vynamp-waveform-config-v1` | `null` | JSON conforme consumidor | inválido/ausente usa default; desconhecido é preservado |
| `vynamp-wave-spectrum33` | `null` | JSON conforme consumidor | inválido/ausente usa default; desconhecido é preservado |
| `vynamp-wave-prisma31` | `null` | JSON conforme consumidor | inválido/ausente usa default; desconhecido é preservado |
| `vynamp-wave-creative33` | `null` | JSON conforme consumidor | inválido/ausente usa default; desconhecido é preservado |
| `vynamp-wave-aurora31` | `null` | JSON conforme consumidor | inválido/ausente usa default; desconhecido é preservado |
| `vynamp-visualizer-favorites-v1` | `null` | JSON conforme consumidor | inválido/ausente usa default; desconhecido é preservado |
| `vynamp-vinyl-history37` | `null` | JSON conforme consumidor | inválido/ausente usa default; desconhecido é preservado |
| `vynamp-playlists-v1` | `null` | JSON conforme consumidor | inválido/ausente usa default; desconhecido é preservado |
| `vynamp-neon-colours-v1` | `null` | JSON conforme consumidor | inválido/ausente usa default; desconhecido é preservado |
| `vynamp-modular-graph-views-v1` | `null` | JSON conforme consumidor | inválido/ausente usa default; desconhecido é preservado |
| `vynamp-modular-graph-v1` | `null` | JSON conforme consumidor | inválido/ausente usa default; desconhecido é preservado |
| `vynamp-library` | `null` | JSON conforme consumidor | inválido/ausente usa default; desconhecido é preservado |
| `vynamp-instrument-finish-v1` | `null` | JSON conforme consumidor | inválido/ausente usa default; desconhecido é preservado |
| `vynamp-inline-lyrics-v1` | `null` | JSON conforme consumidor | inválido/ausente usa default; desconhecido é preservado |
| `vynamp-folders-v1` | `null` | JSON conforme consumidor | inválido/ausente usa default; desconhecido é preservado |
| `vynamp-folder-mappings-v1` | `null` | JSON conforme consumidor | inválido/ausente usa default; desconhecido é preservado |
| `vynamp-dsp-ui-v1` | `null` | JSON conforme consumidor | inválido/ausente usa default; desconhecido é preservado |
| `vynamp-dsp-presets-v1` | `null` | JSON conforme consumidor | inválido/ausente usa default; desconhecido é preservado |
| `vynamp-dsp-irs-v1` | `null` | JSON conforme consumidor | inválido/ausente usa default; desconhecido é preservado |
| `vynamp-brand-settings-v1` | `null` | JSON conforme consumidor | inválido/ausente usa default; desconhecido é preservado |
| `vynamp-brand-symbol` | `null` | JSON conforme consumidor | inválido/ausente usa default; desconhecido é preservado |
| `vynamp-brand-lockup` | `null` | JSON conforme consumidor | inválido/ausente usa default; desconhecido é preservado |
| `vynamp-advanced-eq-v1` | `null` | JSON conforme consumidor | inválido/ausente usa default; desconhecido é preservado |
| `vynamp-advanced37` | `null` | JSON conforme consumidor | inválido/ausente usa default; desconhecido é preservado |
| `vynamp-dynamics36` | `null` | JSON conforme consumidor | inválido/ausente usa default; desconhecido é preservado |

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

O teste `tests/e02_14.rs` confronta inventário, roteiros e esquema. Gravação/migração do produto são escopo da TASK-E02-06.
