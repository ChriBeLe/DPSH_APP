//! Correlazioni geotecniche: porting 1:1 di `CATEGORIE` in src/js/012_motore-di-calcolo-parametri-geotecnici-avanzati.js.
//! Formula per formula, nello stesso ordine del JS (l'indice del candidato è l'identità che i progetti salvano).
//! Ogni formula è verificata contro golden/golden.json.

use std::sync::LazyLock;

/// Quello che il motore sa di uno strato quando calcola una correlazione.
pub struct Ctx {
    pub nspt_falda: f64,
    pub nspt_grezzo: f64,
    pub sigma_v0: f64,
    pub n160: f64,
    pub profondita_media: f64,
    pub in_falda: &'static str,
    pub is_coesivo: bool,
    pub peso_saturo_selezionato: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Valore {
    N(f64),
    Peso { secco: Option<f64>, saturo: Option<f64> },
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Applicabilita { Sempre, Granulare, Coesivo, Misto }

pub struct Candidato {
    pub autore: &'static str,
    pub terreno: Option<&'static str>,
    pub natura: Option<&'static str>,
    pub calcola: fn(&Ctx) -> Valore,
}

pub struct Categoria {
    pub id: &'static str,
    pub applicabilita: Applicabilita,
    pub candidati: Vec<Candidato>,
}

fn pw(a: f64, b: f64) -> f64 { a.powf(b) }
fn clamp100(v: f64) -> f64 { if v > 100.0 { 100.0 } else { v } }

// ---- Peso di volume Terzaghi-Peck ----
const TABELLA_PESO_VOLUME: [(f64, f64, f64); 20] = [
    (0., 1.33, 1.83), (5., 1.41, 1.88), (10., 1.5, 1.93), (15., 1.54, 1.96), (20., 1.59, 1.99),
    (25., 1.64, 2.02), (30., 1.69, 2.05), (35., 1.73, 2.08), (40., 1.77, 2.1), (45., 1.81, 2.13),
    (50., 1.85, 2.15), (55., 1.87, 2.16), (60., 1.88, 2.17), (65., 1.9, 2.18), (70., 1.92, 2.19),
    (75., 1.93, 2.2), (80., 1.95, 2.21), (85., 1.97, 2.23), (90., 1.99, 2.24), (95., 1.99, 2.24),
];

pub fn lookup_peso_volume(n: f64) -> Valore {
    if n.is_nan() { return Valore::Peso { secco: None, saturo: None }; }
    let f = (n / 5.0).floor() * 5.0;
    let c = (n / 5.0).ceil() * 5.0;
    let soglia = 0f64.max(95f64.min(if n - f <= 2.5 { f } else { c }));
    match TABELLA_PESO_VOLUME.iter().find(|r| r.0 == soglia) {
        Some(r) => Valore::Peso { secco: Some(r.1), saturo: Some(r.2) },
        None => Valore::Peso { secco: None, saturo: None },
    }
}

// ---- Stato di consistenza A.G.I. 1977 ----
const SOGLIE_GRAN: [(f64, &str); 5] = [(4., "SCIOLTO"), (10., "POCO ADDENSATO"), (30., "MODERATAM. ADDENSATO"), (50., "ADDENSATO"), (f64::INFINITY, "MOLTO ADDENSATO")];
const SOGLIE_COES: [(f64, &str); 6] = [(2., "PRIVO DI CONSISTENZA"), (4., "POCO CONSISTENTE"), (8., "MODERATAM. CONSISTENTE"), (15., "CONSISTENTE"), (30., "MOLTO CONSISTENTE"), (f64::INFINITY, "ESTREMAM. CONSISTENTE")];

pub fn classifica_consistenza(is_coesivo: bool, nspt_falda: f64, nspt_grezzo: f64) -> &'static str {
    let v = if is_coesivo { nspt_grezzo } else { nspt_falda };
    let soglie: &[(f64, &str)] = if is_coesivo { &SOGLIE_COES } else { &SOGLIE_GRAN };
    for r in soglie { if v < r.0 { return r.1; } }
    soglie[soglie.len() - 1].1
}

fn dr_skempton_limi_sabbie(c: &Ctx) -> f64 {
    let x = c.nspt_falda;
    let v = 6.2277645 + 3.1873281 * x - 0.05536254 * pw(x, 2.0) + 0.0004253959 * pw(x, 3.0);
    if v > 100.0 { 100.0 } else { v }
}

// F: usa Nspt' (nspt_falda) come x · G: Nspt grezzo · S: x e σ'v0
macro_rules! f { ($x:ident => $e:expr) => { |c: &Ctx| { let $x = c.nspt_falda; Valore::N($e) } }; }
macro_rules! g { ($x:ident => $e:expr) => { |c: &Ctx| { let $x = c.nspt_grezzo; Valore::N($e) } }; }
macro_rules! s { ($x:ident, $s:ident => $e:expr) => { |c: &Ctx| { let ($x, $s) = (c.nspt_falda, c.sigma_v0); Valore::N($e) } }; }
macro_rules! k { ($a:expr, $t:expr, $f:expr) => { Candidato { autore: $a, terreno: Some($t), natura: None, calcola: $f } }; ($a:expr, $f:expr) => { Candidato { autore: $a, terreno: None, natura: None, calcola: $f } }; }
macro_rules! m { ($a:expr, none, $n:expr, $f:expr) => { Candidato { autore: $a, terreno: None, natura: Some($n), calcola: $f } }; ($a:expr, $t:expr, $n:expr, $f:expr) => { Candidato { autore: $a, terreno: Some($t), natura: Some($n), calcola: $f } }; }
macro_rules! taglio_ogata { ($coef:expr) => { |c: &Ctx| {
    let (x, p, h) = (c.nspt_falda, c.peso_saturo_selezionato.unwrap_or(0.0), c.profondita_media);
    Valore::N(p * pw(6.73 * pw(x, 0.171) * pw(h, 0.199) * $coef, 2.0)) } }; }

pub static CATEGORIE: LazyLock<Vec<Categoria>> = LazyLock::new(|| vec![
    Categoria { id: "pesoDiVolume", applicabilita: Applicabilita::Sempre, candidati: vec![
        k!("Terzaghi-Peck (1967)", |c| lookup_peso_volume(c.nspt_falda)),
        k!("Meyerhof ed altri", |c| {
            let x = c.nspt_falda;
            if x.is_nan() { return Valore::Peso { secco: None, saturo: None }; }
            let secco = 0.01 * x + 1.5;
            let sat_incoerente = if x <= 50.0 { 1.8559 + 0.0062 * x } else { 2.0414 + 0.0021 * x };
            let sat_coesivo = if x < 18.0 { 1.0 / (0.5449 - 0.0025 * x) } else { 1.0 / (0.59 - 0.0056 * x) };
            Valore::Peso { secco: Some(secco), saturo: Some(if c.is_coesivo { sat_coesivo } else { sat_incoerente }) }
        }),
    ] },
    Categoria { id: "angoloAttrito", applicabilita: Applicabilita::Granulare, candidati: vec![
        k!("Meyerhof (1965)", "sabbie con limo < 5%", f!(x => 29.47 + 0.46 * x - 0.004 * pw(x, 2.0))),
        k!("Meyerhof (1965)", "sabbie con limo > 5%", f!(x => 23.7 + 0.57 * x - 0.006 * pw(x, 2.0))),
        k!("Peck-Hanson-Thorburn (1974)", "sabbie compatte e ghiaie", f!(x => 27.2 + 0.28 * x)),
        k!("Sowers (1961)", "sabbie in genere", f!(x => 28.0 + 0.28 * x)),
        k!("De Mello (1971)", "sabbie fino a ghiaiose", s!(x, v => 19.0 - (0.38 * v) / 10.0 + 8.73 * x.ln())),
        k!("Malcev (1964)", "sabbie in genere", s!(x, v => 20.0 - 5.0 * (v / 10.0).ln() + 3.73 * x.ln())),
        k!("Schmertmann (1975)", s!(x, v => pw(x / (12.2 + (20.3 * v) / 10.0), 0.34).atan() * 180.0 / std::f64::consts::PI)),
        k!("Schmertmann (1978)", "sabbie fini", |c| Valore::N(28.0 + 0.14 * dr_skempton_limi_sabbie(c))),
        k!("Schmertmann (1978)", "sabbie medie", |c| Valore::N(31.5 + 0.1 * dr_skempton_limi_sabbie(c))),
        k!("Schmertmann (1978)", "sabbie grossolane", |c| Valore::N(34.5 + 0.1 * dr_skempton_limi_sabbie(c))),
        k!("Schmertmann (1978)", "ghiaie e sabbie, ghiaietto", |c| Valore::N(38.0 + 0.08 * dr_skempton_limi_sabbie(c))),
        k!("Shioi-Fukui (1982)", "sabbie fini e limi", f!(x => (15.0 * x).sqrt() + 15.0)),
        k!("Shioi-Fukui (1982)", "sabbie medie e ghiaiose", f!(x => 0.3 * x + 27.0)),
        k!("Owasaki & Iwasaki (1959)", "sabbie fino a ghiaiose", f!(x => (20.0 * x).sqrt() + 15.0)),
        k!("Wolff (1989)", "sabbie fini", s!(x, v => { let q = (2.0 / (1.0 + v / 10.0)) * x; 27.1 + 0.3 * q - 0.00054 * pw(q, 2.0) })),
        k!("Wolff (1989)", "sabbie grosse", s!(x, v => { let q = (3.0 / (2.0 + v / 10.0)) * x; 27.1 + 0.3 * q - 0.00054 * pw(q, 2.0) })),
        k!("Hatanaka & Uchida (1996)", "sabbie fini o limose", |c| Valore::N(20.0 + (15.4 * c.n160).sqrt())),
    ] },
    Categoria { id: "coesioneNonDrenata", applicabilita: Applicabilita::Coesivo, candidati: vec![
        k!("Terzaghi-Peck (1948)", "argille a bassa plasticità", g!(x => 0.038 * x)),
        k!("Terzaghi-Peck (1948)", "arg. a medio-bassa plast.", g!(x => 0.067 * x)),
        k!("Terzaghi-Peck (1948)", "argille a media plasticità", g!(x => 0.074 * x)),
        k!("Terzaghi-Peck (1948)", "argille ad alta plasticità", g!(x => 0.125 * x)),
        k!("Terzaghi-Peck (1948)", "argille sabbioso siltose", g!(x => if x < 8.0 { (0.125 * x) / 2.0 } else { (0.135 * x) / 2.0 })),
        k!("Terzaghi-Peck (1948)", "argille marnose fratturate", g!(x => (0.145 * x) / 2.0)),
        k!("Hara ed altri (1971)", g!(x => 29.0 * pw(x, 0.72) * 0.0102)),
        k!("Begemann (1974)", |c| Valore::N((2.5 * c.nspt_grezzo - c.sigma_v0) / 14.0)),
        k!("Stroud (1974)", g!(x => 4.4 * x * 0.0102)),
        k!("De Beer (1983)", g!(x => (2.5 * x) / 20.0)),
        k!("Fletcher (1965)", g!(x => 0.1844 * x - (0.00074 * pw(x, 2.0)) / 2.0)),
        k!("Houston (1960)", g!(x => (0.00126 * (pw(x, 2.0) + 0.1384 * x + 0.889)) / 2.0)),
        k!("Sanglerat (1948)", "argille a bassa plasticità", g!(x => (0.625 * x - 1.0) / 15.0)),
        k!("Sanglerat (1948)", "argille limoso sabbiose", g!(x => (0.133 * x) / 2.0)),
        k!("Sanglerat (1948)", "argille plastiche", g!(x => (0.25 * x) / 2.0)),
        k!("Sanglerat (1948)", "argille siltose", g!(x => 0.1 * x)),
        k!("Schmertmann (1978)", "valori medi", g!(x => 0.07 * x)),
        k!("Schmertmann (1978)", "valori massimi", g!(x => 0.0954 * pw(x, 1.01187))),
        k!("Shioi-Fukui (1982)", "argille a bassa plasticità", g!(x => (0.05 * x) / 2.0)),
        k!("Shioi-Fukui (1982)", "argille a media plasticità", g!(x => 0.05 * x)),
        k!("Shioi-Fukui (1982)", "argille ad alta plasticità", g!(x => 0.1 * x)),
    ] },
    Categoria { id: "moduloElastico", applicabilita: Applicabilita::Misto, candidati: vec![
        m!("Schmertmann (1978)", "sabbie fini", "granulare", f!(x => 8.0 * x)),
        m!("Schmertmann (1978)", "sabbie medie", "granulare", f!(x => 12.0 * x)),
        m!("Schmertmann (1978)", "sabbie grossolane", "granulare", f!(x => 20.0 * x)),
        m!("Schmertmann (1978)", "limi siltoso sabbiosi (min)", "granulare", f!(x => 6.29781 * x - 1.82356)),
        m!("Schmertmann (1978)", "limi siltoso sabbiosi (max)", "granulare", f!(x => 8.74759 * x - 0.28389)),
        m!("Schultze-Menzenbach (1961)", "sabbie fini", "granulare", |c| Valore::N(if c.in_falda == "SI" { 71.0 + 4.9 * c.nspt_falda } else { 52.0 + 3.3 * c.nspt_falda })),
        m!("Schultze-Menzenbach (1961)", "sabbie medie", "granulare", f!(x => 39.0 + 4.5 * x)),
        m!("Schultze-Menzenbach (1961)", "sabbie limose", "granulare", f!(x => 24.0 + 5.3 * x)),
        m!("Schultze-Menzenbach (1961)", "limi siltoso sabbiosi", "granulare", f!(x => 12.0 + 5.8 * x)),
        m!("Schultze-Menzenbach (1961)", "sabbie ghiaiose", "granulare", f!(x => 43.0 + 11.8 * x)),
        m!("Schultze-Menzenbach (1961)", "sabbie e ghiaie", "granulare", f!(x => 38.0 + 10.5 * x)),
        m!("Schultze-Menzenbach (1961)", "limi argillosi (IP<15)", "coesivo", g!(x => 4.0 + 11.5 * x - 24.4)),
        m!("Schultze-Menzenbach (1961)", "limi argillosi (IP>15)", "coesivo", g!(x => 4.0 + 11.5 * x + 24.4)),
        m!("D'Apollonia ed altri (1970)", "sabbie", "granulare", f!(x => 7.5 * x + 18.0)),
        m!("D'Apollonia ed altri (1970)", "sabbie e ghiaie", "granulare", f!(x => 7.71 * x + 19.1)),
        m!("D'Apollonia ed altri (1970)", "sabbie SC", "granulare", f!(x => 10.63 * x + 37.5)),
        m!("Webb (1970)", "sabbie sature", "granulare", f!(x => 4.87 * x + 73.0)),
        m!("Webb (1970)", "sabbie con fine plastico", "granulare", f!(x => 3.22 * x + 16.0)),
        m!("Bowles (1982)", "sabbie argillose", "granulare", f!(x => 3.2 * (x + 15.0))),
        m!("Bowles (1982)", "sabbie limose, limi sabb.", "granulare", f!(x => 3.0 * (x + 6.0))),
        m!("Bowles (1982)", "sabbie medie", "granulare", f!(x => 5.0 * (x + 15.0))),
        m!("Bowles (1982)", "sabbie ghiaiose e ghiaie", "granulare", f!(x => 12.0 * (x + 6.0))),
        m!("Burland & Burbidge (1985)", none, "granulare", f!(x => if x <= 4.0 { x * 2.4 } else if x <= 10.0 { x * 3.4 } else if x <= 30.0 { x * 5.6 } else { x * 7.0 })),
        m!("Tornaghi ed altri (1988)", "sabbie, sabbie e ghiaie", "granulare", f!(x => 7.0 * x.sqrt() * 10.19716)),
        m!("Stroud (1989)", "sabbie e ghiaie", "granulare", f!(x => 20.0 * x)),
        m!("Stroud (1989)", "argille", "coesivo", g!(x => 9.0 * x)),
    ] },
    Categoria { id: "moduloEdometrico", applicabilita: Applicabilita::Misto, candidati: vec![
        m!("Buismann-Sanglerat (1974)", "sabbie", "granulare", f!(x => 6.0 * x)),
        m!("Buismann-Sanglerat (1974)", "sabbie argillose", "granulare", f!(x => 8.0 * x)),
        m!("Buismann-Sanglerat (1974)", "argille sabbiose", "coesivo", g!(x => if x <= 10.0 { 5.0 * x } else { 7.5 * x })),
        m!("Buismann-Sanglerat (1974)", "argille compatte", "coesivo", g!(x => if x <= 10.0 { 12.5 * x } else { 10.0 * x })),
        m!("Farrent (1963)", "sabbie anche con ghiaie", "granulare", f!(x => 7.1 * x)),
        m!("Menzenbach e Malcev", "sabbie fini", "granulare", f!(x => 3.54 * x + 38.0)),
        m!("Menzenbach e Malcev", "sabbie medie", "granulare", f!(x => 4.46 * x + 38.0)),
        m!("Menzenbach e Malcev", "sabbie e ghiaie", "granulare", f!(x => 10.46 * x + 38.0)),
        m!("Menzenbach e Malcev", "sabbie ghiaiose", "granulare", f!(x => 11.84 * x + 38.0)),
        m!("Begemann (1974)", "limi con sabbie", "granulare", f!(x => 2.05403 * x + 27.46451)),
        m!("Begemann (1974)", "ghiaie con sabbie", "granulare", f!(x => 9.1 * x + 93.0)),
        m!("Stroud e Butler (1975)", "litotipi a bassa plasticità", "coesivo", g!(x => 6.0 * x)),
        m!("Stroud e Butler (1975)", "litotipi a media plasticità", "coesivo", g!(x => 5.0 * x)),
        m!("Trofimenkov (1974)", none, "granulare", f!(x => 10.1993 * x + 1.7919)),
        m!("Vesic (1970)", "valori minimi", "granulare", f!(x => 9.0 * x)),
        m!("Vesic (1970)", "valori massimi", "granulare", f!(x => 15.0 * x)),
    ] },
    Categoria { id: "densitaRelativa", applicabilita: Applicabilita::Granulare, candidati: vec![
        k!("Meyerhof (1957)", "da limi a ghiaie", s!(x, v => clamp100(21.0 * (x / (0.7 + v / 10.0)).sqrt()))),
        k!("Gibbs e Holtz (1957)", s!(x, v => clamp100(21.0 * (x / (0.7 + v)).sqrt()))),
        k!("Skempton (1986)", "sabbie fini", s!(x, v => clamp100(100.0 * (((2.0 / (1.0 + v / 10.0)) * x) / 60.0).sqrt()))),
        k!("Skempton (1986)", "sabbie grosse", s!(x, v => clamp100(100.0 * (((3.0 / (2.0 + v / 10.0)) * x) / 60.0).sqrt()))),
        k!("Skempton (1986)", "limi e sabbie", |c| Valore::N(dr_skempton_limi_sabbie(c))),
        k!("Skempton (1986)", "sabbie da fini a grosse", s!(x, v => clamp100(100.0 * (x / (32.0 + (0.288 * v) / 10.0)).sqrt()))),
        k!("Schultze-Menzenbach (1961)", "sabbie da fini a ghiaiose", s!(x, v => clamp100((0.478 * x.ln() - 0.262 * (v / 10.0).ln() + 2.84).exp()))),
        k!("Bazara (1967)", "sabbie e ghiaie", s!(x, v => {
            let r = if v <= 7.32 { (x / 20.0 / (1.0 + (4.1 * v) / 10.0)).sqrt() } else { (x / 20.0 / (3.24 + (1.024 * v) / 10.0)).sqrt() };
            clamp100(r * 100.0) })),
        k!("Yoshida e Kokusho (1988)", "sabbie fini", s!(x, v => clamp100(22.0 * pw(x, 0.57) * pw(10.0 * v, -0.14)))),
        k!("Yoshida e Kokusho (1988)", "sabbie 75%, ghiaie 25%", s!(x, v => clamp100(18.0 * pw(x, 0.57) * pw(10.0 * v, -0.14)))),
        k!("Yoshida e Kokusho (1988)", "sabbie e ghiaie 50%", s!(x, v => clamp100(25.0 * pw(x, 0.44) * pw(10.0 * v, -0.13)))),
        k!("Yoshida e Kokusho (1988)", "tutti i terreni granulari", s!(x, v => clamp100(25.0 * pw(x, 0.46) * pw(10.0 * v, -0.12)))),
    ] },
    Categoria { id: "moduloTaglio", applicabilita: Applicabilita::Misto, candidati: vec![
        m!("Owasaki & Iwasaki (1959)", "sabbie pulite", "granulare", f!(x => (650.0 * pw(x, 0.94)) / 10.0)),
        m!("Owasaki & Iwasaki (1959)", "sabbie con fine plastico", "granulare", f!(x => (1182.0 * pw(x, 0.76)) / 10.0)),
        m!("Owasaki & Iwasaki (1959)", "limi plastici e argille", "coesivo", g!(x => (1400.0 * pw(x, 0.78)) / 10.0)),
        m!("Otha & Goto (1978)", "sabbie fini", "granulare", taglio_ogata!(1.07)),
        m!("Otha & Goto (1978)", "sabbie medie", "granulare", taglio_ogata!(1.09)),
        m!("Otha & Goto (1978)", "sabbie grosse", "granulare", taglio_ogata!(1.14)),
        m!("Otha & Goto (1978)", "sabbie ghiaiose", "granulare", taglio_ogata!(1.15)),
        m!("Otha & Goto (1978)", "ghiaie e ghiaie sabbiose", "granulare", taglio_ogata!(1.45)),
        m!("Robertson e Campanella (1983)", "sabbie", "granulare", f!(x => 125.0 * pw(x, 0.611))),
        m!("Crespellani & Vannucchi", "sabbie in generale", "granulare", f!(x => 79.4 * pw(x, 0.611))),
    ] },
    Categoria { id: "resistenzaCPT", applicabilita: Applicabilita::Misto, candidati: vec![
        m!("Robertson (1983)", "limi e limi sabbiosi", "granulare", f!(x => 2.0 * x)),
        m!("Robertson (1983)", "limi sabbiosi, sabbie limose", "granulare", f!(x => 3.0 * x)),
        m!("Robertson (1983)", "sabbie e ghiaie", "granulare", f!(x => 4.0 * x)),
        m!("Robertson (1983)", "argille limose o sabb. (min)", "coesivo", f!(x => 1.5 * x)),
        m!("Robertson (1983)", "argille limose o sabb. (max)", "coesivo", f!(x => 1.9 * x)),
    ] },
]);
