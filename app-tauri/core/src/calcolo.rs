//! Calcolo DPSH: colpi → Nspt, Nspt', Rpd, strati effettivi e parametri geotecnici.
//! Porting 1:1 di src/js/015_ponte-col-modulo-1-... e 012_motore-di-calcolo-... Segue SOLO il foglio
//! `Template DPSH_v1.5.ods` e il motore JS attuale (decisione di Romeo): nessuna formula nuova.

use crate::formule::*;
use serde_json::Value;

/// `Math.round(v * 1000) / 1000` di JS per un numero finito, altrimenti invariato.
pub fn profondita_al_millimetro(v: f64) -> f64 {
    if v.is_finite() { ((v * 1000.0) + 0.5).floor() / 1000.0 } else { v }
}

/// `parseFloat` di JS su un valore JSON: numero com'è, testo = prefisso numerico, il resto NaN.
pub fn parse_float(v: Option<&Value>) -> f64 {
    match v {
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(s)) => parse_float_testo(s),
        _ => f64::NAN,
    }
}

fn parse_float_testo(s: &str) -> f64 {
    let t = s.trim_start();
    let (segno, resto) = match t.as_bytes().first() {
        Some(b'-') => (-1.0, &t[1..]),
        Some(b'+') => (1.0, &t[1..]),
        _ => (1.0, t),
    };
    if resto.starts_with("Infinity") { return segno * f64::INFINITY; }
    let b = resto.as_bytes();
    let mut i = 0;
    while i < b.len() && b[i].is_ascii_digit() { i += 1; }
    let mut cifre = i;
    if i < b.len() && b[i] == b'.' {
        let mut j = i + 1;
        while j < b.len() && b[j].is_ascii_digit() { j += 1; }
        cifre += j - i - 1;
        i = j;
    }
    if cifre == 0 { return f64::NAN; }
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        let mut j = i + 1;
        if j < b.len() && (b[j] == b'+' || b[j] == b'-') { j += 1; }
        let inizio = j;
        while j < b.len() && b[j].is_ascii_digit() { j += 1; }
        if j > inizio { i = j; }
    }
    resto[..i].parse::<f64>().map_or(f64::NAN, |x| segno * x)
}

fn vero(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::String(s)) => !s.is_empty(),
        Some(Value::Number(n)) => n.as_f64().map_or(true, |f| f != 0.0 && !f.is_nan()),
        Some(_) => true,
    }
}

// ---- strumento e falda ----

#[derive(Clone, Copy, Debug)]
pub struct Falda { pub da: f64, pub a: f64 }

/// Falda di un'intestazione; assente = infinito.
pub fn falda_da_header(header: &Value) -> Falda {
    let f = |k: &str| { let v = parse_float(header.get(k)); if v.is_nan() { f64::INFINITY } else { v } };
    Falda { da: f("faldaDa"), a: f("faldaA") }
}

#[derive(Clone, Copy, Debug)]
pub struct ParametriStrumento { pub m: f64, pub h: f64, pub a: f64, pub s: f64, pub peso_asta: f64, pub peso_sistema: f64 }

pub fn parametri_strumento(instrument: &Value, step_cm: f64) -> ParametriStrumento {
    let leggi = |campo: &str, standard: f64| { let v = parse_float(instrument.get(campo)); if v.is_finite() && v > 0.0 { v } else { standard } };
    let volata_m = leggi("volata", 0.75);
    ParametriStrumento {
        m: leggi("pesoMassa", 63.5),
        h: volata_m * 100.0,
        a: leggi("areaPunta", 20.0),
        s: if step_cm.is_finite() && step_cm > 0.0 { step_cm } else { 20.0 },
        peso_asta: leggi("pesoAsta", 6.3),
        peso_sistema: leggi("pesoSistema", 8.0),
    }
}

pub fn beta_t_calcolato(instrument: &Value, step_cm: f64) -> f64 {
    let p = parametri_strumento(instrument, step_cm);
    (p.m * p.m * p.h) / (p.a * p.s * (p.m + p.peso_asta)) / 7.2
}

