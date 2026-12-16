# Esquema de preferências persistidas — TASK-E02-14

Fonte: chamadas reais `localStorage` no pin. Cada linha abaixo deriva do consumidor; chaves de migração/snapshot são explicitamente blobs opacos quando não há leitura de campos.

| Chave | Default | Tipo | Migração |
|---|---|---|---|
| `vynamp-advanced-eq-v1` | `{"version":1,"mode":"10","modes":{},"enabled":false,"scope":"session","device":"","presets":[]}` | objeto JSON versionado | aceitar somente version 1, modos válidos, até 100 presets; inválido volta ao estado inicial |
| `vynamp-brand-settings-v1` | `{"version":1,"iconFamily":"documento","colors":{}}` | objeto versionado | filtrar famílias/cores conhecidas; demais campos ignorados |
| `vynamp-boot-background` | ausente | string CSS de cor | ler somente se string não vazia; ausência mantém fallback |
| `vynamp-dsp-presets-v1` | `[]` | array de presets | validar version/hash/graph e limitar 20/2 MiB; inválido vira [] |
| `vynamp-dsp-ui-v1` | estado inicial do workspace | objeto JSON | aceitar version 1 e limites de macro/módulo; inválido usa inicial |
| `vynamp-favorites-v1` | `{"version":1,"keys":[]}` | objeto versionado | aceitar strings até 5000; inválido/extra é descartado |
| `vynamp-faithful-layout-v1` | ausente | marcador string | se existir e v2 não existir, migrar layout para v2 |
| `vynamp-faithful-layout-v2` | ausente | marcador string | marcador de migração; não reprocessar se presente |
| `vynamp-graph-before-dsp36-v1` | ausente | string JSON opaca | somente salvar snapshot legado uma vez; não migrar novamente |
| `vynamp-graph-before-shared-eq-v1` | ausente | string JSON opaca | somente salvar snapshot legado uma vez |
| `vynamp-modular-graph-v1` | grafo inicial | objeto JSON de grafo | validar grafo e limite 2 MiB; inválido usa rota limpa |
| `vynamp-modular-graph-views-v1` | `{}` | objeto por modo de viewport | aceitar x/y/scale finitos e limitar scale .25..4 |
| `vynamp-inline-lyrics-v1` | `{"version":1,"enabled":true,"instrumental":[]}` | objeto versionado | aceitar version 1, strings limitadas; inválido usa defaults |
| `vynamp-instrument-finish-v1` | `integrated` | enum string | aceitar apenas modos conhecidos; inválido vira integrated |
| `vynamp-meter-before-curation-v1` | ausente | string de arquivo | gravar somente na migração inicial; preservar depois |
| `vynamp-neon-colours-v1` | `{"version":1,"themes":{}}` | objeto versionado | aceitar cores do catálogo por tema; demais valores viram herdado |
| `vynamp-playlists-v1` | `[]` | array de playlists | limitar 100 playlists/5000 entradas e comprimentos; inválido descarta item |
| `vynamp-properties-window37` | `{"width":320,"floating":false,"x":0,"y":160,"height":580}` | objeto numérico | aceitar números finitos e floating booleano; demais campos preservados apenas na sessão |
| `vynamp-radio-catalog-cache-v1` | `{}` | objeto URL -> cache versionado | limitar 3 URLs e validar catálogo; inválido é ignorado |
| `vynamp-radio-catalog-url-v1` | string vazia | URL string | aceitar somente http/https sem credenciais; inválida volta vazia |
| `vynamp-reference-settings` | objeto com theme 0, meter 0, volume 0, density comfortable, fontScale 100, touch/reducedMotion/eqEnabled/meterOff false, fps 30, eqBands 10 zeros, eqPreamp 0 | objeto estruturado | limitar enums/números e usar default por campo |
| `vynamp-restore-compare-v1` | `{"mode":"off","split":0.5}` | objeto mode/split | validar modo e limitar split 0..1 |
| `vynamp-restore-guide-v1` | `false` | string booleana | somente `true` habilita; qualquer outro valor é false |
| `vynamp-restore-prefs-v1` | defaults dc/hum/gate/threshold/click/clickThreshold | objeto de ferramentas | aceitar somente tipos dos defaults; inválido retorna defaults |
| `vynamp-restore-presets-v1` | `[]` | array de presets JSON | validar preset e limitar coleção; inválido é descartado |
| `vynamp-restore-projects-v1` | `{}` | objeto fingerprint -> projeto | limitar a 12 projetos; inválido/ausente usa vazio |
| `vynamp-visualizer-favorites-v1` | `{"meters":[],"waves":[]}` | objeto com dois arrays string | limitar 32 itens por categoria; inválido usa arrays vazios |
| `vynamp-vinyl-history37` | `{}` | objeto faixa -> histórico | aceitar números finitos, limitar wear 0..100 e disc >=1 |
| `vynamp-waveform-config-v1` | defaults por estilo | objeto estilo -> configuração | aceitar campos conhecidos do estilo; ausência usa defaults |
| `vynamp-waveform-style-v1` | `original` | enum string | aceitar somente modos do catálogo; inválido vira original |
| `vynamp-web-radios-v1` | `[]` | array de estações | validar estação e limitar 40; inválido é descartado |

A gravação/migração no produto é escopo da TASK-E02-06.
