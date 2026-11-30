            // ===== TOGGLE TEMA SOLE/LUNA =====
            const btnThemeToggle = document.getElementById('btnThemeToggle');
            const lblThemeToggle = document.getElementById('lblThemeToggle');
            function syncThemeToggleLabel() {
                const isLight = document.documentElement.getAttribute('data-theme') === 'light';
                if (lblThemeToggle) lblThemeToggle.textContent = isLight ? 'Chiaro' : 'Scuro';
                if (typeof aggiornaSegmentiTema === 'function') aggiornaSegmentiTema();
            }
            if (btnThemeToggle) {
                btnThemeToggle.addEventListener('click', () => {
                    const chk = document.getElementById('chkDarkMode');
                    const nowDark = document.documentElement.getAttribute('data-theme') !== 'light';
                    // nowDark === true  -> stiamo passando a chiaro
                    if (chk) {
                        chk.checked = !nowDark;
                        chk.dispatchEvent(new Event('change'));
                    }
                    syncThemeToggleLabel();
                    triggerVibrate(20);
                });
            }

            const cardCounterDashboard = document.getElementById('cardCounterDashboard');