pub fn beta_t_strumento(instrument: &Value, step_cm: f64) -> f64 {
    if vero(instrument.get("betaTForzato")) {
        let f = parse_float(instrument.get("betaTForzato"));
        if f.is_finite() && f > 0.0 { return f; }
    }
    beta_t_calcolato(instrument, step_cm)
}

// ---- intervalli ----

#[derive(Clone, Debug)]
pub struct Log {
    pub start: f64,
    pub end: f64,
    pub colpi: f64,
    pub asta: f64,
    pub litologia: Option<String>,
    pub solo_grafico: bool,
}

impl Log {
    /// Da un intervallo salvato (JSON): un campo mancante è NaN come `undefined` in JS, `colpi` falso vale 0.
    pub fn da_json(v: &Value) -> Log {
        let num = |k: &str| match v.get(k) { Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN), _ => f64::NAN };
        let nota = v.get("note").and_then(Value::as_str).unwrap_or("");
        Log {
            start: num("start"),
            end: num("end"),
            colpi: if vero(v.get("colpi")) { num("colpi") } else { 0.0 },
            asta: num("asta"),
            litologia: v.get("lithology").and_then(Value::as_str).filter(|s| !s.is_empty()).map(String::from),
            solo_grafico: vero(v.get("rifiutoSoloGrafico")) && nota.to_lowercase().contains("rifiuto"),
        }
    }
}

/// Rpd di un intervallo (formula olandese).
pub fn rpd_di_log(log: &Log, instrument: &Value, step_cm: f64) -> f64 {
    let p = parametri_strumento(instrument, step_cm);
    let m_primo = log.asta * p.peso_asta + p.peso_sistema;
    if log.colpi <= 0.0 || log.colpi.is_nan() { return 0.0; }
    (p.m * p.m * p.h * log.colpi) / (p.a * p.s * (p.m + m_primo))
}

#[derive(Clone, Copy, Debug)]
pub struct Nspt { pub grezzo: f64, pub falda: f64 }

pub fn nspt_di_log(log: &Log, beta_t: f64, falda: Falda) -> Nspt {
    let grezzo = beta_t * log.colpi;
    let fine = profondita_al_millimetro(log.end);
    let in_falda = fine >= profondita_al_millimetro(falda.da) && fine <= profondita_al_millimetro(falda.a);
    let f = if in_falda && grezzo > 15.0 { 15.0 + 0.5 * (grezzo - 15.0) } else { grezzo };
    Nspt { grezzo, falda: f }
}

// ---- strati ----

#[derive(Clone, Debug)]
pub struct StratoIn {
    pub id: String,
    pub coesivo: bool,
    /// Scelte dell'utente: (categoria, indice d'autore).
    pub scelte: Vec<(String, i64)>,
}

impl StratoIn {
    fn scelta(&self, categoria: &str) -> Option<i64> {
        self.scelte.iter().find(|(c, _)| c == categoria).map(|(_, i)| *i)
    }
}

#[derive(Clone, Debug)]
pub struct StratoEffettivo {
    pub strato: StratoIn,
    pub profondita_da: f64,
    pub profondita_a: f64,
    pub nspt_grezzo: f64,
    pub nspt_falda: f64,
    pub rpd_medio: f64,
    pub n_intervalli: usize,
}

