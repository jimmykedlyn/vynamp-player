# Roteiros de interação — TASK-E02-14

Fonte: pin `0d9860b901510021bcca4c31a25014373ea7c452`; controles são tags interativas reais ou botões criados por módulos.

| Controle/ação | Teclado | Ponteiro | Toque | Estado esperado verificável |
|---|---|---|---|---|
| main-menu-button | Tab; Enter/Space | click `main-menu-button` | touch `main-menu-button` | Given popover fechado → activate → `main-menu` abre (`:popover-open`) e o primeiro `menuitem` recebe foco |
| theme | Tab; ArrowUp/Down in select | click `theme` select | toque em `theme` | Given `theme` index 0 → escolher 1 → `data-skin` muda e `vynamp-boot-background` é gravado com o token de fundo |
| open | Tab; Enter/Space | click `open` | touch `open` | Given estado inicial → activate → foco permanece em `open` e o observável do handler (`aria-pressed`/`value`/`textContent`) muda conforme `inventario.json` |
| preferences | Tab; Enter/Space | click `preferences` | touch `preferences` | Given estado inicial → activate → foco permanece em `preferences` e o observável do handler (`aria-pressed`/`value`/`textContent`) muda conforme `inventario.json` |
| help | Tab; Enter/Space | click `help` | touch `help` | Given estado inicial → activate → foco permanece em `help` e o observável do handler (`aria-pressed`/`value`/`textContent`) muda conforme `inventario.json` |
| favorite | Tab; Enter/Space | click `favorite` | touch `favorite` | Given estado inicial → activate → foco permanece em `favorite` e o observável do handler (`aria-pressed`/`value`/`textContent`) muda conforme `inventario.json` |
| meter-options | Tab; Enter/Space or Ctrl+Shift+V | click `meter-options` | touch `meter-options` | Given menu oculto → activate → `meter-menu.hidden=false` e o item `[data-meter]` ativo recebe foco |
| meter-off | Tab; Enter/Space | click `meter-off` | touch `meter-off` | Given estado inicial → activate → foco permanece em `meter-off` e o observável do handler (`aria-pressed`/`value`/`textContent`) muda conforme `inventario.json` |
| meter-stage | Tab; Enter/Space | click `meter-stage` | touch `meter-stage` | Given estado inicial → activate → foco permanece em `meter-stage` e o observável do handler (`aria-pressed`/`value`/`textContent`) muda conforme `inventario.json` |
| enlarge | Tab; Enter/Space | click `enlarge` | touch `enlarge` | Given `meter-dialog` fechado → activate → `meter-dialog.open=true` e `large-meter` visível |
| play-all | Tab; Enter/Space | click `play-all` | touch `play-all` | Given 8 results → activate → `queue-count` mostra todas as faixas e `play-state` vira Reproduzindo |
| search | Ctrl+F or /; type text | click `search` and type | touch `search` | Given consulta vazia → digitar "Velvet" → `result-count` e `library` mostram somente correspondências |
| sort | Tab; Enter/Space | click `sort` | touch `sort` | Given estado inicial → activate → foco permanece em `sort` e o observável do handler (`aria-pressed`/`value`/`textContent`) muda conforme `inventario.json` |
| clear-queue | Tab; Enter/Space | click `clear-queue` | touch `clear-queue` | Given fila com próximas → activate → fila truncada, `undo.hidden=false` e foco em `undo` |
| queue-list | Tab; Alt+ArrowUp/Down na linha com foco | click botões A seguinte/cima/baixo em `queue-list` | touch botões da linha em `queue-list` | Given fila com próximas → Alt+ArrowDown → ordem muda e `.queue-more` recebe foco com anúncio |
| undo | Tab; Enter/Space | click `undo` | touch `undo` | Given `undo` visível → activate → fila restaurada e foco em `clear-queue` |
| previous | Tab; Enter/Space | click `previous` | touch `previous` | Given estado inicial → activate → foco permanece em `previous` e o observável do handler (`aria-pressed`/`value`/`textContent`) muda conforme `inventario.json` |
| play | Tab; Enter/Space | click `play` | touch `play` | Given estado inicial → activate → foco permanece em `play` e o observável do handler (`aria-pressed`/`value`/`textContent`) muda conforme `inventario.json` |
| next | Tab; Enter/Space | click `next` | touch `next` | Given estado inicial → activate → foco permanece em `next` e o observável do handler (`aria-pressed`/`value`/`textContent`) muda conforme `inventario.json` |
| stop | Tab; Enter/Space | click `stop` | touch `stop` | Given estado inicial → activate → foco permanece em `stop` e o observável do handler (`aria-pressed`/`value`/`textContent`) muda conforme `inventario.json` |
| seek | Tab; ArrowLeft/Right/Home/End | arraste o thumb | toque no range | Given posição 0 → ArrowRight → `seek` `aria-valuetext` sai de "0:00 de 4:32" |
| mute | Tab; Enter/Space | click `mute` | touch `mute` | Given estado inicial → activate → foco permanece em `mute` e o observável do handler (`aria-pressed`/`value`/`textContent`) muda conforme `inventario.json` |
| volume | Tab; ArrowUp/Down | arraste o thumb | toque no range | Given volume 50 → ArrowUp → `volume-value` mostra "51%" |
| shuffle | Tab; Enter/Space | click `shuffle` | touch `shuffle` | Given estado inicial → activate → foco permanece em `shuffle` e o observável do handler (`aria-pressed`/`value`/`textContent`) muda conforme `inventario.json` |
| repeat | Tab; Enter/Space | click `repeat` | touch `repeat` | Given estado inicial → activate → foco permanece em `repeat` e o observável do handler (`aria-pressed`/`value`/`textContent`) muda conforme `inventario.json` |
| eq-open | Tab; Enter/Space | click `eq-open` | touch `eq-open` | Given estado inicial → activate → foco permanece em `eq-open` e o observável do handler (`aria-pressed`/`value`/`textContent`) muda conforme `inventario.json` |
| files | Tab; Enter/Space | click `files` | touch `files` | Given estado inicial → activate → foco permanece em `files` e o observável do handler (`aria-pressed`/`value`/`textContent`) muda conforme `inventario.json` |
| close-meter | Tab; Enter/Space or Escape | click `close-meter` | touch `close-meter` | Given `meter-dialog` aberto → activate → `meter-dialog.open=false` e o instrumento volta para `meter-stage` |
| close-preferences | Tab; Enter/Space or Escape | click `close-preferences` | touch `close-preferences` | Given `preferences-dialog` aberto → activate → `preferences-dialog.open=false` |
| density | Tab; ArrowUp/Down | click `density` select | toque em `density` | Given density comfortable → escolher compact → `data-density="compact"` no `html` |
| font-scale | Tab; ArrowUp/Down | click `font-scale` select | toque em `font-scale` | Given 100 → escolher 125 → `--font-scale` vale 1.25 no `html` |
| touch-mode | Tab; Space | click em `touch-mode` | toque em `touch-mode` | Given desmarcado → activate → `touch-mode.checked=true` e `data-touch="true"` |
| reduce-motion | Tab; Space | click em `reduce-motion` | toque em `reduce-motion` | Given desmarcado → activate → `reduce-motion.checked=true` e `data-reduced-motion="true"` |
| meter-fps | Tab; ArrowUp/Down | click `meter-fps` select | toque em `meter-fps` | Given 30 → escolher 60 → `meter-fps.value="60"` |
| preferences-meter | Tab; Enter/Space | click `preferences-meter` | touch `preferences-meter` | Given estado inicial → activate → foco permanece em `preferences-meter` e o observável do handler (`aria-pressed`/`value`/`textContent`) muda conforme `inventario.json` |
| preferences-eq | Tab; Enter/Space | click `preferences-eq` | touch `preferences-eq` | Given estado inicial → activate → foco permanece em `preferences-eq` e o observável do handler (`aria-pressed`/`value`/`textContent`) muda conforme `inventario.json` |
| restore-appearance | Tab; Enter/Space | click `restore-appearance` | touch `restore-appearance` | Given estado inicial → activate → foco permanece em `restore-appearance` e o observável do handler (`aria-pressed`/`value`/`textContent`) muda conforme `inventario.json` |
| close-eq | Tab; Enter/Space or Escape | click `close-eq` | touch `close-eq` | Given `eq-dialog` aberto → activate → `eq-dialog.open=false` |
| eq-enabled | Tab; Enter/Space | click `eq-enabled` | touch `eq-enabled` | Given estado inicial → activate → foco permanece em `eq-enabled` e o observável do handler (`aria-pressed`/`value`/`textContent`) muda conforme `inventario.json` |
| eq-reset | Tab; Enter/Space | click `eq-reset` | touch `eq-reset` | Given estado inicial → activate → foco permanece em `eq-reset` e o observável do handler (`aria-pressed`/`value`/`textContent`) muda conforme `inventario.json` |
| eq-preamp | Tab; ArrowLeft/Right/Home/End | arraste o thumb | toque no range | Given preamp 0 → ArrowRight → `eq-preamp-value` mostra "0,5 dB" |
| library-filter-toggle | Tab; Enter/Space | click `library-filter-toggle` | touch `library-filter-toggle` | Given estado inicial → activate → foco permanece em `library-filter-toggle` e o observável do handler (`aria-pressed`/`value`/`textContent`) muda conforme `inventario.json` |
| playlists-open | Tab; Enter/Space | click `playlists-open` | touch `playlists-open` | Given estado inicial → activate → foco permanece em `playlists-open` e o observável do handler (`aria-pressed`/`value`/`textContent`) muda conforme `inventario.json` |
| playlist-exit | Tab; Enter/Space | click `playlist-exit` | touch `playlist-exit` | Given estado inicial → activate → foco permanece em `playlist-exit` e o observável do handler (`aria-pressed`/`value`/`textContent`) muda conforme `inventario.json` |
| selection-next | Tab; Enter/Space | click `selection-next` | touch `selection-next` | Given estado inicial → activate → foco permanece em `selection-next` e o observável do handler (`aria-pressed`/`value`/`textContent`) muda conforme `inventario.json` |
| selection-queue | Tab; Enter/Space | click `selection-queue` | touch `selection-queue` | Given estado inicial → activate → foco permanece em `selection-queue` e o observável do handler (`aria-pressed`/`value`/`textContent`) muda conforme `inventario.json` |
| selection-save | Tab; Enter/Space | click `selection-save` | touch `selection-save` | Given estado inicial → activate → foco permanece em `selection-save` e o observável do handler (`aria-pressed`/`value`/`textContent`) muda conforme `inventario.json` |
| selection-clear | Tab; Enter/Space | click `selection-clear` | touch `selection-clear` | Given estado inicial → activate → foco permanece em `selection-clear` e o observável do handler (`aria-pressed`/`value`/`textContent`) muda conforme `inventario.json` |
| radio-add-form | Tab; Enter/Space | click `radio-add-form` | touch `radio-add-form` | Given estado inicial → activate → foco permanece em `radio-add-form` e o observável do handler (`aria-pressed`/`value`/`textContent`) muda conforme `inventario.json` |
| radio-name | Tab; Enter/Space | click `radio-name` | touch `radio-name` | Given estado inicial → activate → foco permanece em `radio-name` e o observável do handler (`aria-pressed`/`value`/`textContent`) muda conforme `inventario.json` |
| radio-url | Tab; Enter/Space | click `radio-url` | touch `radio-url` | Given estado inicial → activate → foco permanece em `radio-url` e o observável do handler (`aria-pressed`/`value`/`textContent`) muda conforme `inventario.json` |
| radio-search | Tab; Enter/Space | click `radio-search` | touch `radio-search` | Given estado inicial → activate → foco permanece em `radio-search` e o observável do handler (`aria-pressed`/`value`/`textContent`) muda conforme `inventario.json` |
| radio-catalog-url | Tab; Enter/Space | click `radio-catalog-url` | touch `radio-catalog-url` | Given estado inicial → activate → foco permanece em `radio-catalog-url` e o observável do handler (`aria-pressed`/`value`/`textContent`) muda conforme `inventario.json` |
| folder-map | Tab; Enter/Space | click `folder-map` | touch `folder-map` | Given estado inicial → activate → foco permanece em `folder-map` e o observável do handler (`aria-pressed`/`value`/`textContent`) muda conforme `inventario.json` |
| folder-picker | Tab; Enter/Space | click `folder-picker` | touch `folder-picker` | Given estado inicial → activate → foco permanece em `folder-picker` e o observável do handler (`aria-pressed`/`value`/`textContent`) muda conforme `inventario.json` |
| folder-search | Tab; Enter/Space | click `folder-search` | touch `folder-search` | Given estado inicial → activate → foco permanece em `folder-search` e o observável do handler (`aria-pressed`/`value`/`textContent`) muda conforme `inventario.json` |
| folder-remove | Tab; Enter/Space | click `folder-remove` | touch `folder-remove` | Given estado inicial → activate → foco permanece em `folder-remove` e o observável do handler (`aria-pressed`/`value`/`textContent`) muda conforme `inventario.json` |
| folder-more | Tab; Enter/Space | click `folder-more` | touch `folder-more` | Given estado inicial → activate → foco permanece em `folder-more` e o observável do handler (`aria-pressed`/`value`/`textContent`) muda conforme `inventario.json` |
| lyrics-menu-button | Tab; Enter/Space | click `lyrics-menu-button` | touch `lyrics-menu-button` | Given estado inicial → activate → foco permanece em `lyrics-menu-button` e o observável do handler (`aria-pressed`/`value`/`textContent`) muda conforme `inventario.json` |
| lyrics-import-inline | Tab; Enter/Space | click `lyrics-import-inline` | touch `lyrics-import-inline` | Given estado inicial → activate → foco permanece em `lyrics-import-inline` e o observável do handler (`aria-pressed`/`value`/`textContent`) muda conforme `inventario.json` |
| lyrics-full-close | Tab; Enter/Space | click `lyrics-full-close` | touch `lyrics-full-close` | Given estado inicial → activate → foco permanece em `lyrics-full-close` e o observável do handler (`aria-pressed`/`value`/`textContent`) muda conforme `inventario.json` |
| dsp-enabled | Tab; Enter/Space | click `dsp-enabled` | touch `dsp-enabled` | Given estado inicial → activate → foco permanece em `dsp-enabled` e o observável do handler (`aria-pressed`/`value`/`textContent`) muda conforme `inventario.json` |

