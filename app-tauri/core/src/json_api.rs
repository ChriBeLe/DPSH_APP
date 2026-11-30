//! Ponte JSON per il browser/WebView: stessa forma dei dati che `elaboraStratiProva` del JS riceve e restituisce.
//! Ingresso: `{ "strati": [{id, isCoesivo, parametriAvanzati, profonditaDa, profonditaA, nsptGrezzo, nsptFalda}], "falda": {faldaDa, faldaA} }`
//! (nel JSON `Infinity` diventa `null`: per la falda vuol dire «assente»). Uscita: l'array di `elaboraStratiProva`,
//! con `null` al posto di NaN/Infinity.

use crate::calcolo::*;
use crate::formule::Valore;
use serde_json::{json, Map, Number, Value};

fn n(f: f64) -> Value { Number::from_f64(f).map_or(Value::Null, Value::Number) }
fn on(f: Option<f64>) -> Value { f.map_or(Value::Null, n) }
fn leggi(v: &Value, k: &str) -> f64 { match v.get(k) { Some(Value::Number(x)) => x.as_f64().unwrap_or(f64::NAN), Some(Value::Null) | None => f64::INFINITY, _ => f64::NAN } }

pub fn elabora_json(input: &str) -> Result<String, String> {
    let v: Value = serde_json::from_str(input).map_err(|e| e.to_string())?;
    let falda = Falda { da: leggi(&v["falda"], "faldaDa"), a: leggi(&v["falda"], "faldaA") };
    let mut strati = vec![];
    for s in v["strati"].as_array().ok_or("strati mancanti")? {
        let scelte = match s.get("parametriAvanzati") {
            Some(Value::Object(m)) => m.iter().filter_map(|(k, x)| x.get("autoreIndex").and_then(Value::as_i64).map(|i| (k.clone(), i))).collect(),
            _ => vec![],
        };
        let num = |k: &str| s.get(k).and_then(Value::as_f64).unwrap_or(f64::NAN);
        strati.push(StratoEffettivo {
            strato: StratoIn { id: s["id"].as_str().ok_or("id mancante")?.into(), coesivo: s["isCoesivo"].as_bool().unwrap_or(false), scelte },
            profondita_da: num("profonditaDa"), profondita_a: num("profonditaA"),
            nspt_grezzo: num("nsptGrezzo"), nspt_falda: num("nsptFalda"),
            rpd_medio: 0.0, n_intervalli: 0,
        });
    }
    let out: Vec<Value> = strati.iter().zip(elabora_strati_prova(&strati, falda)).map(|(s, e)| {
        let p = &e.pre;
        let mut categorie = Map::new();
        for cat in &e.categorie {
            let cand: Vec<Value> = cat.candidati.iter().map(|c| json!({
                "index": c.index, "autore": c.autore, "terreno": c.terreno, "natura": c.natura,
                "valore": match c.valore { Valore::N(x) => n(x), Valore::Peso { secco, saturo } => json!({"secco": on(secco), "saturo": on(saturo)}) },
            })).collect();
            let sel = cat.selezionato.map_or(Value::Null, |i| cand[i].clone());
            categorie.insert(cat.id.into(), json!({"candidati": cand, "selezionato": sel}));
        }
        json!({
            "stratoId": e.strato_id,
            "preElaborazione": {
                "spessore": n(p.spessore), "profonditaMedia": n(p.profondita_media), "inFalda": p.in_falda,
                "pesoSecco": on(p.peso_secco), "pesoSaturo": on(p.peso_saturo), "gammaH": n(p.gamma_h), "sigmaV0": n(p.sigma_v0),
                "cr": n(p.cr), "n160": n(p.n160), "statoConsistenza": p.stato_consistenza,
                "nsptGrezzo": n(s.nspt_grezzo), "nsptFalda": n(s.nspt_falda),
            },
            "categorie": categorie,
            "derivati": {"qu": n(e.derivati.qu), "K0": on(e.derivati.k0), "poisson": on(e.derivati.poisson)},
        })
    }).collect();
    Ok(Value::Array(out).to_string())
}
