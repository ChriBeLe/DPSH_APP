            // ===================== IMPOSTAZIONI A GRUPPI (30/11/2026) =====================
            // La pagina delle impostazioni (markup 42_drawer.html): a sinistra i gruppi, a destra quello
            // scelto. Niente const in cima: aggiornaSegmentiTema la chiama updateUI già da loadState, prima di
            // questo pezzo, e una const non ancora creata darebbe errore. Sul telefono (fino a 760 px) prima l'elenco, poi il gruppo con la freccia indietro.
            // Qui anche il tema a tre scelte (Sistema, Chiaro, Scuro) e il passaggio unico allo stile «Morbido».
            function impSuTelefono() { return !!(window.matchMedia && window.matchMedia('(max-width: 760px)').matches); }

            /** Mostra un gruppo ('' = l'elenco dei gruppi, solo sul telefono). */
            function mostraGruppoImpostazioni(nome) {
                const pag = document.getElementById('drawerMenu');
                if (!pag) return;
                if (!nome && !impSuTelefono()) nome = pag.dataset.gruppoAperto || 'generale';
                pag.dataset.gruppoAperto = nome || '';
                pag.querySelectorAll('[data-imp-vai]').forEach(b => {
                    const si = b.dataset.impVai === nome;
                    b.classList.toggle('is-attivo', si);
                    if (si) b.setAttribute('aria-current', 'page'); else b.removeAttribute('aria-current');
                });
                pag.querySelectorAll('[data-imp-gruppo]').forEach(s => { s.hidden = s.dataset.impGruppo !== nome; });
                const pagine = pag.querySelector('.imp-pagine');
                if (pagine) pagine.scrollTop = 0;
            }
            window.mostraGruppoImpostazioni = mostraGruppoImpostazioni;

            /** Il gruppo che contiene un elemento delle impostazioni (per la ricerca Ctrl K). */
            function gruppoDiImpostazione(el) {
                const s = el && el.closest && el.closest('[data-imp-gruppo]');
                return s ? s.dataset.impGruppo : '';
            }

            {
                const pag = document.getElementById('drawerMenu');
                if (pag) {
                    pag.addEventListener('click', (ev) => {
                        const vai = ev.target.closest('[data-imp-vai]');
                        if (vai) { mostraGruppoImpostazioni(vai.dataset.impVai); return; }
                        if (ev.target.closest('.imp-indietro')) mostraGruppoImpostazioni('');
                    });
                    // Ogni apertura: sul telefono si riparte dall'elenco, sul PC dall'ultimo gruppo visto.
                    new MutationObserver(() => {
                        if (pag.classList.contains('open')) mostraGruppoImpostazioni(impSuTelefono() ? '' : (pag.dataset.gruppoAperto || 'generale'));
                    }).observe(pag, { attributes: true, attributeFilter: ['class'] });
                    mostraGruppoImpostazioni(impSuTelefono() ? '' : 'generale');
                    // Esc chiude la pagina, se sopra non c'è una finestra aperta. Sul telefono, dentro un
                    // gruppo, prima torna all'elenco.
                    document.addEventListener('keydown', (ev) => {
                        if (ev.key !== 'Escape' || !pag.classList.contains('open') || document.querySelector('.modal.open')) return;
                        ev.preventDefault();
                        if (impSuTelefono() && pag.dataset.gruppoAperto) mostraGruppoImpostazioni(''); else closeDrawer();
                    });
                    if (window.matchMedia) window.matchMedia('(max-width: 760px)').addEventListener('change', () => mostraGruppoImpostazioni(pag.dataset.gruppoAperto || ''));
                }
            }

            // TEMA: Sistema / Chiaro / Scuro. «Sistema» segue il computer o il telefono finché non si
            // sceglie a mano. La scelta manuale vive su questo dispositivo (dpsh.temaManuale), come prima
            // nella sola app per PC; il chiaro/scuro di fatto resta in state.settings.darkMode.
            function temaManuale() { try { return localStorage.getItem('dpsh.temaManuale') === '1'; } catch (e) { return false; } }
            function sistemaScuro() { return !(window.matchMedia && window.matchMedia('(prefers-color-scheme: light)').matches); }
            function temaScelto() { return !temaManuale() ? 'sistema' : (state.settings.darkMode ? 'scuro' : 'chiaro'); }
            function aggiornaSegmentiTema() {
                const scelto = temaScelto();
                document.querySelectorAll('#impTema [data-tema]').forEach(b => b.setAttribute('aria-checked', String(b.dataset.tema === scelto)));
            }
            function applicaScuro(scuro) {
                const chk = document.getElementById('chkDarkMode');
                if (!chk || chk.checked === scuro) { aggiornaSegmentiTema(); return; }
                chk.checked = scuro;
                chk.dispatchEvent(new Event('change'));
                aggiornaSegmentiTema();
            }
            /** 'sistema' | 'chiaro' | 'scuro'. La usano il selettore, Ctrl K e l'assistente IA. */
            function impostaTema(scelta) {
                if (scelta === 'sistema') {
                    try { localStorage.removeItem('dpsh.temaManuale'); } catch (e) {}
                    applicaScuro(sistemaScuro());
                } else {
                    try { localStorage.setItem('dpsh.temaManuale', '1'); } catch (e) {}
                    applicaScuro(scelta === 'scuro');
                }
            }
            window.impostaTema = impostaTema;
            {
                const box = document.getElementById('impTema');
                if (box) box.addEventListener('click', (ev) => {
                    const b = ev.target.closest('[data-tema]');
                    if (b) { impostaTema(b.dataset.tema); triggerVibrate(20); }
                });
                if (window.matchMedia) window.matchMedia('(prefers-color-scheme: light)').addEventListener('change', () => { if (!temaManuale()) applicaScuro(sistemaScuro()); });
                setTimeout(() => { if (!temaManuale()) applicaScuro(sistemaScuro()); else aggiornaSegmentiTema(); }, 0);
            }

            // STILE «MORBIDO» (scelta di Romeo, 30/11/2026): una volta sola per dispositivo, chi aveva la
            // palette di prima (Antracite, che era il valore di serie) passa a Morbido. Chi aveva scelto
            // un'altra palette la tiene. Da Impostazioni › Generale › Colore si torna indietro quando si vuole.
            try {
                if (localStorage.getItem('dpsh.stileMorbido') !== '1') {
                    localStorage.setItem('dpsh.stileMorbido', '1');
                    if (!state.settings.themeHue || state.settings.themeHue === 'antracite') {
                        state.settings.themeHue = 'morbido';
                        updateUI();
                        saveState();
                    }
                }
            } catch (e) { /* senza localStorage resta la palette salvata */ }
