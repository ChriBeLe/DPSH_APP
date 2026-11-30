//! Interfaccia C minima (senza wasm-bindgen): il JS scrive il JSON nella memoria del modulo,
//! chiama `dpsh_elabora` e legge la risposta `[stato u8][lunghezza u32 LE][testo]`. stato 0 = ok, 1 = errore.
use std::slice;

#[no_mangle]
pub extern "C" fn dpsh_alloc(len: usize) -> *mut u8 {
    let mut v = Vec::<u8>::with_capacity(len);
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    p
}

#[no_mangle]
pub unsafe extern "C" fn dpsh_free(p: *mut u8, len: usize) {
    drop(Vec::from_raw_parts(p, 0, len));
}

/// Restituisce un buffer da liberare con `dpsh_free(p, 5 + lunghezza)`.
#[no_mangle]
pub unsafe extern "C" fn dpsh_elabora(p: *const u8, len: usize) -> *mut u8 {
    let r = std::str::from_utf8(slice::from_raw_parts(p, len)).map_err(|e| e.to_string()).and_then(dpsh_core::json_api::elabora_json);
    let (stato, testo) = match r { Ok(t) => (0u8, t), Err(e) => (1u8, e) };
    let mut out = Vec::with_capacity(5 + testo.len());
    out.push(stato);
    out.extend_from_slice(&(testo.len() as u32).to_le_bytes());
    out.extend_from_slice(testo.as_bytes());
    let mut out = out.into_boxed_slice().into_vec();
    out.shrink_to_fit();
    let p = out.as_mut_ptr();
    std::mem::forget(out);
    p
}
