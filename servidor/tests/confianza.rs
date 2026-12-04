//! Verificación EMPÍRICA de la frontera confiable (tarjetas de confianza, E1–E3).

use nucleo::login::{AuthBackend, Claims, Rol};
use servidor::confianza::{self, comprobar_bcrypt, BackendSqlite, Fallo};
use servidor::datos;

const SECRETO: &[u8] = b"secreto-solo-para-pruebas-0123456789";

fn base() -> (tempfile::TempDir, rusqlite::Connection) {
    let dir = tempfile::tempdir().unwrap();
    let ruta = dir.path().join("t.db");
    datos::inicializar(&ruta, 4).unwrap();
    let c = datos::abrir(&ruta).unwrap();
    (dir, c)
}

fn claims(exp: u64) -> Claims {
    Claims { user_id: 1, rol: Rol::Estudiante, iat: confianza::ahora(), exp }
}

#[test]
fn find_user_devuelve_la_fila_sembrada() {
    let (_d, c) = base();
    let b = BackendSqlite { conexion: &c, secreto: SECRETO };
    let fila = b.buscar_usuario("tesoreria").unwrap().expect("debe existir");
    assert_eq!(fila.id, 4);
    assert!(matches!(fila.rol, Rol::Admin));
}

#[test]
fn find_user_inexistente_o_con_inyeccion_no_devuelve_fila() {
    let (_d, c) = base();
    let b = BackendSqlite { conexion: &c, secreto: SECRETO };
    assert!(b.buscar_usuario("nadie").unwrap().is_none());
    assert!(b.buscar_usuario("' OR '1'='1").unwrap().is_none());
    assert!(b.buscar_usuario("ANA").unwrap().is_none());
}

#[test]
fn bcrypt_acepta_la_clave_correcta_y_rechaza_otra() {
    let hash = bcrypt::hash("clave-correcta", 4).unwrap();
    assert!(comprobar_bcrypt("clave-correcta", &hash).unwrap());
    assert!(!comprobar_bcrypt("clave-incorrecta", &hash).unwrap());
}

#[test]
fn bcrypt_hash_corrupto_es_fallo_y_no_veredicto() {
    assert!(matches!(comprobar_bcrypt("x", "no-es-un-hash"), Err(Fallo::HashIlegible)));
}

/// Hallazgo de la revisión de brechas: bcrypt solo mira los primeros 72 bytes.
#[test]
fn bcrypt_no_acepta_claves_que_solo_coinciden_en_72_bytes() {
    let real = "a".repeat(72);
    let hash = bcrypt::hash(&real, 4).unwrap();
    let impostora = format!("{real}-cualquier-cosa");
    assert!(!comprobar_bcrypt(&impostora, &hash).unwrap());
}

#[test]
fn token_firmado_se_verifica_con_las_mismas_claims() {
    let c = claims(confianza::ahora() + 60);
    let t = confianza::firmar(&c, SECRETO).unwrap();
    let r = confianza::verificar_token(&t, SECRETO).expect("válido");
    assert_eq!((r.user_id, r.iat, r.exp), (c.user_id, c.iat, c.exp));
    assert!(matches!(r.rol, Rol::Estudiante));
}

#[test]
fn token_alterado_se_rechaza() {
    let t = confianza::firmar(&claims(confianza::ahora() + 60), SECRETO).unwrap();
    let admin = Claims { user_id: 1, rol: Rol::Admin, iat: 0, exp: confianza::ahora() + 60 };
    let falso = confianza::firmar(&admin, b"otra-clave").unwrap();
    // cuerpo de un token "admin" con la firma del token legítimo
    let partes: Vec<&str> = t.split('.').collect();
    let cuerpo_admin = falso.split('.').nth(1).unwrap();
    let mezclado = format!("{}.{}.{}", partes[0], cuerpo_admin, partes[2]);
    assert!(confianza::verificar_token(&mezclado, SECRETO).is_none());
}

#[test]
fn token_de_otra_clave_se_rechaza() {
    let t = confianza::firmar(&claims(confianza::ahora() + 60), b"otra-clave").unwrap();
    assert!(confianza::verificar_token(&t, SECRETO).is_none());
}

#[test]
fn token_vencido_se_rechaza() {
    let t = confianza::firmar(&claims(confianza::ahora() - 5), SECRETO).unwrap();
    assert!(confianza::verificar_token(&t, SECRETO).is_none());
}

#[test]
fn token_sin_firma_alg_none_se_rechaza() {
    // {"alg":"none","typ":"JWT"} . {"sub":4,"rol":"admin","iat":0,"exp":9999999999} . (vacío)
    let t = "eyJhbGciOiJub25lIiwidHlwIjoiSldUIn0.eyJzdWIiOjQsInJvbCI6ImFkbWluIiwiaWF0IjowLCJleHAiOjk5OTk5OTk5OTl9.";
    assert!(confianza::verificar_token(t, SECRETO).is_none());
}
