"""Prepara il frontend di Tauri: copia dist/DPSH.html in app-tauri/frontend/index.html con il ponte al motore Rust.
Non tocca src/, web/ né dist/. Uso: python build.py && python app-tauri/prepara.py [--senza-rust]

Il ponte (ponte/ponte.js + il wasm del motore) sostituisce, solo nella copia, la funzione elaboraStratiProva:
si prova prima il Rust e, se manca o dà errore, si usa il JS di sempre."""
import base64, os, shutil, subprocess, sys

R = os.path.dirname(os.path.abspath(__file__))
da = os.path.join(R, '..', 'dist', 'DPSH.html')
if not os.path.exists(da):
    sys.exit('manca dist/DPSH.html: prima python build.py')
html = open(da, encoding='utf-8').read()

ANCORA = '            function elaboraStratiProva(strati, falda){'
SOSTITUTO = '''            function elaboraStratiProvaJs(strati, falda){'''
AVVOLGI = '''            function elaboraStratiProva(strati, falda){
                const rust = window.__dpshRust;
                if (rust && rust.pronto()) {
                    try { return rust.elabora(strati, falda); }
                    catch (e) { console.warn('Motore Rust in errore, si usa il JS:', e); }
                }
                return elaboraStratiProvaJs(strati, falda);
            }
'''

if '--senza-rust' not in sys.argv:
    if html.count(ANCORA) != 1:
        sys.exit('ancora di elaboraStratiProva non trovata esattamente una volta: il ponte va aggiornato')
    subprocess.run(['cargo', 'build', '-p', 'dpsh-wasm', '--target', 'wasm32-unknown-unknown', '--release'], cwd=R, check=True)
    wasm = open(os.path.join(R, 'target', 'wasm32-unknown-unknown', 'release', 'dpsh_wasm.wasm'), 'rb').read()
    ponte = open(os.path.join(R, 'ponte', 'ponte.js'), encoding='utf-8').read().replace('__WASM_BASE64__', base64.b64encode(wasm).decode())
    html = html.replace(ANCORA, AVVOLGI + SOSTITUTO)
    i = html.rindex('</body>')
    html = html[:i] + '<script id="ponteRust">\n' + ponte + '</script>\n' + html[i:]

# Layout PC solo per la copia Tauri: la finestra con scala Windows 125-150% vale meno di 1024 px, quindi il layout PC
# parte da 761 px (il telefono resta sotto). Poi si aggiungono gli stili e lo script della barra laterale.
html = html.replace('(min-width: 1024px)', '(min-width: 761px)')
# Il codice dell'app sta in una funzione sola: la Home «Recenti» ha bisogno di state, ordinaProgetti e openProject.
ANCORA_APP = '            function renderHomeProjects() {'
if html.count(ANCORA_APP) != 1:
    sys.exit('ancora di renderHomeProjects non trovata esattamente una volta: il ponte desktop va aggiornato')
html = html.replace(ANCORA_APP, '''            window.__dpshApp = { progetti: () => state.projects || {}, ordina: (ids, p, o) => ordinaProgetti(ids, p, o), apri: (id) => openProject(id, 'project') };
''' + ANCORA_APP)
css = open(os.path.join(R, 'desktop', 'desktop.css'), encoding='utf-8').read()
js = open(os.path.join(R, 'desktop', 'desktop.js'), encoding='utf-8').read()
import json
sys.path.insert(0, os.path.join(R, 'tools'))
from changelog import sezione
versione = json.load(open(os.path.join(R, 'src-tauri', 'tauri.conf.json'), encoding='utf-8'))['version']
cl = '<script>window.__DPSH_CHANGELOG = ' + json.dumps({'versione': versione, 'testo': sezione(versione)}).replace('</', '<\\/') + ';</script>\n'
i = html.rindex('</body>')
html = html[:i] + cl + '<style id="desktopTauri">\n' + css + '</style>\n<script id="desktopTauriJs">\n' + js + '</script>\n' + html[i:]

os.makedirs(os.path.join(R, 'frontend'), exist_ok=True)
open(os.path.join(R, 'frontend', 'index.html'), 'w', encoding='utf-8').write(html)
print('frontend/index.html pronto' + ('' if '--senza-rust' in sys.argv else ' (con motore Rust)'))
