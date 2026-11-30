"""Crea latest.json per l'aggiornamento automatico di Tauri, dagli installer firmati nella cartella data.
Uso: python tools/crea_latest.py <cartella_artifact> <versione> <repo> > latest.json
Cerca i file *.sig: la firma sta nel .sig, l'installer è il file con lo stesso nome senza .sig."""
import json, os, sys, datetime
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from changelog import sezione

cartella, versione, repo = sys.argv[1], sys.argv[2], sys.argv[3]

def piattaforma(percorso):
    p = percorso.replace('\\', '/').lower()
    if '/nsis/' in p and p.endswith('.exe'): return 'windows-x86_64'
    if '/appimage/' in p and p.endswith('.appimage'): return 'linux-x86_64'
    if '/macos/' in p and p.endswith('.app.tar.gz'): return 'darwin-aarch64'
    return None

piattaforme = {}
for r, _, files in os.walk(cartella):
    for f in files:
        if not f.endswith('.sig'): continue
        inst = os.path.join(r, f[:-4])
        pf = piattaforma(inst)
        if pf and os.path.exists(inst):
            nome = os.path.basename(inst)
            piattaforme[pf] = {'signature': open(os.path.join(r, f), encoding='utf-8').read().strip(),
                               'url': f'https://github.com/{repo}/releases/download/v{versione}/{nome}'}
if not piattaforme:
    sys.exit('nessun installer firmato trovato in ' + cartella)
print(json.dumps({'version': versione, 'notes': sezione(versione),
                  'pub_date': datetime.datetime.now(datetime.timezone.utc).strftime('%Y-%m-%dT%H:%M:%SZ'),
                  'platforms': piattaforme}, ensure_ascii=False, indent=2))
