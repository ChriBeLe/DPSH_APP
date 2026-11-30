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

os.makedirs(os.path.join(R, 'frontend'), exist_ok=True)
open(os.path.join(R, 'frontend', 'index.html'), 'w', encoding='utf-8').write(html)
print('frontend/index.html pronto' + ('' if '--senza-rust' in sys.argv else ' (con motore Rust)'))
