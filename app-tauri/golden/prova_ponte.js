// Prova del ponte: il wasm del motore Rust, chiamato come lo chiama l'HTML (JSON dentro, JSON fuori),
// deve dare gli stessi numeri del JS (golden.json). Serve prima: cargo build -p dpsh-wasm --target wasm32-unknown-unknown --release
const fs = require('fs');
const path = require('path');
const g = require('./golden.json');
const wasm = fs.readFileSync(path.join(__dirname, '..', 'target', 'wasm32-unknown-unknown', 'release', 'dpsh_wasm.wasm'));
const num = v => (v === 'NaN' ? NaN : v === 'Infinity' ? Infinity : v === '-Infinity' ? -Infinity : v);
let n = 0;
function confronta(a, b, p) {
  if (b && typeof b === 'object') {
    if (!a || typeof a !== 'object') throw new Error(p + ': atteso oggetto');
    const ch = Array.isArray(b) ? b.map((_, i) => i) : Object.keys(b);
    if (Array.isArray(b) && a.length !== b.length) throw new Error(p + ': lunghezza');
    ch.forEach(k => confronta(a[k], b[k], p + '.' + k));
  } else if (typeof b === 'number' || b === 'NaN' || b === 'Infinity' || b === '-Infinity') {
    const x = a === null ? NaN : a, y = num(b); n++;
    if (!(Number.isNaN(x) && (Number.isNaN(y) || !Number.isFinite(y))) && !(x === y) && !(Math.abs(x - y) <= 1e-9 * Math.max(1, Math.abs(x), Math.abs(y)))
      && !(!Number.isFinite(y) && a === null)) throw new Error(p + ': Rust ' + a + ' / JS ' + b);
  } else if (a !== b) throw new Error(p + ': Rust ' + JSON.stringify(a) + ' / JS ' + JSON.stringify(b));
}
WebAssembly.instantiate(wasm, {}).then(({ instance: { exports: r } }) => {
  for (const [nome, caso] of Object.entries(g)) {
    const falda = { faldaDa: num(caso.ingresso.falda.faldaDa), faldaA: num(caso.ingresso.falda.faldaA) };
    const testo = JSON.stringify({ falda, strati: caso.strati_effettivi });
    const enc = new TextEncoder().encode(testo);
    const p = r.dpsh_alloc(enc.length);
    new Uint8Array(r.memory.buffer, p, enc.length).set(enc);
    const q = r.dpsh_elabora(p, enc.length);
    r.dpsh_free(p, enc.length);
    const m = new Uint8Array(r.memory.buffer);
    const len = m[q + 1] | (m[q + 2] << 8) | (m[q + 3] << 16) | (m[q + 4] << 24);
    const out = new TextDecoder().decode(m.slice(q + 5, q + 5 + len));
    if (m[q] !== 0) throw new Error(nome + ': ' + out);
    r.dpsh_free(q, 5 + len);
    confronta(JSON.parse(out), caso.elaborati, nome);
  }
  console.log('ponte: ' + n + ' numeri uguali al JS');
}).catch(e => { console.error('ponte: DIVERSO —', e.message); process.exit(1); });
