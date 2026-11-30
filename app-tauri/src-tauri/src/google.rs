//! Accesso con Google per la app da PC (OAuth "app installata": browser di sistema + indirizzo locale + PKCE).
//! Dentro la finestra Tauri il login di Google Identity Services non può partire: la pagina sta su
//! http://tauri.localhost, che Google non accetta come origine, e Google non vuole il login dentro una webview.
//! Qui la app apre il browser di Windows, aspetta la risposta su http://127.0.0.1:<porta> e scambia il codice.
//! Il refresh token (per rinnovare senza chiedere di nuovo) sta in un file nella cartella dati dell'utente.
//! Client ID e secret entrano solo al momento della build (segreti di GitHub): per Google, in un'app installata
//! il secret non è un segreto vero, ma il repository è pubblico e non lo teniamo lì.

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

const CLIENT_ID: Option<&str> = option_env!("DPSH_GOOGLE_CLIENT_ID");
const CLIENT_SECRET: Option<&str> = option_env!("DPSH_GOOGLE_CLIENT_SECRET");
const SCOPE: &str = "https://www.googleapis.com/auth/drive.appdata https://www.googleapis.com/auth/drive.file";
const URL_AUTH: &str = "https://accounts.google.com/o/oauth2/v2/auth";
const URL_TOKEN: &str = "https://oauth2.googleapis.com/token";
const URL_REVOCA: &str = "https://oauth2.googleapis.com/revoke";
const ATTESA_MAX: Duration = Duration::from_secs(300);
/// Se si preme di nuovo "Accedi", il tentativo precedente smette di aspettare.
static TENTATIVO: AtomicU64 = AtomicU64::new(0);

fn credenziali() -> Result<(&'static str, &'static str), String> {
    match (CLIENT_ID, CLIENT_SECRET) {
        (Some(i), Some(s)) if !i.trim().is_empty() && !s.trim().is_empty() => Ok((i.trim(), s.trim())),
        _ => Err("Questa versione della app non ha le chiavi di Google. Serve una versione nuova.".into()),
    }
}

fn casuale(n: usize) -> Result<String, String> {
    let mut b = vec![0u8; n];
    getrandom::getrandom(&mut b).map_err(|_| "Errore interno (numeri casuali).".to_string())?;
    Ok(URL_SAFE_NO_PAD.encode(b))
}

/// Codifica per URL (RFC 3986: lascia solo lettere, cifre e - . _ ~).
pub fn codifica(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~') { o.push(b as char) } else { o.push_str(&format!("%{b:02X}")) }
    }
    o
}

fn decodifica(s: &str) -> String {
    let b = s.as_bytes();
    let mut o = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'+' => o.push(b' '),
            b'%' if i + 2 < b.len() => {
                match u8::from_str_radix(std::str::from_utf8(&b[i + 1..i + 3]).unwrap_or("zz"), 16) {
                    Ok(v) => { o.push(v); i += 2; }
                    Err(_) => o.push(b'%'),
                }
            }
            c => o.push(c),
        }
        i += 1;
    }
    String::from_utf8_lossy(&o).into_owned()
}

/// Dalla prima riga "GET /?code=..&state=.. HTTP/1.1" ai parametri.
pub fn parametri(richiesta: &str) -> Vec<(String, String)> {
    let riga = richiesta.lines().next().unwrap_or("");
    let percorso = riga.split(' ').nth(1).unwrap_or("");
    let query = percorso.split_once('?').map(|x| x.1).unwrap_or("");
    query.split('&').filter(|p| !p.is_empty()).map(|p| {
        let (k, v) = p.split_once('=').unwrap_or((p, ""));
        (decodifica(k), decodifica(v))
    }).collect()
}

fn valore<'a>(p: &'a [(String, String)], k: &str) -> Option<&'a str> {
    p.iter().find(|x| x.0 == k).map(|x| x.1.as_str())
}

fn file_refresh(dir: &Path) -> PathBuf { dir.join("google.json") }

