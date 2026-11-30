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
