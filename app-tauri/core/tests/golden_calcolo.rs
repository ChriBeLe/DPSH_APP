//! Il motore Rust deve dare gli stessi numeri del motore JS (golden/golden.json, da genera.js).
use dpsh_core::calcolo::*;
use dpsh_core::formule::*;
use serde_json::Value;

/// numero, `null` (Infinity di JSON nei campi opzionali) o testo "NaN"/"Infinity" scritti da genera.js
fn num(v: &Value) -> f64 {
    match v {
        Value::Number(n) => n.as_f64().unwrap(),
        Value::String(s) if s == "NaN" => f64::NAN,
        Value::String(s) if s == "Infinity" => f64::INFINITY,
        Value::String(s) if s == "-Infinity" => f64::NEG_INFINITY,
        Value::Null => f64::NAN,
        _ => panic!("numero? {v}"),
    }
}

fn uguali(a: f64, b: f64) -> bool {
    (a.is_nan() && b.is_nan()) || a == b || (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1.0)
}

fn verifica(ctx: &str, rust: f64, js: &Value) {
    assert!(uguali(rust, num(js)), "{ctx}: Rust {rust} / JS {js}");
}

fn opt(ctx: &str, rust: Option<f64>, js: &Value) {
    match (rust, js) {
        (None, Value::Null) => {}
        (Some(r), j) => verifica(ctx, r, j),
        (None, j) => panic!("{ctx}: Rust None / JS {j}"),
    }
}

#[test]
fn motore_come_il_js() {
    let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../golden/golden.json");
    let g: Value = serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap();
    let mut controlli = 0usize;
    for (nome, caso) in g.as_object().unwrap() {
        let ing = &caso["ingresso"];
        let strumento = &ing["strumento"];
        let step_cm = num(&ing["stepCm"]);
        let falda = Falda { da: num(&ing["falda"]["faldaDa"]), a: num(&ing["falda"]["faldaA"]) };
        let logs: Vec<Log> = ing["logs"].as_array().unwrap().iter().map(Log::da_json).collect();
        let modo = caso["modo"].as_str().unwrap();
        let scelta = caso["scelta"].as_i64();
        let strati: Vec<StratoIn> = ing["strati"].as_array().unwrap().iter().map(|s| StratoIn {
            id: s["id"].as_str().unwrap().into(),
            coesivo: match modo { "reale" => s["behavior"] == "coesivo", "coesivo" => true, _ => false },
            scelte: scelta.map_or(vec![], |i| CATEGORIE.iter().map(|c| (c.id.to_string(), i)).collect()),
        }).collect();

        let beta = beta_t_strumento(strumento, step_cm);
        verifica(&format!("{nome} βt"), beta, &caso["betaT"]);
        for (i, iv) in caso["intervalli"].as_array().unwrap().iter().enumerate() {
            let n = nspt_di_log(&logs[i], beta, falda);
            verifica(&format!("{nome} nspt grezzo #{i}"), n.grezzo, &iv["nspt"]["nsptGrezzo"]);
            verifica(&format!("{nome} nspt' #{i}"), n.falda, &iv["nspt"]["nsptFalda"]);
            verifica(&format!("{nome} rpd #{i}"), rpd_di_log(&logs[i], strumento, step_cm), &iv["rpd"]);
            controlli += 3;
        }

        let eff = strati_effettivi_prova(&logs, &strati, strumento, step_cm, falda);
        let eff_js = caso["strati_effettivi"].as_array().unwrap();
        assert_eq!(eff.len(), eff_js.len(), "{nome}: numero strati effettivi");
        for (e, j) in eff.iter().zip(eff_js) {
            assert_eq!(e.strato.id, j["id"].as_str().unwrap(), "{nome}: ordine strati");
            for (k, v) in [("profonditaDa", e.profondita_da), ("profonditaA", e.profondita_a), ("nsptGrezzo", e.nspt_grezzo), ("nsptFalda", e.nspt_falda), ("rpdMedio", e.rpd_medio), ("nIntervalli", e.n_intervalli as f64)] {
                verifica(&format!("{nome} strato {} {k}", e.strato.id), v, &j[k]);
                controlli += 1;
            }
        }

        let el = elabora_strati_prova(&eff, falda);
        let el_js = caso["elaborati"].as_array().unwrap();
        assert_eq!(el.len(), el_js.len());
        for (e, j) in el.iter().zip(el_js) {
            let pj = &j["preElaborazione"];
            let ctx = format!("{nome} strato {}", e.strato_id);
            assert_eq!(e.pre.in_falda, pj["inFalda"].as_str().unwrap(), "{ctx} inFalda");
            assert_eq!(e.pre.stato_consistenza, pj["statoConsistenza"].as_str().unwrap(), "{ctx} consistenza");
            for (k, v) in [("spessore", e.pre.spessore), ("profonditaMedia", e.pre.profondita_media), ("gammaH", e.pre.gamma_h), ("sigmaV0", e.pre.sigma_v0), ("cr", e.pre.cr), ("n160", e.pre.n160)] {
                verifica(&format!("{ctx} {k}"), v, &pj[k]);
                controlli += 1;
            }
            opt(&format!("{ctx} pesoSecco"), e.pre.peso_secco, &pj["pesoSecco"]);
            opt(&format!("{ctx} pesoSaturo"), e.pre.peso_saturo, &pj["pesoSaturo"]);
            for cat in &e.categorie {
                let cj = &j["categorie"][cat.id];
                let cand_js = cj["candidati"].as_array().unwrap();
                assert_eq!(cat.candidati.len(), cand_js.len(), "{ctx} {}: candidati compatibili", cat.id);
                for (c, cjs) in cat.candidati.iter().zip(cand_js) {
                    assert_eq!(c.index as i64, cjs["index"].as_i64().unwrap());
                    assert_eq!(c.autore, cjs["autore"].as_str().unwrap());
                    assert_eq!(c.terreno, cjs["terreno"].as_str());
                    assert_eq!(c.natura, cjs["natura"].as_str());
                    let nome_c = format!("{ctx} {} #{} {}", cat.id, c.index, c.autore);
                    match c.valore {
                        Valore::N(v) => verifica(&nome_c, v, &cjs["valore"]),
                        Valore::Peso { secco, saturo } => { opt(&format!("{nome_c} secco"), secco, &cjs["valore"]["secco"]); opt(&format!("{nome_c} saturo"), saturo, &cjs["valore"]["saturo"]); }
                    }
                    controlli += 1;
                }
                let sel_js = cj["selezionato"].as_object().map(|o| o["index"].as_i64().unwrap());
                assert_eq!(cat.selezionato.map(|i| cat.candidati[i].index as i64), sel_js, "{ctx} {} selezionato", cat.id);
            }
            verifica(&format!("{ctx} qu"), e.derivati.qu, &j["derivati"]["qu"]);
            opt(&format!("{ctx} K0"), e.derivati.k0, &j["derivati"]["K0"]);
            opt(&format!("{ctx} poisson"), e.derivati.poisson, &j["derivati"]["poisson"]);
        }
    }
    println!("{controlli} numeri confrontati");
    assert!(controlli > 5000);
}
