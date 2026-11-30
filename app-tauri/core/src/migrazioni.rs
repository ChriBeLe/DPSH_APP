//! Versione dello schema dei dati e migrazioni 0→5.
//! Porting 1:1 di `src/js/004_funzioni-sperimentali.js` (migrazione0a1) e `004b_versione-dello-schema-e-migrazioni.js`.
//! Lavorano su `serde_json::Value` come il JS lavora su oggetti: un campo che non c'era resta assente.

use serde_json::{json, Map, Number, Value};

pub const VERSIONE_SCHEMA_DATI: i64 = 5;
pub const VERSIONE_SCHEMA_LETTA: i64 = 5;

/// Orologio passato dall'esterno: gli id delle prove vecchie nascono dall'ora (come `Date.now()` nel JS).
#[derive(Clone, Debug)]
pub struct Orologio {
    pub now_ms: i64,
    /// Data di oggi, `AAAA-MM-GG`.
    pub oggi: String,
}

/// Valori di serie per le prove vecchie senza strumento o impostazioni.
#[derive(Clone, Debug, Default)]
pub struct Predefiniti {
    pub header: Value,
    pub instrument: Value,
    pub settings: Value,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Applicata {
    pub da: i64,
    pub a: i64,
    pub descrizione: &'static str,
}

const DESCRIZIONI: [&str; 5] = [
    "versione dello schema; i salvataggi di prima dei progetti diventano progetti",
    "passaggio telefono ↔ PC: ultima modifica vera, impronte dei passaggi, ora ISO delle foto nuove, progetto nelle correzioni registrate",
    "la «Modalità Espansa» diventa la preferenza «tasto Registra visibile»",
    "profondità degli intervalli arrotondate al millimetro (1,9999999999999998 → 2)",
    "immagini e dati grandi (carte intestate, DTM) fuori dal testo salvato: compaiono man mano come riferimenti, i dati non cambiano",
];

// ---- piccoli aiuti che riproducono la semantica di JS ----

/// Verità come in JS: `0`, `""`, `null`, `false`, assente sono falsi.
fn vero(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::String(s)) => !s.is_empty(),
        Some(Value::Number(n)) => n.as_f64().map_or(true, |f| f != 0.0 && !f.is_nan()),
        Some(_) => true,
    }
}

/// `v || predefinito`.
fn o(v: Option<&Value>, predefinito: Value) -> Value {
    if vero(v) { v.cloned().unwrap() } else { predefinito }
}

/// Testo come in una stringa-modello JS (`${v}`).
fn testo(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Null => "null".into(),
        _ => v.to_string(),
    }
}

fn oggetto(v: Option<&Value>) -> bool {
    matches!(v, Some(Value::Object(_)) | Some(Value::Array(_)))
}

/// Un numero JS: intero se non ha parte decimale (JS non distingue 2 da 2.0, JSON.stringify scrive 2).
fn numero(f: f64) -> Value {
    if f.fract() == 0.0 && f.abs() < 9.0e15 {
        Value::Number(Number::from(f as i64))
    } else {
        Number::from_f64(f).map_or(Value::Null, Value::Number)
    }
}

/// `Math.round(v * 1000) / 1000` di JS (la metà arrotonda verso +∞), solo su numeri finiti.
fn mm(v: &Value) -> Value {
    match v {
        Value::Number(n) => match n.as_f64() {
            Some(f) if f.is_finite() => numero(((f * 1000.0) + 0.5).floor() / 1000.0),
            _ => v.clone(),
        },
        _ => v.clone(),
    }
}

/// `str.replace(/[^a-zA-Z0-9]/g, '_')` sulle unità UTF-16 di JS: un carattere fuori dal piano base conta due.
fn solo_alfanumerico(s: &str) -> String {
    let mut r = String::new();
    for c in s.chars() {
        if c.is_ascii_alphanumeric() { r.push(c) } else { r.push_str(if c.len_utf16() == 2 { "__" } else { "_" }) }
    }
    r
}

fn scrivi_versione(dati: &mut Value, v: i64) {
    if let Value::Object(m) = dati {
        m.insert("versioneSchema".into(), json!(v));
    }
}

fn ogni_prova(dati: &mut Value, mut f: impl FnMut(&mut Value)) {
    if let Some(Value::Object(progetti)) = dati.get_mut("projects") {
        for (_, p) in progetti.iter_mut() {
            if let Some(Value::Object(prove)) = p.get_mut("surveys") {
                for (_, sv) in prove.iter_mut() {
                    f(sv)
                }
            }
        }
    }
}

// ---- le migrazioni ----

