// Golden test delle migrazioni del formato dati (src/js/004_ + 004b_): per ogni file d'esempio,
// il risultato di migraDati del JS attuale. Orologio fisso, cosi' gli id che nascono da Date.now()
// sono uguali ogni volta e il Rust (app-tauri/core) li deve riprodurre.
//   python build.py && node app-tauri/golden/genera_migrazioni.js [--verifica]
const fs = require('fs');
const path = require('path');
const RAD = path.join(__dirname, '..', '..');
const righe = fs.readFileSync(path.join(RAD, 'dist', 'DPSH.html'), 'utf8').split('\n');
const corpo = (nome) => {
  const i = righe.findIndex(r => r.startsWith('            function ' + nome + '('));
  if (i < 0) throw new Error('non trovata: ' + nome);
  for (let k = i + 1; k < righe.length; k++) if (righe[k] === '            }') return righe.slice(i, k + 1).join('\n');
};
const blocco = (inizio, fine) => {
  const i = righe.findIndex(r => r.startsWith(inizio));
  for (let k = i; k < righe.length; k++) if (righe[k] === fine) return righe.slice(i, k + 1).join('\n');
};
const NOMI = ['versioneDeiDati', 'migraDati', 'migrazione0a1', 'migrazione1a2', 'migrazione2a3', 'migrazione3a4', 'migrazione4a5',
  'stratiInizialiProgettoNuovo', 'versioneFileImportato', 'controllaVersioneFileImportato'];
const NOW = 1790000000000, OGGI = '2026-11-30';
const FINTA = `class Date { static now(){return ${NOW};} toISOString(){return '${OGGI}T00:00:00.000Z';} }`;
const api = new Function(FINTA + '\n' +
  righe.find(r => r.includes('const VERSIONE_SCHEMA_DATI = ')) + '\n' + righe.find(r => r.includes('const VERSIONE_SCHEMA_LETTA = ')) + '\n' +
  NOMI.map(corpo).join('\n\n') + '\n' + blocco('            const MIGRAZIONI_DATI = [', '            ];') +
  '\nreturn {' + NOMI.join(',') + ', MIGRAZIONI_DATI, VERSIONE_SCHEMA_DATI, VERSIONE_SCHEMA_LETTA};')();
const PRE = { header: { committente: '', comune: '', provaNr: '1' }, instrument: { pesoMassa: 63.5 }, settings: { stepCm: 20 } };

// Come migraDati, passo per passo, ma con una copia dei dati tra un passo e l'altro. Nel JS la prova
// creata da 0→1 condivide per riferimento settings/logs/header con i dati di partenza (e con `archive`),
// quindi 2→3 e 3→4 modificano anche quelli. E' un accidente, non un dato: il Rust non lo riproduce.
function migraIsolato(dati, versione) {
  let v = versione, d = dati; const applicate = [];
  while (v < api.VERSIONE_SCHEMA_DATI) {
    const passo = api.MIGRAZIONI_DATI.find(m => m.da === v);
    d = JSON.parse(JSON.stringify(passo.esegui(d, PRE) || d));
    d.versioneSchema = passo.a;
    applicate.push({ da: passo.da, a: passo.a, descrizione: passo.descrizione });
    v = passo.a;
  }
  return { dati: d, applicate };
}

const leggi = (...p) => JSON.parse(fs.readFileSync(path.join(RAD, ...p), 'utf8'));
const clone = (x) => JSON.parse(JSON.stringify(x));
const nardo = leggi('esempi', 'Progetto_esempio_Nardo_con_DTM.json');
const casi = [
  ['stato_v0', 0, leggi('test', 'dati', 'stato_v0.json')],
  ['backup_stato_v0', 0, leggi('test', 'dati', 'backup_stato_v0.json')],
  ['backup_archivio_v0 (state)', 0, leggi('test', 'dati', 'backup_archivio_v0.json').state],
  ['progetto_v0 importato', 0, { versioneSchema: 0, projects: { p: leggi('test', 'dati', 'progetto_v0.json') } }],
  ['nardo importato (v3)', 3, { versioneSchema: 3, projects: { [nardo.id]: nardo } }],
  ['prova sciolta', 0, { header: { comune: 'Sava', provaNr: '4', date: '2024-05-02' }, logs: [{ start: 0, end: 0.2, colpi: 3 }], settings: { operator: 'Rossi' } }],
  ['prova sciolta senza data ne strati', 0, { header: { comune: '' }, currentCount: 0, currentRod: 0 }],
  ['archivio per comune', 0, { archive: {
    a: { header: { comune: 'Nardò', provaNr: '1' }, logs: [] }, b: { header: { comune: 'Nardò', provaNr: 2 }, logs: [] },
    c: { header: { comune: 'Città 😀 x/y', committente: 'C' }, settings: { operator: 'Bianchi' }, currentCount: 7 }, d: { header: {} } } }],
  ['archivio senza progetti', 0, { projects: {}, header: { comune: '', provaNr: '1' }, logs: [], archive: {} }],
  ['2 a 3: impostazioni', 2, { versioneSchema: 2, settings: { expandedMode: true, compactMode: false, altro: 1 },
    projects: { p: { surveys: { s: { settings: { expandedMode: true, x: 2 } }, t: { settings: null }, u: {} } } } }],
  ['3 a 4: millimetri', 3, { versioneSchema: 3, currentDepthStart: 1.9999999999999998, logs: [{ start: 0.2, end: 1.9999999999999998 }, { start: -0.0005, end: 'x' }, { end: null }],
    projects: { p: { surveys: { s: { currentDepthStart: 0.30000000000000004, logs: [{ start: 2.0004999, end: 2.4995 }] } } } } }],
  ['gia alla versione attuale', 5, { versioneSchema: 5, projects: {} }],
].map(([nome, v, dati]) => {
  const ingresso = clone(dati), e = migraIsolato(clone(dati), v);
  return { nome, versione: v, ingresso, uscita: e.dati, applicate: e.applicate };
});
const controlli = [null, 0, 3, 5, 6].map(v => {
  let esito = 'ok'; try { api.controllaVersioneFileImportato(v); } catch (e) { esito = e.message; }
  return { versione: v, esito };
});
const versioni = [{}, { versioneSchema: 3 }, { versioneSchema: '1' }, { versioneSchema: 1.5 }, { versioneSchema: -1 }, null, 'x', { state: { versioneSchema: 4 } }]
  .map(x => ({ ingresso: x, dati: api.versioneDeiDati(x), file: api.versioneFileImportato(x) }));

const testo = JSON.stringify({ orologio: { nowMs: NOW, oggi: OGGI }, predefiniti: PRE, casi, controlli, versioni }, null, 1);
const file = path.join(__dirname, 'migrazioni.json');
if (process.argv.includes('--verifica')) {
  const ok = fs.existsSync(file) && fs.readFileSync(file, 'utf8') === testo;
  console.log(ok ? 'migrazioni: identico' : 'migrazioni: DIVERSO'); process.exit(ok ? 0 : 1);
}
fs.writeFileSync(file, testo);
console.log('scritto', file, (testo.length / 1024).toFixed(0) + ' KB,', casi.length, 'casi');