fn leggi_refresh(dir: &Path) -> Option<String> {
    let t = std::fs::read_to_string(file_refresh(dir)).ok()?;
    let v: Value = serde_json::from_str(&t).ok()?;
    v.get("refresh_token")?.as_str().filter(|s| !s.is_empty()).map(String::from)
}

fn scrivi_refresh(dir: &Path, rt: &str) {
    let _ = std::fs::create_dir_all(dir);
    let _ = std::fs::write(file_refresh(dir), json!({ "refresh_token": rt }).to_string());
}

enum Esito { Ok(Value), Revocato, Errore(String) }

/// POST al servizio dei token. 400/401 = permesso non più valido (revocato o scaduto).
fn chiedi_token(campi: &[(&str, &str)]) -> Esito {
    match ureq::post(URL_TOKEN).timeout(Duration::from_secs(20)).send_form(campi) {
        Ok(r) => match r.into_json::<Value>() {
            Ok(v) if v.get("access_token").and_then(|x| x.as_str()).is_some() => Esito::Ok(v),
            _ => Esito::Errore("Google ha dato una risposta che non capisco.".into()),
        },
        Err(ureq::Error::Status(400 | 401, _)) => Esito::Revocato,
        Err(ureq::Error::Status(c, _)) => Esito::Errore(format!("Google ha risposto {c}.")),
        Err(_) => Esito::Errore("Non riesco a raggiungere Google. Controlla la rete.".into()),
    }
}

fn risposta_js(v: &Value) -> Value {
    json!({ "access_token": v["access_token"], "expires_in": v.get("expires_in").cloned().unwrap_or(json!(3600)) })
}

/// Un token d'accesso. Prima prova a rinnovarlo senza finestre; se non si può e `interattivo` è vero,
/// apre il browser per il login.
pub fn token(dir: &Path, interattivo: bool, hint: Option<String>) -> Result<Value, String> {
    let (id, secret) = credenziali()?;
    if let Some(rt) = leggi_refresh(dir) {
        match chiedi_token(&[("client_id", id), ("client_secret", secret), ("refresh_token", &rt), ("grant_type", "refresh_token")]) {
            Esito::Ok(v) => return Ok(risposta_js(&v)),
            Esito::Revocato => { let _ = std::fs::remove_file(file_refresh(dir)); }
            Esito::Errore(e) => if !interattivo { return Err(e) },
        }
    }
    if !interattivo { return Err("Tocca «Accedi con Google» per riprendere.".into()); }
    login(dir, id, secret, hint)
}

