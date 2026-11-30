# DPSH con Tauri (Fase 0)

Stessa app HTML di oggi in una finestra Tauri 2. Non cambia `src/`, `web/` né `desktop/` (Electron resta).

## Costruire sul PC
    python build.py && python app-tauri/prepara.py
    cargo install tauri-cli --version "^2" --locked   # una volta
    cd app-tauri && cargo tauri build                 # o: cargo tauri dev
Linux: servono `libwebkit2gtk-4.1-dev libsoup-3.0-dev libgtk-3-dev librsvg2-dev patchelf`.
Con GitHub Actions: workflow "DPSH Tauri (PC)" → Run workflow; gli installer escono come artifact (Linux, Windows, macOS).

## Golden test
`golden/golden.json` = numeri del motore JS attuale (012 + 015) sul foglio `Template DPSH_v1.5` e sulle 4 prove di Nardò: colpi, Nspt, Rpd, strati e tutte le correlazioni per ogni autore.
    python build.py && node app-tauri/golden/genera.js --verifica
Il motore Rust (Fase 2) deve dare gli stessi numeri. Se cambia il motore JS di proposito, rigenera con `node app-tauri/golden/genera.js`.

## Android
Non ancora. Serve Android SDK/NDK: da decidere con Romeo se su GitHub Actions o sul suo PC.
