/* Barra laterale chiudibile (tasto e Ctrl B). Da 900 px parte aperta, sotto parte chiusa; la scelta di Romeo vince. */
(function () {
    'use strict';
    var CH = 'dpsh.latoChiuso';
    function letto() { try { return localStorage.getItem(CH); } catch (e) { return null; } }
    function scritto(v) { try { localStorage.setItem(CH, v); } catch (e) {} }
    var scelta = letto(); /* null = automatico, '1' = chiusa, '0' = aperta */
    function chiusa() { return scelta === '1' || (scelta === null && window.innerWidth < 900); }
    function applica() {
        document.body.classList.toggle('lato-chiuso', chiusa());
        var b = document.getElementById('btnLatoPc');
        if (b) { b.setAttribute('aria-pressed', String(!chiusa())); b.setAttribute('aria-expanded', String(!chiusa())); }
    }
    function cambia() { scelta = chiusa() ? '0' : '1'; scritto(scelta); applica(); }
    function avvia() {
        var barra = document.getElementById('pcBarra');
        if (!barra || document.getElementById('btnLatoPc')) return;
        var b = document.createElement('button');
        b.type = 'button'; b.id = 'btnLatoPc'; b.className = 'bt-icona bt-lato';
        b.setAttribute('aria-controls', 'pcLato'); b.setAttribute('aria-label', 'Barra laterale'); b.title = 'Mostra o nascondi la barra laterale (Ctrl B)';
        b.innerHTML = '<svg class="ico" aria-hidden="true"><use href="#i-layout-pagina"/></svg>';
        b.addEventListener('click', cambia);
        barra.insertBefore(b, barra.firstChild);
        applica();
    }
    document.addEventListener('keydown', function (e) {
        if ((e.ctrlKey || e.metaKey) && !e.shiftKey && !e.altKey && (e.key === 'b' || e.key === 'B')) {
            if (window.innerWidth < 761) return;
            e.preventDefault(); cambia();
        }
    });
    window.addEventListener('resize', applica);
    if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', avvia); else avvia();
})();

/* Tema: segue il sistema, finché Romeo non lo cambia a mano (tasto sole/luna o interruttore). */
(function () {
    'use strict';
    var MAN = 'dpsh.temaManuale';
    function manuale() { try { return localStorage.getItem(MAN) === '1'; } catch (e) { return false; } }
    function segna() { try { localStorage.setItem(MAN, '1'); } catch (e) {} }
    function sistemaScuro() { return !(window.matchMedia && window.matchMedia('(prefers-color-scheme: light)').matches); }
    function applica() {
        var chk = document.getElementById('chkDarkMode');
        if (manuale() || !chk || chk.checked === sistemaScuro()) return;
        chk.checked = sistemaScuro();
        chk.dispatchEvent(new Event('change'));
    }
    function avvia() {
        var chk = document.getElementById('chkDarkMode'), tasto = document.getElementById('btnThemeToggle');
        if (chk) chk.addEventListener('change', function (e) { if (e.isTrusted) segna(); });
        if (tasto) tasto.addEventListener('click', segna);
        setTimeout(applica, 400);
        if (window.matchMedia) window.matchMedia('(prefers-color-scheme: light)').addEventListener('change', applica);
    }
    if (document.readyState === 'complete') avvia(); else window.addEventListener('load', avvia);
})();

/* Home: una riga con gli ultimi 3 progetti modificati, sopra l'elenco completo. */
(function () {
    'use strict';
    function esc(t) { return String(t == null ? '' : t).replace(/[&<>"']/g, function (c) { return { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]; }); }
    function disegna() {
        var cont = document.getElementById('homeProjectsContainer'), home = document.getElementById('viewHome');
        var app = window.__dpshApp;
        if (!cont || !home || !app) return;
        var riga = document.getElementById('homeRecenti');
        var progetti = app.progetti();
        var ids = Object.keys(progetti);
        if (ids.length < 2) { if (riga) riga.hidden = true; return; }
        if (!riga) {
            riga = document.createElement('div'); riga.id = 'homeRecenti'; riga.className = 'home-recenti';
            riga.addEventListener('click', function (e) {
                var b = e.target.closest('button[data-id]');
                if (b && window.__dpshApp) window.__dpshApp.apri(b.getAttribute('data-id'));
            });
            cont.parentNode.insertBefore(riga, cont);
        }
        var top = app.ordina(ids, progetti, 'modifica').slice(0, 3);
        var html = '<h2 class="home-recenti-titolo">Recenti</h2>' + top.map(function (id) {
            var p = progetti[id] || {};
            return '<button type="button" data-id="' + esc(id) + '"><strong>' + esc(p.name || 'Progetto') + '</strong><span>' + esc(p.comune || '') + '</span></button>';
        }).join('');
        if (riga.innerHTML !== html) riga.innerHTML = html;
        riga.hidden = false;
    }
    function avvia() {
        var cont = document.getElementById('homeProjectsContainer');
        if (!cont) return;
        new MutationObserver(disegna).observe(cont, { childList: true });
        disegna();
    }
    if (document.readyState === 'complete') avvia(); else window.addEventListener('load', avvia);
})();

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