fn login(dir: &Path, id: &str, secret: &str, hint: Option<String>) -> Result<Value, String> {
    let mio = TENTATIVO.fetch_add(1, Ordering::SeqCst) + 1;
    let ascolto = TcpListener::bind("127.0.0.1:0").map_err(|_| "Non riesco ad aprire la porta locale per il login.".to_string())?;
    let porta = ascolto.local_addr().map_err(|e| e.to_string())?.port();
    ascolto.set_nonblocking(true).map_err(|e| e.to_string())?;
    let redirect = format!("http://127.0.0.1:{porta}");
    let verifier = casuale(48)?;
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    let stato = casuale(24)?;
    let mut url = format!(
        "{URL_AUTH}?client_id={}&redirect_uri={}&response_type=code&scope={}&code_challenge={}&code_challenge_method=S256&state={}&access_type=offline&prompt=consent",
        codifica(id), codifica(&redirect), codifica(SCOPE), challenge, stato
    );
    if let Some(h) = hint.filter(|h| !h.is_empty()) { url.push_str(&format!("&login_hint={}", codifica(&h))); }
    open::that_detached(&url).map_err(|_| "Non riesco ad aprire il browser per il login.".to_string())?;

    let fine = Instant::now() + ATTESA_MAX;
    loop {
        if TENTATIVO.load(Ordering::SeqCst) != mio { return Err("Accesso annullato.".into()); }
        if Instant::now() > fine { return Err("Tempo scaduto: l'accesso nel browser non è finito.".into()); }
        let flusso = match ascolto.accept() {
            Ok((s, _)) => s,
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => { std::thread::sleep(Duration::from_millis(200)); continue; }
            Err(_) => continue,
        };
        let p = match leggi_richiesta(&flusso) { Some(t) => parametri(&t), None => continue };
        if valore(&p, "state") != Some(stato.as_str()) { rispondi(flusso, 404, "Pagina non valida."); continue; }
        if let Some(e) = valore(&p, "error") {
            rispondi(flusso, 200, "Accesso annullato. Puoi chiudere questa scheda e tornare a DPSH.");
            return Err(if e == "access_denied" { "Accesso annullato.".into() } else { format!("Google non ha concesso l'accesso ({}).", e.chars().take(60).collect::<String>()) });
        }
        let Some(codice) = valore(&p, "code") else { rispondi(flusso, 404, "Pagina non valida."); continue; };
        let esito = chiedi_token(&[("code", codice), ("client_id", id), ("client_secret", secret), ("redirect_uri", &redirect), ("grant_type", "authorization_code"), ("code_verifier", &verifier)]);
        return match esito {
            Esito::Ok(v) => {
                if let Some(rt) = v.get("refresh_token").and_then(|x| x.as_str()) { scrivi_refresh(dir, rt); }
                rispondi(flusso, 200, "Accesso fatto. Puoi chiudere questa scheda e tornare a DPSH.");
                Ok(risposta_js(&v))
            }
            Esito::Revocato => { rispondi(flusso, 200, "Accesso non riuscito. Torna a DPSH e riprova."); Err("Google ha rifiutato il codice di accesso. Riprova.".into()) }
            Esito::Errore(e) => { rispondi(flusso, 200, "Accesso non riuscito. Torna a DPSH e riprova."); Err(e) }
        };
    }
}

fn leggi_richiesta(mut s: &TcpStream) -> Option<String> {
    s.set_nonblocking(false).ok()?;
    s.set_read_timeout(Some(Duration::from_secs(5))).ok()?;
    let mut buf = Vec::new();
    let mut pezzo = [0u8; 2048];
    while buf.len() < 16384 {
        let n = s.read(&mut pezzo).ok()?;
        if n == 0 { break; }
        buf.extend_from_slice(&pezzo[..n]);
        if buf.windows(4).any(|w| w == b"\r\n\r\n") { break; }
    }
    Some(String::from_utf8_lossy(&buf).into_owned())
}

fn rispondi(mut s: TcpStream, codice: u16, testo: &str) {
    let corpo = format!("<!doctype html><meta charset=utf-8><title>DPSH</title><body style=\"font:18px system-ui;margin:3em\"><p>{testo}</p>");
    let _ = write!(s, "HTTP/1.1 {codice} OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}", corpo.len());
    let _ = s.flush();
}

/// "Esci": revoca il permesso da Google (se c'è rete) e toglie il file. Ferma un login in attesa.
pub fn esci(dir: &Path) {
    TENTATIVO.fetch_add(1, Ordering::SeqCst);
    if let Some(rt) = leggi_refresh(dir) {
        let _ = ureq::post(URL_REVOCA).timeout(Duration::from_secs(10)).send_form(&[("token", &rt)]);
    }
    let _ = std::fs::remove_file(file_refresh(dir));
}

#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn legge_i_parametri() {
        let p = parametri("GET /?state=ab%2Dc&code=4%2F0Ab+x HTTP/1.1\r\nHost: x\r\n\r\n");
        assert_eq!(valore(&p, "state"), Some("ab-c"));
        assert_eq!(valore(&p, "code"), Some("4/0Ab x"));
        assert!(parametri("GET /favicon.ico HTTP/1.1").is_empty());
        assert_eq!(decodifica("a%2"), "a%2");
    }
    #[test]
    fn codifica_url() {
        assert_eq!(codifica("http://127.0.0.1:5 a"), "http%3A%2F%2F127.0.0.1%3A5%20a");
    }
}
