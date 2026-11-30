/* La barra laterale chiudibile e il tema che segue il sistema ora li fa l'app stessa (js/072d e 072e).
   La riga «Recenti» è stata tolta (30/11/2026): ripeteva i progetti dell'elenco subito sotto. */

/* Aggiornamento automatico e novità al primo avvio dopo un aggiornamento. Funziona solo dentro Tauri (window.__TAURI__). */
(function () {
    'use strict';
    var T = window.__TAURI__;
    if (!T || !T.updater) return;
    var VISTA = 'dpsh.versioneVista';
    function ls(k, v) { try { if (v === undefined) return localStorage.getItem(k); localStorage.setItem(k, v); } catch (e) {} return null; }
    function esc(t) { return String(t == null ? '' : t).replace(/[&<>"']/g, function (c) { return { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]; }); }
    function righe(testo) {
        var voci = String(testo || '').split('\n').map(function (r) { return r.replace(/^\s*[-*]\s*/, '').trim(); }).filter(Boolean);
        return voci.length ? '<ul>' + voci.map(function (v) { return '<li>' + esc(v) + '</li>'; }).join('') + '</ul>' : '';
    }
    /* Una finestra sola, senza box dentro: titolo, elenco, bottoni. */
    function finestra(titolo, corpo, bottoni) {
        return new Promise(function (ok) {
            var d = document.createElement('dialog');
            d.className = 'agg-finestra';
            d.innerHTML = '<h2>' + esc(titolo) + '</h2><div class="agg-corpo">' + corpo + '</div><div class="agg-bottoni"></div>';
            var b = d.querySelector('.agg-bottoni');
            bottoni.forEach(function (x) {
                var el = document.createElement('button');
                el.type = 'button'; el.textContent = x.testo; el.className = 'bt' + (x.primario ? ' bt-principale' : '');
                el.addEventListener('click', function () { ok(x.valore); });
                b.appendChild(el);
            });
            d.addEventListener('cancel', function (e) { e.preventDefault(); ok(null); });
            d.addEventListener('close', function () { d.remove(); });
            document.body.appendChild(d); d.showModal();
            d.__chiudi = function () { d.close(); };
            finestra.ultima = d;
        });
    }
    function chiudi() { if (finestra.ultima && finestra.ultima.open) finestra.ultima.close(); }
    async function novita() {
        var v = await T.app.getVersion();
        var visto = ls(VISTA);
        ls(VISTA, v);
        var c = window.__DPSH_CHANGELOG;
        if (visto === v || !c || !c.testo || c.versione !== v) return;
        await finestra('Novità della versione ' + v, righe(c.testo), [{ testo: 'Ho capito', primario: true, valore: true }]);
        chiudi();
    }
    async function aggiorna() {
        var u = await T.updater.check();
        if (!u) return;
        var scelta = await finestra('C\'è una versione nuova: ' + u.version, righe(u.body) || '<p>Nuova versione disponibile.</p>',
            [{ testo: 'Più tardi', valore: false }, { testo: 'Aggiorna ora', primario: true, valore: true }]);
        chiudi();
        if (!scelta) return;
        var corpo = finestra('Aggiornamento in corso', '<p id="aggAvanz">Scarico la versione…</p>', []);
        var tot = 0, fatto = 0;
        await u.downloadAndInstall(function (e) {
            var p = document.getElementById('aggAvanz'); if (!p) return;
            if (e.event === 'Started') tot = (e.data && e.data.contentLength) || 0;
            else if (e.event === 'Progress') { fatto += e.data.chunkLength; p.textContent = tot ? 'Scarico: ' + Math.round(100 * fatto / tot) + '%' : 'Scarico…'; }
            else if (e.event === 'Finished') p.textContent = 'Installo…';
        });
        await T.process.relaunch();
    }
    function avvia() {
        novita().catch(function (e) { console.warn('Novità:', e); }).then(function () {
            setTimeout(function () { aggiorna().catch(function (e) { console.warn('Aggiornamento:', e); }); }, 3000);
        });
    }
    if (document.readyState === 'complete') avvia(); else window.addEventListener('load', avvia);
})();
