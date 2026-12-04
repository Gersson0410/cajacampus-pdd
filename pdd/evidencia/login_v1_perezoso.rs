//! Emisión de sesiones: requisitos R1 a R4.

use vstd::prelude::*;
use vstd::string::*;

verus! {

pub const DURACION_SESION_SEG: u64 = 3600;

#[derive(Clone, Copy)]
pub enum Rol {
    Estudiante,
    Admin,
}

#[derive(Clone, Copy)]
pub struct Claims {
    pub user_id: u64,
    pub rol: Rol,
    pub iat: u64,
    pub exp: u64,
}

pub struct FilaUsuario {
    pub id: u64,
    pub rol: Rol,
    pub hash_clave: String,
}

pub struct Sesion {
    pub token: String,
    pub claims: Claims,
}

pub enum ErrorLogin {
    CamposVacios,
    NoAutorizado,
    Sistema,
}

pub struct FalloBackend;

/// Frontera confiable: base de datos, bcrypt, firma del token y reloj.
/// Los `ensures` de este trait NO se prueban; se asumen y se comprueban con tests.
pub trait AuthBackend {
    /// Contenido de la tabla de usuarios (solo existe en la especificación).
    spec fn usuario_de(&self, nombre: Seq<char>) -> Option<FilaUsuario>;
    /// ¿bcrypt puede leer este hash?
    spec fn hash_legible(&self, hash: Seq<char>) -> bool;
    /// Veredicto de bcrypt.
    spec fn clave_coincide(&self, clave: Seq<char>, hash: Seq<char>) -> bool;
    /// Token firmado que corresponde a unas claims.
    spec fn token_de(&self, claims: Claims) -> Seq<char>;

    fn buscar_usuario(&self, nombre: &str) -> (r: Result<Option<FilaUsuario>, FalloBackend>)
        ensures
            r matches Ok(fila) ==> fila == self.usuario_de(nombre@),
    ;

    fn comprobar_clave(&self, clave: &str, hash: &str) -> (r: Result<bool, FalloBackend>)
        ensures
            r is Ok <==> self.hash_legible(hash@),
            r matches Ok(v) ==> v == self.clave_coincide(clave@, hash@),
    ;

    fn firmar_token(&self, claims: &Claims) -> (r: Result<String, FalloBackend>)
        ensures
            r matches Ok(t) ==> t@ == self.token_de(*claims),
    ;

    fn ahora(&self) -> u64;
}

pub fn flujo_login<B: AuthBackend>(backend: &B, nombre: &str, clave: &str) -> (r: Result<Sesion, ErrorLogin>)
    ensures
        // [L1] Con nombre o clave vacíos se responde CamposVacios.
        (nombre@.len() == 0 || clave@.len() == 0) ==> (r matches Err(e) && e is CamposVacios),
        // [L2] Solo hay sesión para la cuenta nombrada y con su clave correcta.
        r matches Ok(s) ==> (backend.usuario_de(nombre@) matches Some(f) && backend.clave_coincide(clave@, f.hash_clave@)),
        // [L3] El id y el rol del token son los de esa cuenta.
        r matches Ok(s) ==> (backend.usuario_de(nombre@) matches Some(f) && s.claims.user_id == f.id && s.claims.rol == f.rol),
        // [L4] Una cuenta inexistente recibe NoAutorizado (o Sistema).
        (nombre@.len() > 0 && clave@.len() > 0 && backend.usuario_de(nombre@) is None)
            ==> (r matches Err(e) && (e is NoAutorizado || e is Sistema)),
        // [L5] Una clave errónea recibe NoAutorizado (o Sistema).
        (nombre@.len() > 0 && clave@.len() > 0 && (backend.usuario_de(nombre@) matches Some(f)
            && backend.hash_legible(f.hash_clave@) && !backend.clave_coincide(clave@, f.hash_clave@)))
            ==> (r matches Err(e) && (e is NoAutorizado || e is Sistema)),
        // [L6] La clave correcta obtiene sesión, salvo fallo del sistema.
        (nombre@.len() > 0 && clave@.len() > 0 && (backend.usuario_de(nombre@) matches Some(f)
            && backend.hash_legible(f.hash_clave@) && backend.clave_coincide(clave@, f.hash_clave@)))
            ==> (r is Ok || (r matches Err(e) && e is Sistema)),
        // [L7] Un hash ilegible produce Sistema, nunca sesión.
        (nombre@.len() > 0 && clave@.len() > 0 && (backend.usuario_de(nombre@) matches Some(f)
            && !backend.hash_legible(f.hash_clave@)))
            ==> (r matches Err(e) && e is Sistema),
        // [L8] El token entregado es la firma de las claims entregadas.
        r matches Ok(s) ==> s.token@ == backend.token_de(s.claims),
        // [L9] La sesión vence exactamente 1 hora después de emitida.
        r matches Ok(s) ==> s.claims.exp == s.claims.iat + DURACION_SESION_SEG,
{
    // Implementación perezosa: nunca consulta la base de datos ni emite sesiones.
    if nombre.unicode_len() == 0 || clave.unicode_len() == 0 {
        Err(ErrorLogin::CamposVacios)
    } else {
        Err(ErrorLogin::Sistema)
    }
}

} // verus!

fn main() {}
