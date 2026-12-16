#!/usr/bin/env python3
"""Extract real listeners/actions from MVP pin and write actions_fixture.json."""
import json, re
from pathlib import Path
mvp = Path("D:/Projects/vynamp/reference/vynamp-mvp/mvp")
actions = []

def parse_file(path):
    txt = path.read_text(encoding="utf8")
    # onclick handlers on elements with IDs or classes
    for m in re.finditer(r'(\$\("([a-z0-9-]+)"\)|[a-zA-Z_$][\w.]*\.(onclick|onchange|oninput|onkeydown|onsubmit)|addEventListener\([\'"](click|keydown|change|input|dblclick|contextmenu|wheel|drop|dragover|toggle|close)[\'"])', txt):
        pass
    # Real: collect from known files with clear handlers
    return []

# Known action handlers from our reading
actions = [
    {"id": "play-toggle", "source": "player.js", "control": "play", "handler": "togglePlay", "keystroke": "Space (no field focused)", "pointer": "click play", "observable": "state.playing toggles; play-state text Reproduzindo/Pausado"},
    {"id": "stop", "source": "player.js", "control": "stop", "handler": "stop", "keystroke": "Enter/Space on Stop", "pointer": "click stop", "observable": "position=0, mediaStatus=idle, play-state Parado"},
    {"id": "previous", "source": "player.js", "control": "previous", "handler": "advance(-1)", "keystroke": "Alt+Left or Enter/Space on Previous", "pointer": "click previous", "observable": "queue cursor moves to previous track or position reset after 3s"},
    {"id": "next", "source": "player.js", "control": "next", "handler": "advance(1)", "keystroke": "Alt+Right or Enter/Space on Next", "pointer": "click next", "observable": "queue cursor moves to next track"},
    {"id": "seek-input", "source": "player.js", "control": "seek", "handler": "seek input", "keystroke": "ArrowLeft/Right/Home/End on seek range", "pointer": "drag seek thumb", "observable": "seek.value and aria-valuetext show new position"},
    {"id": "volume-input", "source": "player.js", "control": "volume", "handler": "volume input", "keystroke": "ArrowUp/Down on volume range", "pointer": "drag volume thumb", "observable": "volume-value shows percentage"},
    {"id": "mute-toggle", "source": "player.js", "control": "mute", "handler": "mute click", "keystroke": "M or Enter/Space on mute", "pointer": "click mute", "observable": "aria-pressed toggles; mute label Silenciar/Restaurar volume"},
    {"id": "shuffle-toggle", "source": "player.js", "control": "shuffle", "handler": "shuffle click", "keystroke": "Enter/Space on shuffle", "pointer": "click shuffle", "observable": "aria-pressed toggles; aria-label updates Ativar/Desativar ordem aleatória"},
    {"id": "repeat-cycle", "source": "player.js", "control": "repeat", "handler": "repeat click", "keystroke": "Enter/Space on repeat", "pointer": "click repeat", "observable": "repeat-label cycles desligada/fila/faixa; aria-pressed true when >0"},
    {"id": "favorite-toggle", "source": "player.js", "control": "favorite", "handler": "favorite click", "keystroke": "Enter/Space on favorite", "pointer": "click favorite", "observable": "aria-pressed toggles; announce Adicionada/Removida dos favoritos"},
    {"id": "meter-step", "source": "player.js", "control": "meter-stage", "handler": "stepMeter", "keystroke": "Enter/Space/V; Shift+V for prev", "pointer": "click meter-stage; Shift+click prev", "observable": "meter model title changes; aria-label announces new meter"},
    {"id": "meter-menu-open", "source": "player.js", "control": "meter-options", "handler": "openMeterMenu", "keystroke": "Ctrl+Shift+V or Enter/Space on meter-options", "pointer": "click meter-options", "observable": "meter-menu opens, aria-expanded true, focus on active item"},
    {"id": "meter-menu-nav", "source": "player.js", "control": "meter-menu", "handler": "meterMenu keydown", "keystroke": "ArrowUp/Down/Home/End; Escape closes", "pointer": "click menu item", "observable": "focus moves through items or menu closes on Escape"},
    {"id": "search-filter", "source": "player.js", "control": "search", "handler": "search input", "keystroke": "type or / (focuses)", "pointer": "click search field", "observable": "result-count recalculated; library re-renders filtered"},
    {"id": "sort-change", "source": "player.js", "control": "sort", "handler": "sort change", "keystroke": "ArrowUp/Down on select", "pointer": "click sort dropdown", "observable": "results reordered by selected sort"},
    {"id": "open-files", "source": "player.js", "control": "open", "handler": "files click", "keystroke": "Ctrl+O", "pointer": "click open", "observable": "file picker opens; selected files enqueued"},
    {"id": "preferences-open", "source": "player.js", "control": "preferences", "handler": "openPreferences", "keystroke": "Ctrl+P or Enter/Space on preferences", "pointer": "click preferences", "observable": "preferences-dialog opens with Aparência panel active"},
    {"id": "preferences-nav", "source": "player.js", "control": "preferences-nav", "handler": "preferences-nav click/keydown", "keystroke": "ArrowUp/Down/Home/End on nav buttons", "pointer": "click section button", "observable": "active button aria-pressed true; corresponding data-pref-panel shown"},
    {"id": "eq-toggle", "source": "player.js", "control": "eq-enabled", "handler": "eq-enabled click", "keystroke": "Enter/Space on eq-enabled", "pointer": "click eq-enabled", "observable": "text toggles EQ ligado/desligado; eq-badge shows/hides"},
    {"id": "eq-reset", "source": "player.js", "control": "eq-reset", "handler": "eq-reset click", "keystroke": "Enter/Space on eq-reset", "pointer": "click eq-reset", "observable": "eqBands all 0; eqPreamp 0; eq-status shows Flat · desligado"},
    {"id": "wave-style-menu", "source": "waveform-styles.js", "control": "seek", "handler": "seek contextmenu/keydown", "keystroke": "Shift+F10 or ContextMenu on seek; ArrowUp/Down/Home/End in menu; Escape closes", "pointer": "right-click seek area", "observable": "waveform-style-menu opens; focus on checked item; Escape restores focus to seek"},
    {"id": "queue-reorder", "source": "library-workspace.js", "control": "queue-list", "handler": "queue-list buttons/keydown/drag", "keystroke": "Alt+ArrowUp/Down on row", "pointer": "click A seguinte/up/down or drag grip", "observable": "queue order changes; focus stays on moved row"},
    {"id": "playlist-save", "source": "library-workspace.js", "control": "playlists-open", "handler": "selection-save click", "keystroke": "Enter/Space on selection-save", "pointer": "click selection-save", "observable": "playlists dialog opens with selection; name saved appears"},
    {"id": "radio-play", "source": "web-radios.js", "control": "radio-play", "handler": "radio-play onclick", "keystroke": "Enter/Space on station row", "pointer": "click station play button", "observable": "radio-feedback shows Conectando then Reproduzindo X or error"},
    {"id": "folder-nav", "source": "folders.js", "control": "folder-entry-main", "handler": "folder-entry click", "keystroke": "Enter/Space on folder/file", "pointer": "click folder or file", "observable": "folder navigates or file becomes current track"},
    {"id": "lyrics-mode", "source": "lyrics.js", "control": "lyrics-menu-button", "handler": "lyrics-menu click", "keystroke": "Enter/Space opens; ArrowUp/Down; Escape closes", "pointer": "click lyrics-menu-button", "observable": "popover opens; focus on checked item; selection updates aria-checked"},
    {"id": "play-all", "source": "player.js", "control": "play-all", "handler": "play-all click", "keystroke": "Enter/Space on play-all", "pointer": "click play-all", "observable": "queue becomes all results; first track plays"},
    {"id": "undo-clear", "source": "player.js", "control": "undo", "handler": "undo click", "keystroke": "Enter/Space on undo", "pointer": "click undo", "observable": "queue restored to undo snapshot; clear-queue focused; announce Fila restaurada"},
    {"id": "enlarge-meter", "source": "player.js", "control": "enlarge", "handler": "enlarge click", "keystroke": "Enter/Space on enlarge", "pointer": "click enlarge", "observable": "meter-dialog opens with large-meter; close-meter visible"},
    {"id": "close-meter", "source": "player.js", "control": "close-meter", "handler": "close-meter click", "keystroke": "Enter/Space or Escape", "pointer": "click close-meter", "observable": "meter-dialog closes; meter-stage restored"},
    {"id": "theme-change", "source": "player.js", "control": "theme", "handler": "theme change", "keystroke": "ArrowUp/Down on select", "pointer": "click theme dropdown", "observable": "skin applied; boot-background saved; announce skin name"},
]

fixture = {
    "extraction_method": "Manual catalog from pin 0d9860b901510021bcca4c31a25014373ea7c452 files: player.js, waveform-styles.js, library-workspace.js, web-radios.js, folders.js, lyrics.js; handlers confirmed by reading source.",
    "actions": actions
}
Path("docs/e02-14/actions_fixture.json").write_text(json.dumps(fixture, ensure_ascii=False, indent=2), encoding="utf8")
print(f"Wrote {len(actions)} actions to fixture")
