// Ponte JS → Rust: carica dpsh_wasm.wasm (il motore Rust compilato) e lo offre a window.__dpshRust.
// Inserito da prepara.py solo nella copia dell'HTML per Tauri. Se il wasm non parte, l'app usa il suo JS.
(function () {
  var rust = null;
  var bin = atob('__WASM_BASE64__');
  var bytes = new Uint8Array(bin.length);
  for (var i = 0; i < bin.length; i++) bytes[i] = bin.charCodeAt(i);
  // asincrono: i motori web limitano la compilazione sincrona sul thread principale
  WebAssembly.instantiate(bytes, {}).then(function (r) { rust = r.instance.exports; })
    .catch(function (e) { console.warn('Motore Rust non caricato, si usa il JS:', e); });

  window.__dpshRust = {
    pronto: function () { return !!rust; },
    elabora: function (strati, falda) {
      var testo = JSON.stringify({
        falda: { faldaDa: falda.faldaDa, faldaA: falda.faldaA },
        strati: strati.map(function (s) {
          return { id: s.id, isCoesivo: s.isCoesivo, parametriAvanzati: s.parametriAvanzati,
            profonditaDa: s.profonditaDa, profonditaA: s.profonditaA, nsptGrezzo: s.nsptGrezzo, nsptFalda: s.nsptFalda };
        })
      });
      var enc = new TextEncoder().encode(testo);
      var p = rust.dpsh_alloc(enc.length);
      new Uint8Array(rust.memory.buffer, p, enc.length).set(enc);
      var q = rust.dpsh_elabora(p, enc.length);
      rust.dpsh_free(p, enc.length);
      var m = new Uint8Array(rust.memory.buffer);
      var len = m[q + 1] | (m[q + 2] << 8) | (m[q + 3] << 16) | (m[q + 4] << 24);
      var out = new TextDecoder().decode(m.slice(q + 5, q + 5 + len));
      var stato = m[q];
      rust.dpsh_free(q, 5 + len);
      if (stato !== 0) throw new Error(out);
      return JSON.parse(out);
    }
  };
})();