## Ações derivadas dos listeners reais

| Ação | Teclado | Ponteiro | Toque | Estado esperado verificável |
|---|---|---|---|---|
| play-toggle | Space (no field focused) | click `play` | toque no controle `play` | Given initial state → action → state.playing toggles; play-state text Reproduzindo/Pausado |
| stop | Enter/Space on Stop | click `stop` | toque no controle `stop` | Given initial state → action → position=0, mediaStatus=idle, play-state Parado |
| previous | Alt+Left or Enter/Space on Previous | click `previous` | toque no controle `previous` | Given initial state → action → queue cursor moves to previous track or position reset after 3s |
| next | Alt+Right or Enter/Space on Next | click `next` | toque no controle `next` | Given initial state → action → queue cursor moves to next track |
| seek-input | ArrowLeft/Right/Home/End on seek range | drag seek thumb | toque no controle `seek` | Given initial state → action → seek.value and aria-valuetext show new position |
| volume-input | ArrowUp/Down on volume range | drag volume thumb | toque no controle `volume` | Given initial state → action → volume-value shows percentage |
| mute-toggle | M or Enter/Space on mute | click `mute` | toque no controle `mute` | Given initial state → action → aria-pressed toggles; mute label Silenciar/Restaurar volume |
| shuffle-toggle | Enter/Space on shuffle | click `shuffle` | toque no controle `shuffle` | Given initial state → action → aria-pressed toggles; aria-label updates Ativar/Desativar ordem aleatória |
| repeat-cycle | Enter/Space on repeat | click `repeat` | toque no controle `repeat` | Given initial state → action → repeat-label cycles desligada/fila/faixa; aria-pressed true when >0 |
| favorite-toggle | Enter/Space on favorite | click `favorite` | toque no controle `favorite` | Given initial state → action → aria-pressed toggles; announce Adicionada/Removida dos favoritos |
| meter-step | Enter/Space/V; Shift+V for prev | click `meter-stage`; Shift+click prev | toque no controle `meter-stage` | Given initial state → action → meter model title changes; aria-label announces new meter |
| meter-menu-open | Ctrl+Shift+V or Enter/Space on meter-options | click `meter-options` | toque no controle `meter-options` | Given initial state → action → meter-menu opens, aria-expanded true, focus on active item |
| meter-menu-nav | ArrowUp/Down/Home/End; Escape closes | click menu item | toque no controle `meter-menu` | Given initial state → action → focus moves through items or menu closes on Escape |
| search-filter | type or / (focuses) | click `search` field | toque no controle `search` | Given initial state → action → result-count recalculated; library re-renders filtered |
| sort-change | ArrowUp/Down on select | click `sort` dropdown | toque no controle `sort` | Given initial state → action → results reordered by selected sort |
| open-files | Ctrl+O | click `open` | toque no controle `open` | Given initial state → action → file picker opens; selected files enqueued |
| preferences-open | Ctrl+P or Enter/Space on preferences | click `preferences` | toque no controle `preferences` | Given initial state → action → preferences-dialog opens with Aparência panel active |
| preferences-nav | ArrowUp/Down/Home/End on nav buttons | click section button | toque no controle `preferences-nav` | Given initial state → action → active button aria-pressed true; corresponding data-pref-panel shown |
| eq-toggle | Enter/Space on eq-enabled | click `eq-enabled` | toque no controle `eq-enabled` | Given initial state → action → text toggles EQ ligado/desligado; eq-badge shows/hides |
| eq-reset | Enter/Space on eq-reset | click `eq-reset` | toque no controle `eq-reset` | Given initial state → action → eqBands all 0; eqPreamp 0; eq-status shows Flat · desligado |
| wave-style-menu | Shift+F10 or ContextMenu on seek; ArrowUp/Down/Home/End in menu; Escape closes | right-click `seek` area | toque no controle `seek` | Given initial state → action → waveform-style-menu opens; focus on checked item; Escape restores focus to seek |
| queue-reorder | Alt+ArrowUp/Down on row | click A seguinte/up/down or drag grip | toque no controle `queue-list` | Given initial state → action → queue order changes; focus stays on moved row |
| playlist-save | Enter/Space on selection-save | click selection-save | toque no controle `playlists-open` | Given initial state → action → playlists dialog opens with selection; name saved appears |
| radio-play | Enter/Space on station row | click station play button | toque no controle `radio-play` | Given initial state → action → radio-feedback shows Conectando then Reproduzindo X or error |
| folder-nav | Enter/Space on folder/file | click folder or file | toque no controle `folder-entry-main` | Given initial state → action → folder navigates or file becomes current track |
| lyrics-mode | Enter/Space opens; ArrowUp/Down; Escape closes | click lyrics-menu-button | toque no controle `lyrics-menu-button` | Given initial state → action → popover opens; focus on checked item; selection updates aria-checked |
| play-all | Enter/Space on play-all | click `play-all` | toque no controle `play-all` | Given initial state → action → queue becomes all results; first track plays |
| undo-clear | Enter/Space on undo | click `undo` | toque no controle `undo` | Given initial state → action → queue restored to undo snapshot; clear-queue focused; announce Fila restaurada |
| enlarge-meter | Enter/Space on enlarge | click `enlarge` | toque no controle `enlarge` | Given initial state → action → meter-dialog opens with large-meter; close-meter visible |
| close-meter | Enter/Space or Escape | click `close-meter` | toque no controle `close-meter` | Given initial state → action → meter-dialog closes; meter-stage restored |
| theme-change | ArrowUp/Down on select | click `theme` dropdown | toque no controle `theme` | Given initial state → action → skin applied; boot-background saved; announce skin name |

## Limitação

O roteiro de toque cobre Android/iOS; nenhum dispositivo Android está disponível nesta execução. Isso é limitação registrada, não aprovação.
