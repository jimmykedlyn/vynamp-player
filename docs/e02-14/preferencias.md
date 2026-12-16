# Esquema de preferências persistidas — TASK-E02-14

Fonte literal: consumidores no pin `0d9860b901510021bcca4c31a25014373ea7c452`; o inventário contém o contrato usado pelo teste.

| Chave | Default literal do consumidor | Tipo | Migração/validação do consumidor |
|---|---|---|---|
| `vynamp-advanced-eq-v1` | `{"version":1,"mode":"10","enabled":false,"scope":"session","device":"Perfil local","modes":{"10":{"preamp":0,"gains":[0,0,0,0,0,0,0,0,0,0],"filters":[]}},"presets":[],"baseline":{}}` | object | validar version=1; preservar mode, enabled, scope/device; cada modes[m] tem preamp, gains e filters; presets <=100 |
| `vynamp-brand-settings-v1` | `{"version":1,"iconFamily":"documento","colors":{}}` | object | validar version=1; iconFamily nas famílias; colors somente paleta conhecida por tema |
| `vynamp-boot-background` | `absent` | string | string CSS não vazia; ausente conserva --boot-background fallback |
| `vynamp-dsp-presets-v1` | `[]` | array | cada preset exige version=1, hash hexadecimal, id/name e graph válido; máximo 20 e 2 MiB |
| `vynamp-dsp-ui-v1` | `{"version":1,"selected":"compressor","macro":25,"master":false,"side":"A","disc":1,"wear":{},"modules":{}}` | object | preservar version=1, selected do catálogo, macro 0..100, master boolean, side A/B, disc inteiro >=1, wear válido; módulos validam fields/presets |
| `vynamp-favorites-v1` | `{"version":1,"keys":[]}` | object | version=1 e keys strings <=3000; limitar 5000; inválido/extra descartado |
| `vynamp-faithful-layout-v1` | `absent` | string | se marcador existe e v2 ausente, gravar v2=1; não repetir migração |
| `vynamp-faithful-layout-v2` | `absent` | string | marcador 1 impede migração v1 repetida |
| `vynamp-graph-before-dsp36-v1` | `absent` | string | snapshot string salvo uma vez quando gate/expander legado é detectado; chave não é lida como schema |
| `vynamp-graph-before-shared-eq-v1` | `absent` | string | snapshot string salvo uma vez durante migração do EQ compartilhado; blob não é interpretado depois |
| `vynamp-modular-graph-v1` | `{"version":1,"nodes":[],"edges":[],"settings":{"enabled":false}}` | object | validar graph model; nós/arestas e settings; JSON <=2 MiB; inválido usa rota limpa em bypass |
| `vynamp-modular-graph-views-v1` | `{}` | object | campos x,y,scale por narrow/wide; aceitar finitos e limitar scale .25..4 |
| `vynamp-inline-lyrics-v1` | `{"version":1,"enabled":true,"instrumental":[]}` | object | version=1; enabled boolean; instrumental array de strings <=2000; entradas persistidas por faixa |
| `vynamp-instrument-finish-v1` | `integrated` | string | aceitar somente integrated, frameless, ultrafine, adaptive, recessed, original |
| `vynamp-meter-before-curation-v1` | `absent` | string | salvar somente o arquivo anterior quando meter escolhido sai do catálogo; não sobrescrever |
| `vynamp-neon-colours-v1` | `{"version":1,"themes":{}}` | object | version=1; themes[skin] com partes de cor; aceitar somente ids da paleta, inválidos viram null |
| `vynamp-playlists-v1` | `[]` | array | cada item id/name/entries; máximo 100 playlists, 5000 entradas, nome <=80; item inválido descartado |
| `vynamp-properties-window37` | `{"width":320,"floating":false,"x":0,"y":160,"height":580}` | object | width/x/y/height números finitos e floating boolean; defaults por campo |
| `vynamp-radio-catalog-cache-v1` | `{}` | object | objeto URL-> {version:1,stations}; validar estação; manter no máximo 3 URLs |
| `vynamp-radio-catalog-url-v1` | `empty string` | string | aceitar somente URL http/https sem credenciais; inválida retorna string vazia |
| `vynamp-reference-settings` | `{"theme":0,"meter":0,"volume":0,"meterOff":false,"density":"comfortable","fontScale":100,"touch":false,"reducedMotion":false,"fps":30,"eqEnabled":false,"eqBands":[0,0,0,0,0,0,0,0,0,0],"eqPreamp":0}` | object | theme 0..11, meter catálogo, volume 0..1; density enum; fontScale 100/125/150/200; booleans estritos; fps 10/30/60; eqBands 10 valores -12..12; preamp -24..12 |
| `vynamp-restore-compare-v1` | `{"mode":"off","split":0.5}` | object | mode via Compare.validMode; split limitado por clampSplit; defaults off/0.5 |
| `vynamp-restore-guide-v1` | `false` | string | somente string exatamente true habilita guia; qualquer outro valor false |
| `vynamp-restore-prefs-v1` | `{"dc":false,"hum":0,"gate":false,"threshold":-45,"click":false,"clickThreshold":0.2}` | object | campos dc/hum/gate/threshold/click/clickThreshold; aceitar somente tipo do default; demais campos não persistidos |
| `vynamp-restore-presets-v1` | `[]` | array | STORAGE_KEY em restore-presets.js; objeto custom; validar nome/values pelo módulo e descartar inválidos |
| `vynamp-restore-projects-v1` | `{}` | object | fingerprint->snapshot; máximo 12 projetos; snapshot inválido não carrega |
| `vynamp-visualizer-favorites-v1` | `{"meters":[],"waves":[]}` | object | meters/waves arrays de strings; máximo 32 cada; demais valores ignorados |
| `vynamp-vinyl-history37` | `{}` | object | faixa->seconds/plays/wear/side/disc; números não negativos, wear <=100, side A/B, disc >=1 |
| `vynamp-waveform-config-v1` | `{"original":{"waveColor":"inherit"},"pulse":{"amplitude":22,"samples":256},"bars-pulse":{"bars":128,"gain":1,"smoothing":0.3}}` | object | objeto estilo->campos: original waveColor; pulse amplitude/samples; barras bars/gain/smoothing; defaults em defaultConfigs; campos desconhecidos ignorados |
| `vynamp-waveform-style-v1` | `original` | string | somente ids de modes; inválido mantém original |
| `vynamp-web-radios-v1` | `[]` | array | array de stations validadas; limitar 40; campos name/url/genre/id; item inválido descartado |

Blobs de snapshot são explicitamente opacos porque o pin só os grava como backup de migração e nunca os lê para formar o estado corrente.