/// Strati presenti in una prova (con almeno un intervallo), con le medie sugli intervalli.
pub fn strati_effettivi_prova(logs: &[Log], strati: &[StratoIn], instrument: &Value, step_cm: f64, falda: Falda) -> Vec<StratoEffettivo> {
    if logs.is_empty() || strati.is_empty() { return vec![]; }
    let beta_t = beta_t_strumento(instrument, step_cm);
    // litologia effettiva di ogni intervallo: eredita dall'ultimo che la dichiara, parte dal primo strato
    let mut corrente = &strati[0].id;
    let lit: Vec<&String> = logs.iter().map(|l| { if let Some(x) = &l.litologia { corrente = x; } corrente }).collect();
    let effettivo = |id: &String| strati.iter().find(|s| &s.id == id).unwrap_or(&strati[0]).id.clone();
    let mut r = vec![];
    for strato in strati {
        let mut n = 0usize;
        let (mut sg, mut sf, mut sr) = (0.0, 0.0, 0.0);
        let (mut da, mut a) = (f64::INFINITY, f64::NEG_INFINITY);
        for (i, log) in logs.iter().enumerate() {
            if effettivo(lit[i]) != strato.id || log.solo_grafico { continue; }
            let ns = nspt_di_log(log, beta_t, falda);
            sg += ns.grezzo; sf += ns.falda; sr += rpd_di_log(log, instrument, step_cm);
            if log.start < da { da = log.start; }
            if log.end > a { a = log.end; }
            n += 1;
        }
        if n == 0 { continue; }
        let n_f = n as f64;
        r.push(StratoEffettivo { strato: strato.clone(), profondita_da: da, profondita_a: a, nspt_grezzo: sg / n_f, nspt_falda: sf / n_f, rpd_medio: sr / n_f, n_intervalli: n });
    }
    r.sort_by(|x, y| x.profondita_da.partial_cmp(&y.profondita_da).unwrap_or(std::cmp::Ordering::Equal));
    r
}

// ---- elaborazione ----

pub fn calcola_cr(prof: f64) -> f64 { if prof < 4.0 { 0.7 } else if prof < 6.0 { 0.85 } else if prof < 10.0 { 0.95 } else { 1.0 } }

/// N1,60 con CN = √(Pa/σ'v0), Pa = 9,765 t/m² come σ'v0, tetto 1,5 (decisione di Romeo del 17/11/2026).
pub fn calcola_n160(nf: f64, cr: f64, s0: f64) -> f64 {
    let r = (9.765 / s0).sqrt();
    if r > 1.5 { nf * cr * 1.5 } else { nf * cr * r }
}

pub fn condizione_falda(da: f64, a: f64, falda_da: f64, falda_a: f64) -> &'static str {
    let (da, a, fd, fa) = (profondita_al_millimetro(da), profondita_al_millimetro(a), profondita_al_millimetro(falda_da), profondita_al_millimetro(falda_a));
    if a <= fd { return "NO"; }
    if da >= fa { return "NO"; }
    if a > fd && da < fd { return "IN PARTE"; }
    "SI"
}

#[derive(Clone, Debug)]
pub struct PreElaborazione {
    pub spessore: f64,
    pub profondita_media: f64,
    pub in_falda: &'static str,
    pub peso_secco: Option<f64>,
    pub peso_saturo: Option<f64>,
    pub gamma_h: f64,
    pub sigma_v0: f64,
    pub cr: f64,
    pub n160: f64,
    pub stato_consistenza: &'static str,
}

#[derive(Clone, Debug)]
pub struct CandidatoCalcolato {
    pub index: usize,
    pub autore: &'static str,
    pub terreno: Option<&'static str>,
    pub natura: Option<&'static str>,
    pub valore: Valore,
}

#[derive(Clone, Debug)]
pub struct CategoriaCalcolata {
    pub id: &'static str,
    pub candidati: Vec<CandidatoCalcolato>,
    /// Indice (dentro `candidati`) del candidato scelto dall'utente.
    pub selezionato: Option<usize>,
}

#[derive(Clone, Debug)]
pub struct Derivati { pub qu: f64, pub k0: Option<f64>, pub poisson: Option<f64> }

#[derive(Clone, Debug)]
pub struct Elaborato {
    pub strato_id: String,
    pub pre: PreElaborazione,
    pub categorie: Vec<CategoriaCalcolata>,
    pub derivati: Derivati,
}

fn candidati_compatibili(c: &Categoria, coesivo: bool) -> bool {
    match c.applicabilita {
        Applicabilita::Granulare => !coesivo,
        Applicabilita::Coesivo => coesivo,
        _ => true,
    }
}