fn strati_iniziali() -> Value {
    json!([{ "id": "strato_1", "name": "Strato 1", "color": "#fbbf24" }])
}

/// Una prova per il formato 1, da un oggetto (prova sciolta o voce dell'archivio) con `header`, ecc.
fn prova_nuova(id: &str, item: &Value, pre: &Predefiniti) -> Value {
    let g = |k: &str| item.get(k);
    json!({
        "id": id,
        "header": o(g("header"), pre.header.clone()),
        "instrument": o(g("instrument"), pre.instrument.clone()),
        "settings": o(g("settings"), pre.settings.clone()),
        "currentCount": o(g("currentCount"), json!(0)),
        "currentDepthStart": o(g("currentDepthStart"), json!(0)),
        "currentRod": o(g("currentRod"), json!(1)),
        "logs": o(g("logs"), json!([])),
        "strati": o(g("strati"), strati_iniziali()),
        "photos": o(g("photos"), json!([])),
    })
}

fn campo<'a>(v: &'a Value, a: &str, b: &str) -> Option<&'a Value> {
    v.get(a).and_then(|x| x.get(b))
}

fn migrazione_0_1(dati: &mut Value, pre: &Predefiniti, ora: &Orologio) {
    if oggetto(dati.get("projects")) {
        return scrivi_versione(dati, 1);
    }
    let mut progetti = Map::new();
    let archivio: Vec<Value> = match dati.get("archive") {
        Some(Value::Object(m)) => m.values().cloned().collect(),
        _ => vec![],
    };
    if !archivio.is_empty() {
        // raggruppa per comune, nell'ordine in cui compaiono
        let mut gruppi: Vec<(String, Vec<Value>)> = vec![];
        for item in archivio {
            let c = campo(&item, "header", "comune");
            let chiave = if vero(c) { testo(c.unwrap()) } else { "Progetto".into() };
            match gruppi.iter_mut().find(|(k, _)| *k == chiave) {
                Some((_, v)) => v.push(item),
                None => gruppi.push((chiave, vec![item])),
            }
        }
        for (g_idx, (c_key, items)) in gruppi.iter().enumerate() {
            let primo = &items[0];
            let proj_id = format!("PROJ_{}_{}_{}", solo_alfanumerico(c_key), ora.now_ms, g_idx);
            let mut prove = Map::new();
            for (idx, item) in items.iter().enumerate() {
                let prova_nr = campo(item, "header", "provaNr");
                let nr = if vero(prova_nr) { testo(prova_nr.unwrap()) } else { (idx + 1).to_string() };
                let surv_id = format!("SURV_{}_{}_{}", nr, ora.now_ms, idx);
                prove.insert(surv_id.clone(), prova_nuova(&surv_id, item, pre));
            }
            progetti.insert(proj_id.clone(), json!({
                "id": proj_id,
                "name": format!("Progetto {}", c_key),
                "comune": c_key,
                "committente": o(campo(primo, "header", "committente"), json!("")),
                "localita": o(campo(primo, "header", "localita"), json!("")),
                "operator": o(campo(primo, "settings", "operator"), json!("")),
                "date": o(campo(primo, "header", "date"), json!(ora.oggi)),
                "updatedAt": ora.now_ms,
                "surveys": prove,
            }));
        }
    } else if vero(dati.get("header")) {
        let comune = o(campo(dati, "header", "comune"), json!("Nuovo progetto"));
        let proj_id = format!("PROJ_{}", ora.now_ms);
        let surv_id = "SURV_1";
        let mut prove = Map::new();
        prove.insert(surv_id.into(), prova_nuova(surv_id, dati, pre));
        progetti.insert(proj_id.clone(), json!({
            "id": proj_id,
            "name": comune,
            "comune": o(campo(dati, "header", "comune"), json!("")),
            "committente": o(campo(dati, "header", "committente"), json!("")),
            "localita": o(campo(dati, "header", "localita"), json!("")),
            "operator": o(campo(dati, "settings", "operator"), json!("")),
            "date": o(campo(dati, "header", "date"), json!(ora.oggi)),
            "updatedAt": ora.now_ms,
            "surveys": prove,
        }));
    }
    let primo_prog = progetti.keys().next().cloned();
    let prima_prova = primo_prog.as_ref().and_then(|p| progetti[p]["surveys"].as_object().and_then(|s| s.keys().next().cloned()));
    dati["projects"] = Value::Object(progetti);
    dati["currentProjectId"] = primo_prog.map_or(Value::Null, Value::String);
    dati["currentSurveyId"] = prima_prova.map_or(Value::Null, Value::String);
    scrivi_versione(dati, 1);
}

