//! Le migrazioni Rust devono dare gli stessi dati di quelle JS (golden/migrazioni.json, da genera_migrazioni.js).
use dpsh_core::migrazioni::*;
use serde_json::Value;

fn golden() -> Value {
    let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../golden/migrazioni.json");
    serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap()
}

#[test]
fn migrazioni_come_il_js() {
    let g = golden();
    let ora = Orologio { now_ms: g["orologio"]["nowMs"].as_i64().unwrap(), oggi: g["orologio"]["oggi"].as_str().unwrap().into() };
    let pre = Predefiniti { header: g["predefiniti"]["header"].clone(), instrument: g["predefiniti"]["instrument"].clone(), settings: g["predefiniti"]["settings"].clone() };
    for caso in g["casi"].as_array().unwrap() {
        let nome = caso["nome"].as_str().unwrap();
        let (uscita, applicate) = migra_dati(caso["ingresso"].clone(), caso["versione"].as_i64().unwrap(), &pre, &ora).unwrap();
        assert_eq!(uscita, caso["uscita"], "dati diversi nel caso «{}»", nome);
        let attese = caso["applicate"].as_array().unwrap();
        assert_eq!(applicate.len(), attese.len(), "passi applicati nel caso «{}»", nome);
        for (a, e) in applicate.iter().zip(attese) {
            assert_eq!((a.da, a.a, a.descrizione), (e["da"].as_i64().unwrap(), e["a"].as_i64().unwrap(), e["descrizione"].as_str().unwrap()), "{}", nome);
        }
    }
}

#[test]
fn controllo_versione_dei_file() {
    for c in golden()["controlli"].as_array().unwrap() {
        let v = c["versione"].as_i64();
        let atteso = c["esito"].as_str().unwrap();
        match controlla_versione_file_importato(v) {
            Ok(()) => assert_eq!(atteso, "ok", "{:?}", v),
            Err(m) => assert_eq!(m, atteso, "{:?}", v),
        }
    }
}

#[test]
fn versione_dei_dati_e_dei_file() {
    for c in golden()["versioni"].as_array().unwrap() {
        assert_eq!(versione_dei_dati(&c["ingresso"]), c["dati"].as_i64(), "dati {}", c["ingresso"]);
        assert_eq!(versione_file_importato(&c["ingresso"]), c["file"].as_i64(), "file {}", c["ingresso"]);
    }
}
