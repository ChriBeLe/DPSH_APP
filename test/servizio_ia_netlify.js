// SERVIZIO IA DI DPSH (netlify/functions/ia.mjs): la chiave del sito va a Google, mai all'app;
// solo modelli dell'elenco e origini dell'app. Fetch finto: nessuna rete.
const path = require('path');
let ok = 0, ko = 0;
const t = (n, c) => { if (c) { ok++; console.log('  ok  ' + n); } else { ko++; console.log('  KO  ' + n); } };
(async () => {
  process.env.GEMINI_API_KEY = 'CHIAVE-SITO';
  const viste = [];
  global.fetch = async (url, o) => { viste.push({ url, o }); return new Response('data: {"candidates":[]}\n\n', { status: 200, headers: { 'content-type': 'text/event-stream' } }); };
  const f = (await import(path.join(__dirname, '..', 'netlify', 'functions', 'ia.mjs'))).default;
  const R = (p, o) => f(new Request('https://dpsh.netlify.app/api/ia/' + p, o), { ip: '1.2.3.4' });
  const r1 = await R('models/gemini-2.5-flash:streamGenerateContent?alt=sse', { method: 'POST', headers: { origin: 'tauri://localhost', 'x-dpsh-dispositivo': 'd1' }, body: '{"contents":[]}' });
  t('richiesta passata a Google con la chiave del sito', r1.status === 200 && viste[0].url.endsWith('gemini-2.5-flash:streamGenerateContent?alt=sse') && viste[0].o.headers['x-goog-api-key'] === 'CHIAVE-SITO');
  const testo = await r1.text();
  t('risposta a flusso e CORS per l\'app', testo.startsWith('data:') && r1.headers.get('access-control-allow-origin') === 'tauri://localhost' && !testo.includes('CHIAVE'));
  const r2 = await R('models/gemini-2.5-pro:generateContent', { method: 'POST', body: '{}' });
  t('modello fuori elenco rifiutato', r2.status === 404 && viste.length === 1);
  const r3 = await R('models/gemini-2.5-flash:generateContent', { method: 'POST', headers: { origin: 'https://altro.example' }, body: '{}' });
  t('origine estranea rifiutata', r3.status === 403 && viste.length === 1);
  const r4 = await R('models', { method: 'GET', headers: { origin: 'null' } });
  const j = await r4.json();
  t('elenco modelli senza chiave', j.models.length >= 1 && !JSON.stringify(j).includes('CHIAVE'));
  delete process.env.GEMINI_API_KEY;
  console.log(`\n${ok} ok, ${ko} KO`);
  process.exit(ko ? 1 : 0);
})();
