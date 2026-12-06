// SERVIZIO IA DI DPSH (scelta di Romeo, 06/12/2026): l'assistente funziona senza chiave API.
// L'app manda la richiesta in formato Gemini a /api/ia/...; questa funzione aggiunge la chiave del
// sito (variabile GEMINI_API_KEY nelle impostazioni di Netlify, mai nel codice né nell'app) e la passa
// a Google. Protezioni: solo i modelli dell'elenco, solo le origini dell'app, corpo massimo 4 MB,
// limite di richieste al giorno per rete e per dispositivo (contatori in Netlify Blobs).
import { getStore } from '@netlify/blobs';

export const config = { path: ['/api/ia', '/api/ia/*'] };

const MODELLI = (process.env.DPSH_IA_MODELLI || 'gemini-2.5-flash,gemini-2.5-flash-lite').split(',').map(s => s.trim()).filter(Boolean);
const LIMITE = Math.max(1, parseInt(process.env.DPSH_IA_LIMITE_GIORNO || '200', 10) || 200);
// sito e anteprime di Netlify, app per Windows/Android (Tauri), file HTML aperto dal disco («null»)
const ORIGINI = /^(https:\/\/([a-z0-9-]+--)?dpsh\.netlify\.app|tauri:\/\/localhost|https?:\/\/tauri\.localhost|null)$/;
const GOOGLE = 'https://generativelanguage.googleapis.com/v1beta/models/';

async function impronta(t) {
  const b = await crypto.subtle.digest('SHA-256', new TextEncoder().encode('dpsh-ia:' + t));
  return [...new Uint8Array(b)].slice(0, 12).map(x => x.toString(16).padStart(2, '0')).join('');
}

export default async (req, context) => {
  const origine = req.headers.get('origin') || '';
  const cors = {
    'Access-Control-Allow-Origin': ORIGINI.test(origine) ? origine : 'https://dpsh.netlify.app',
    'Access-Control-Allow-Headers': 'content-type, x-dpsh-dispositivo',
    'Access-Control-Allow-Methods': 'GET, POST, OPTIONS',
    'Access-Control-Expose-Headers': 'retry-after',
    Vary: 'Origin',
  };
  const errore = (stato, message, extra) => Response.json({ error: { message } }, { status: stato, headers: Object.assign({}, cors, extra || {}) });
  if (req.method === 'OPTIONS') return new Response(null, { status: 204, headers: cors });
  if (origine && !ORIGINI.test(origine)) return errore(403, 'origine non ammessa');
  const chiave = process.env.GEMINI_API_KEY;
  if (!chiave) return errore(503, 'servizio IA di DPSH non ancora configurato');

  const url = new URL(req.url);
  const resto = url.pathname.replace(/^\/api\/ia\/?/, '');
  if (req.method === 'GET' && (resto === 'models' || resto === '')) {
    return Response.json({ models: MODELLI.map(m => ({ name: 'models/' + m, displayName: m, supportedGenerationMethods: ['generateContent'] })) }, { headers: cors });
  }
  const m = /^models\/([\w.-]+):(generateContent|streamGenerateContent)$/.exec(resto);
  if (req.method !== 'POST' || !m) return errore(404, 'percorso sconosciuto');
  if (!MODELLI.includes(m[1])) return errore(404, 'modello non disponibile nel servizio DPSH');
  const corpo = await req.text();
  if (corpo.length > 4e6) return errore(413, 'richiesta troppo grande');

  // limite giornaliero: un contatore per la rete (impronta dell'IP, mai l'IP in chiaro) e uno per il dispositivo
  const giorno = new Date().toISOString().slice(0, 10);
  const ip = (context && context.ip) || req.headers.get('x-nf-client-connection-ip') || 'sconosciuto';
  const disp = (req.headers.get('x-dpsh-dispositivo') || '').replace(/[^\w-]/g, '').slice(0, 40);
  const chiaviConta = [giorno + '/rete/' + await impronta(ip)];
  if (disp) chiaviConta.push(giorno + '/disp/' + disp);
  try {
    const store = getStore('dpsh-ia-limiti');
    const conti = await Promise.all(chiaviConta.map(async k => parseInt(await store.get(k) || '0', 10) || 0));
    if (conti.some(n => n >= LIMITE)) return errore(429, 'limite giornaliero del servizio DPSH raggiunto: riprova domani o aggiungi una tua chiave', { 'retry-after': '3600' });
    await Promise.all(chiaviConta.map((k, i) => store.set(k, String(conti[i] + 1))));
  } catch (e) { /* contatori non disponibili: la richiesta passa lo stesso */ }

  const cerca = m[2] === 'streamGenerateContent' ? '?alt=sse' : '';
  let risp;
  try {
    risp = await fetch(GOOGLE + m[1] + ':' + m[2] + cerca, { method: 'POST', headers: { 'content-type': 'application/json', 'x-goog-api-key': chiave }, body: corpo });
  } catch (e) { return errore(502, 'Google non raggiungibile'); }
  const h = new Headers(cors);
  h.set('content-type', risp.headers.get('content-type') || 'application/json');
  const ra = risp.headers.get('retry-after'); if (ra) h.set('retry-after', ra);
  h.set('cache-control', 'no-store');
  return new Response(risp.body, { status: risp.status, headers: h });
};