/// Elabora una prova: strati effettivi (dal più superficiale) + falda → pre-elaborazione, correlazioni, derivati.
pub fn elabora_strati_prova(strati: &[StratoEffettivo], falda: Falda) -> Vec<Elaborato> {
    let cat_peso = &CATEGORIE[0];
    let mut base_cumulata = 0.0;
    let mut somma_gamma_h_prec = 0.0;
    let mut pre_elab: Vec<PreElaborazione> = vec![];
    for s in strati {
        let (da, a) = (s.profondita_da, s.profondita_a);
        let spessore = a - da;
        let profondita_media = spessore / 2.0 + base_cumulata;
        let in_falda = condizione_falda(da, a, falda.da, falda.a);
        let idx = s.strato.scelta("pesoDiVolume");
        let cand = idx.filter(|i| *i >= 0 && (*i as usize) < cat_peso.candidati.len()).map_or(0, |i| i as usize);
        let ctx_peso = Ctx { nspt_falda: s.nspt_falda, nspt_grezzo: s.nspt_grezzo, sigma_v0: f64::NAN, n160: f64::NAN, profondita_media: f64::NAN, in_falda: "", is_coesivo: s.strato.coesivo, peso_saturo_selezionato: None };
        let (peso_secco, peso_saturo) = match (cat_peso.candidati[cand].calcola)(&ctx_peso) { Valore::Peso { secco, saturo } => (secco, saturo), Valore::N(_) => (None, None) };
        // peso nullo = null in JS: nelle operazioni vale 0, come `null * x`
        let (ps, pa) = (peso_secco.unwrap_or(0.0), peso_saturo.unwrap_or(0.0));
        let gamma_h = match in_falda {
            "NO" => ps * spessore,
            "SI" => pa * spessore - spessore,
            _ => ps * (falda.da - da) + pa * (a - falda.da) - (a - falda.da),
        };
        let gamma_h_mezzi = if profondita_media <= falda.da { (ps * spessore) / 2.0 } else { ps * (falda.da - da) + pa * (profondita_media - falda.da) - (profondita_media - falda.da) };
        let contributo = if in_falda == "IN PARTE" { gamma_h_mezzi } else { gamma_h / 2.0 };
        let sigma_v0 = contributo + somma_gamma_h_prec;
        let cr = calcola_cr(profondita_media);
        let n160 = calcola_n160(s.nspt_falda, cr, sigma_v0);
        pre_elab.push(PreElaborazione {
            spessore, profondita_media, in_falda, peso_secco, peso_saturo, gamma_h, sigma_v0, cr, n160,
            stato_consistenza: classifica_consistenza(s.strato.coesivo, s.nspt_falda, s.nspt_grezzo),
        });
        base_cumulata = a;
        somma_gamma_h_prec += gamma_h;
    }

    strati.iter().zip(&pre_elab).map(|(s, pre)| {
        let ctx = Ctx { nspt_falda: s.nspt_falda, nspt_grezzo: s.nspt_grezzo, sigma_v0: pre.sigma_v0, n160: pre.n160, profondita_media: pre.profondita_media, in_falda: pre.in_falda, is_coesivo: s.strato.coesivo, peso_saturo_selezionato: pre.peso_saturo };
        let categorie: Vec<CategoriaCalcolata> = CATEGORIE.iter().map(|cat| {
            let candidati: Vec<CandidatoCalcolato> = if candidati_compatibili(cat, s.strato.coesivo) {
                cat.candidati.iter().enumerate().map(|(i, c)| CandidatoCalcolato { index: i, autore: c.autore, terreno: c.terreno, natura: c.natura, valore: (c.calcola)(&ctx) }).collect()
            } else { vec![] };
            let selezionato = s.strato.scelta(cat.id).and_then(|i| candidati.iter().position(|c| c.index as i64 == i));
            CategoriaCalcolata { id: cat.id, candidati, selezionato }
        }).collect();
        let phi = categorie.iter().find(|c| c.id == "angoloAttrito").and_then(|c| c.selezionato.map(|i| match c.candidati[i].valore { Valore::N(v) => v, _ => f64::NAN }));
        let derivati = Derivati {
            qu: 12.0 * s.nspt_falda * 0.0102,
            k0: phi.map(|p| 1.0 - (p * std::f64::consts::PI / 180.0).sin()),
            poisson: phi.map(|p| 0.1 + (0.3 * (p - 25.0)) / 20.0),
        };
        Elaborato { strato_id: s.strato.id.clone(), pre: pre.clone(), categorie, derivati }
    }).collect()
}
