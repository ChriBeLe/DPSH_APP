// Golden test: fotografa i numeri del motore di calcolo JS attuale (src/js/012 + 015).
// Il motore Rust (Fase 2) deve dare gli stessi numeri. Non usa un motore nuovo: legge dist/DPSH.html.
//   python build.py && node app-tauri/golden/genera.js          scrive i file *.json qui accanto
//   node app-tauri/golden/genera.js --verifica                  confronta, non scrive (exit 1 se cambia)
const fs = require('fs');
const path = require('path');
const RAD = path.join(__dirname, '..', '..');
const righe = fs.readFileSync(path.join(RAD, 'dist', 'DPSH.html'), 'utf8').split('\n');

function corpo(nome) {
  const i = righe.findIndex(r => r.startsWith('            function ' + nome + '('));
  if (i < 0) throw new Error('non trovata: ' + nome);
  for (let k = i + 1; k < righe.length; k++) if (righe[k] === '            }') return righe.slice(i, k + 1).join('\n');
}
const iA = righe.findIndex(r => r.includes('// ---- Tabella peso di volume Terzaghi-Peck ----'));
const iB = righe.findIndex(r => r.includes('// ---- Tassonomia litologica'));
if (iA < 0 || iB <= iA) throw new Error('blocco 012 non trovato');
const NOMI = ['profonditaAlMillimetro', 'parametriStrumento', 'faldaDaHeader', 'betaTCalcolato', 'betaTStrumento', 'rpdDiLog', 'nsptDiLog',
  'getEffectiveLithologyIn', 'getLogsPerStratoIn', 'intervalloSoloGrafico', 'stratiEffettiviProva', 'ensureParametriAvanzati'];
const api = new Function(NOMI.map(corpo).join('\n\n') + '\n' + righe.slice(iA, iB).join('\n') +
  '\nreturn {betaTStrumento,faldaDaHeader,parametriStrumento,rpdDiLog,nsptDiLog,stratiEffettiviProva,CATEGORIE,elaboraStratiProva};')();

// 'elaborati' contiene gia' tutti i candidati (ogni autore) di ogni categoria, per strato.
// `scelta` = indice d'autore scelto in tutte le categorie (prova il candidato selezionato, il peso scelto e i derivati K0/Poisson).
function elabora(logs, strati, strumento, stepCm, falda, betaT, modo, scelta) {
  const pa = () => (scelta == null ? {} : Object.fromEntries(api.CATEGORIE.map(c => [c.id, { autoreIndex: scelta }])));
  const st = strati.map(s => ({ id: s.id, name: s.name, behavior: modo === 'reale' ? s.behavior : modo, parametriAvanzati: pa() }));
  const intervalli = logs.map(l => ({ start: l.start, end: l.end, colpi: l.colpi, nspt: api.nsptDiLog(l, betaT, falda), rpd: api.rpdDiLog(l, strumento, stepCm) }));
  const eff = api.stratiEffettiviProva(logs, st, strumento, stepCm, falda);
  return { betaT, intervalli, strati_effettivi: eff.map(e => ({ ...e, strato: undefined })), elaborati: api.elaboraStratiProva(eff, falda) };
}

const casi = {};
const metti = (nome, ingresso, modo, scelta) => {
  const { strumento, stepCm, falda, logs, strati } = ingresso;
  const betaT = api.betaTStrumento(strumento, stepCm);
  casi[nome] = { ingresso, modo, scelta: scelta ?? null, ...elabora(logs, strati, strumento, stepCm, falda, betaT, modo, scelta) };
};
// 1. Foglio di riferimento dell'utente (Template DPSH_v1.5.ods): come nel foglio, tutti incoerenti, tutti coesivi.
{
  const D = JSON.parse(fs.readFileSync(path.join(RAD, 'test', 'dati', 'foglio_dpsh_v15_valori.json'), 'utf8'));
  const S = D.strumento;
  const strumento = { pesoMassa: S.pesoMassa, pesoAsta: S.pesoAsta, pesoSistema: S.pesoSistema, volata: S.volata, areaPunta: S.areaPunta };
  const stepCm = S.passo * 100, falda = { faldaDa: S.faldaDa, faldaA: S.faldaA };
  const logs = []; let prec = 0, k = 0;
  D.intervalli.forEach(iv => {
    while (k < D.strati.length - 1 && iv.fine > D.strati[k].a) k++;
    logs.push({ start: prec, end: iv.fine, colpi: iv.colpi, asta: iv.asta, lithology: 'S' + (k + 1) });
    prec = iv.fine;
  });
  const strati = D.strati.map((s, i) => ({ id: 'S' + (i + 1), name: s.nome, behavior: s.coesivo ? 'coesivo' : 'incoerente' }));
  const ingresso = { strumento, stepCm, falda, logs, strati };
  for (const modo of ['reale', 'incoerente', 'coesivo']) metti('foglio_v15_' + modo, ingresso, modo);
  for (const sc of [0, 1, 3]) metti('foglio_v15_reale@scelta' + sc, ingresso, 'reale', sc);
}
// 2. Progetto di esempio (Nardo): ogni prova, strati con scelta automatica.
{
  const P = JSON.parse(fs.readFileSync(path.join(RAD, 'esempi', 'Progetto_esempio_Nardo_con_DTM.json'), 'utf8'));
  for (const [id, sv] of Object.entries(P.surveys)) {
    const strumento = sv.instrument, stepCm = sv.settings.stepCm || 20;
    const falda = api.faldaDaHeader(sv.header);
    const logs = sv.logs.map(l => ({ ...l }));
    const strati = P.strati.map(s => ({ id: s.id, name: s.name, behavior: s.behavior }));
    const nome = 'nardo_' + id.split('_').slice(0, 2).join('_');
    const ingresso = { strumento, stepCm, falda, logs, strati };
    metti(nome, ingresso, 'reale');
    if (nome === 'nardo_SURV_1') {
      metti(nome + '@coesivo', ingresso, 'coesivo');
      metti(nome + '@scelta2', ingresso, 'reale', 2);
      // intervallo «Rifiuto» escluso dai calcoli (resta solo nel grafico)
      const l2 = logs.map((l, i) => (i === 5 ? { ...l, rifiutoSoloGrafico: true } : l));
      metti(nome + '+rifiuto', { ...ingresso, logs: l2 }, 'reale');
    }
  }
}

const testo = JSON.stringify(casi, (k, v) => (typeof v === 'number' && !isFinite(v) ? String(v) : v), 1);
const file = path.join(__dirname, 'golden.json');
if (process.argv.includes('--verifica')) {
  const ok = fs.existsSync(file) && fs.readFileSync(file, 'utf8') === testo;
  console.log(ok ? 'golden: identico' : 'golden: DIVERSO'); process.exit(ok ? 0 : 1);
}
fs.writeFileSync(file, testo);
console.log('scritto', file, (testo.length / 1024).toFixed(0) + ' KB,', Object.keys(casi).length, 'casi');