fn migrazione_2_3(dati: &mut Value) {
    fn converti(imp: &mut Value, anche_preferenza: bool) {
        if let Value::Object(m) = imp {
            m.shift_remove("expandedMode");
            m.shift_remove("compactMode");
            if anche_preferenza {
                m.insert("tastoRegistraVisibile".into(), json!(true));
            }
        }
    }
    if vero(dati.get("settings")) {
        if let Some(s) = dati.get_mut("settings") { converti(s, true) }
    }
    ogni_prova(dati, |sv| {
        if vero(sv.get("settings")) {
            if let Some(s) = sv.get_mut("settings") { converti(s, false) }
        }
    });
    scrivi_versione(dati, 3);
}

fn migrazione_3_4(dati: &mut Value) {
    fn profondita(c: &mut Value) {
        if let Some(Value::Array(logs)) = c.get_mut("logs") {
            for log in logs.iter_mut() {
                if let Value::Object(m) = log {
                    for k in ["start", "end"] {
                        if let Some(v) = m.get_mut(k) { *v = mm(v) }
                    }
                }
            }
        }
        if let Value::Object(m) = c {
            if let Some(v) = m.get_mut("currentDepthStart") { *v = mm(v) }
        }
    }
    profondita(dati);
    ogni_prova(dati, profondita);
    scrivi_versione(dati, 4);
}

/// Applica in ordine le migrazioni da `versione` fino a `VERSIONE_SCHEMA_DATI`.
/// Errore se manca un passaggio (un buco nel registro è un errore di chi sviluppa).
pub fn migra_dati(dati: Value, versione: i64, pre: &Predefiniti, ora: &Orologio) -> Result<(Value, Vec<Applicata>), String> {
    let mut dati = dati;
    let mut applicate = vec![];
    let mut v = versione;
    // Come il JS: dati più nuovi ma leggibili si leggono così come sono (oggi LETTA == DATI, il ramo non scatta).
    if v > VERSIONE_SCHEMA_DATI && v <= VERSIONE_SCHEMA_LETTA {
        scrivi_versione(&mut dati, VERSIONE_SCHEMA_DATI);
        v = VERSIONE_SCHEMA_DATI;
    }
    while v < VERSIONE_SCHEMA_DATI {
        match v {
            0 => migrazione_0_1(&mut dati, pre, ora),
            1 => scrivi_versione(&mut dati, 2),
            2 => migrazione_2_3(&mut dati),
            3 => migrazione_3_4(&mut dati),
            4 => scrivi_versione(&mut dati, 5),
            _ => return Err(format!("nessuna migrazione registrata dalla versione {}", v)),
        }
        applicate.push(Applicata { da: v, a: v + 1, descrizione: DESCRIZIONI[v as usize] });
        v += 1;
    }
    Ok((dati, applicate))
}

// ---- versione dei file ----

/// 0 se non dichiara la versione, `None` se ne dichiara una non valida o non è un oggetto.
pub fn versione_dei_dati(dati: &Value) -> Option<i64> {
    let m = dati.as_object()?;
    match m.get("versioneSchema") {
        None | Some(Value::Null) => Some(0),
        Some(Value::Number(n)) => n.as_i64().filter(|v| *v >= 0).or_else(|| {
            // 3.0 per JS è un intero valido
            n.as_f64().filter(|f| f.fract() == 0.0 && *f >= 0.0).map(|f| f as i64)
        }),
        Some(_) => None,
    }
}

/// Versione di un file da importare: sul contenitore, dentro `state`, oppure 0.
pub fn versione_file_importato(contenuto: &Value) -> Option<i64> {
    let m = contenuto.as_object()?;
    if !matches!(m.get("versioneSchema"), None | Some(Value::Null)) {
        return versione_dei_dati(contenuto);
    }
    if let Some(s @ Value::Object(_)) = m.get("state") {
        return versione_dei_dati(s);
    }
    Some(0)
}

/// Rifiuta, prima di scrivere qualsiasi cosa, un file che questa versione non sa leggere.
pub fn controlla_versione_file_importato(versione: Option<i64>) -> Result<(), String> {
    match versione {
        None => Err("Il file dichiara una versione dei dati non valida: non è stato importato niente.".into()),
        Some(v) if v > VERSIONE_SCHEMA_LETTA => Err(format!(
            "Il file è stato creato da una versione più nuova dell'app (formato dati {}; questa versione legge fino al {}).\n\nAggiorna l'app e riprova: non è stato importato niente.",
            v, VERSIONE_SCHEMA_LETTA
        )),
        _ => Ok(()),
    }
}
