            // ===================== LA BARRA LATERALE, COME IN NOTION (30/11/2026) =====================
            // PC: si chiude con «« (o Ctrl B); da chiusa resta ≡, che al passaggio del mouse diventa »».
            // La scelta resta su questo dispositivo (dpsh.latoChiuso). Sotto i 900 px parte chiusa.
            // Telefono: la stessa barra entra da sinistra col tasto ≡ della Home; un velo dietro la chiude.
            // Prima la chiusura c'era solo nell'app per PC (desktop.js): ora vale anche nel web.
            function latoSuPc() { return !!(window.matchMedia && window.matchMedia('(min-width: 1024px)').matches); }
            function latoScelta() { try { return localStorage.getItem('dpsh.latoChiuso'); } catch (e) { return null; } }
            function latoChiusoPc() { const s = latoScelta(); return s === '1' || (s === null && window.innerWidth < 900); }
            function applicaLatoPc() {
                const chiusa = latoChiusoPc();
                document.body.classList.toggle('lato-chiuso', chiusa);
                const b = document.getElementById('btnLatoPc');
                if (b) {
                    b.setAttribute('aria-expanded', String(!chiusa));
                    b.setAttribute('aria-label', chiusa ? 'Apri la barra laterale' : 'Chiudi la barra laterale');
                }
            }
            function cambiaLatoPc() {
                try { localStorage.setItem('dpsh.latoChiuso', latoChiusoPc() ? '0' : '1'); } catch (e) {}
                applicaLatoPc();
            }
            function apriLatoTelefono() {
                document.body.classList.add('lato-telefono-aperto');
                const b = document.getElementById('btnLatoTelefono');
                if (b) b.setAttribute('aria-expanded', 'true');
                renderPc();
                const primo = document.querySelector('#pcLato button');
                if (primo) primo.focus({ preventScroll: true });
            }
            function chiudiLatoTelefono() {
                if (!document.body.classList.contains('lato-telefono-aperto')) return;
                document.body.classList.remove('lato-telefono-aperto');
                const b = document.getElementById('btnLatoTelefono');
                if (b) b.setAttribute('aria-expanded', 'false');
            }
            window.apriLatoTelefono = apriLatoTelefono;
            {
                const bPc = document.getElementById('btnLatoPc');
                if (bPc) bPc.addEventListener('click', cambiaLatoPc);
                const bTel = document.getElementById('btnLatoTelefono');
                if (bTel) bTel.addEventListener('click', apriLatoTelefono);
                const velo = document.getElementById('latoVelo');
                if (velo) velo.addEventListener('click', chiudiLatoTelefono);
                // Sul telefono, scegliere una voce (un progetto, una prova, un filtro) chiude la barra.
                const lato = document.getElementById('pcLato');
                if (lato) lato.addEventListener('click', (e) => { if (!latoSuPc() && e.target.closest('button') && !e.target.closest('select')) setTimeout(chiudiLatoTelefono, 0); });
                document.addEventListener('keydown', (e) => {
                    if (e.key === 'Escape' && document.body.classList.contains('lato-telefono-aperto')) { e.preventDefault(); chiudiLatoTelefono(); return; }
                    if ((e.ctrlKey || e.metaKey) && !e.shiftKey && !e.altKey && (e.key === 'b' || e.key === 'B') && latoSuPc()) { e.preventDefault(); cambiaLatoPc(); }
                });
                window.addEventListener('resize', () => { applicaLatoPc(); if (latoSuPc()) chiudiLatoTelefono(); });
                applicaLatoPc();
            }
