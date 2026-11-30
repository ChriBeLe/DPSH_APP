# DPSH con Tauri (Fase 0)

Stessa app HTML di oggi in una finestra Tauri 2. Non cambia `src/`, `web/` né `desktop/` (Electron resta).

## Costruire sul PC
    python build.py && python app-tauri/prepara.py
    cargo install tauri-cli --version "^2" --locked   # una volta
    cd app-tauri && cargo tauri build                 # o: cargo tauri dev
Linux: servono `libwebkit2gtk-4.1-dev libsoup-3.0-dev libgtk-3-dev librsvg2-dev patchelf`.
Con GitHub Actions: workflow "DPSH Tauri (PC)" → Run workflow; gli installer escono come artifact (Linux, Windows, macOS).

## Ponte JS → Rust
`prepara.py` compila `wasm/` (il motore Rust per il browser) e, **solo nella copia** `frontend/index.html`, fa passare `elaboraStratiProva` dal Rust. Se il wasm non parte o dà errore, l'app usa il suo JS di sempre. `src/` e `dist/` non cambiano. `python app-tauri/prepara.py --senza-rust` fa la copia senza ponte.
`node app-tauri/golden/prova_ponte.js` confronta il wasm con il golden (serve prima `cargo build -p dpsh-wasm --target wasm32-unknown-unknown --release`).
Limite: la prova è sul wasm e sul caricamento della pagina; il percorso completo dalle schermate non è ancora provato.

## Golden test
`core/` = libreria Rust `dpsh-core` (Fase 1: versione dello schema e migrazioni 0→5, porting di `004_` e `004b_`). `cargo test -p dpsh-core` (da `app-tauri/`; include il motore di calcolo della Fase 2: `calcolo.rs` e `formule.rs`, 6238 numeri confrontati con `golden/golden.json`) confronta il Rust con `golden/migrazioni.json`, generato dal JS con `node app-tauri/golden/genera_migrazioni.js`.

`golden/golden.json` = numeri del motore JS attuale (012 + 015) sul foglio `Template DPSH_v1.5` e sulle 4 prove di Nardò: colpi, Nspt, Rpd, strati e tutte le correlazioni per ogni autore.
    python build.py && node app-tauri/golden/genera.js --verifica
Il motore Rust (Fase 2) deve dare gli stessi numeri. Se cambia il motore JS di proposito, rigenera con `node app-tauri/golden/genera.js`.

## Android
Non ancora. Serve Android SDK/NDK: da decidere con Romeo se su GitHub Actions o sul suo PC.

## Aggiornamento automatico (0.2.0)
All'avvio la app cerca `latest.json` nell'ultima release di GitHub (`plugins.updater` in `src-tauri/tauri.conf.json`). Se c'è una versione nuova mostra le note e, con un clic, scarica, installa e riavvia. Al primo avvio dopo l'aggiornamento mostra le novità (`CHANGELOG.md`, sezione della versione).

Per fare una versione nuova: alza `version` in `tauri.conf.json` e `src-tauri/Cargo.toml`, scrivi la sezione `## X.Y.Z` in `CHANGELOG.md`, poi Actions → "DPSH Tauri (rilascio)" → Run workflow su `main`. Crea la release `vX.Y.Z` con installer firmati e `latest.json`.

Chiave di firma: una volta sola, `cargo tauri signer generate -w dpsh.key` (senza password o con). La chiave **pubblica** va in `plugins.updater.pubkey`. Quella **privata** va nei segreti del repo: `TAURI_SIGNING_PRIVATE_KEY` (contenuto del file) e `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` (vuoto se senza password). Non va mai nel repo. Se la perdi, le app già installate non si aggiornano più.
