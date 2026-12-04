//! Emisión de sesiones: requisitos R1 a R4.

use vstd::prelude::*;
#[allow(unused_imports)]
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

/// `F` es el tipo de fallo del backend. El código verificado no puede fabricar un
/// valor `F`: solo puede obtenerlo de una llamada al backend que falló (decisión D9).
pub enum ErrorLogin<F> {
    CamposVacios,
    NoAutorizado,
    Sistema(F),
    RelojFueraDeRango,
}

/// Frontera confiable: base de datos, bcrypt y firma del token.
/// Los `ensures` de este trait NO se prueban; se asumen y se comprueban con tests.
pub trait AuthBackend {
    type Fallo;

    /// Contenido de la tabla de usuarios (solo existe en la especificación).
    spec fn usuario_de(&self, nombre: Seq<char>) -> Option<FilaUsuario>;
    /// ¿bcrypt puede leer este hash?
    spec fn hash_legible(&self, hash: Seq<char>) -> bool;
    /// Veredicto de bcrypt.
    spec fn clave_coincide(&self, clave: Seq<char>, hash: Seq<char>) -> bool;
    /// Token firmado que corresponde a unas claims.
    spec fn token_de(&self, claims: Claims) -> Seq<char>;

    fn buscar_usuario(&self, nombre: &str) -> (r: Result<Option<FilaUsuario>, Self::Fallo>)
        ensures
            r matches Ok(fila) ==> fila == self.usuario_de(nombre@),
    ;

    fn comprobar_clave(&self, clave: &str, hash: &str) -> (r: Result<bool, Self::Fallo>)
        ensures
            r is Ok <==> self.hash_legible(hash@),
            r matches Ok(v) ==> v == self.clave_coincide(clave@, hash@),
    ;

    /// Gasta el mismo tiempo que una comprobación real (brecha G3). No tiene
    /// contrato: el tiempo de respuesta está fuera de lo que Verus puede probar.
    fn simular_comprobacion(&self, clave: &str);

    fn firmar_token(&self, claims: &Claims) -> (r: Result<String, Self::Fallo>)
        ensures
            r matches Ok(t) ==> t@ == self.token_de(*claims),
    ;
}

pub fn flujo_login<B: AuthBackend>(backend: &B, nombre: &str, clave: &str, ahora: u64) -> (r: Result<Sesion, ErrorLogin<B::Fallo>>)
    ensures
        // [L1] Con nombre o clave vacíos se responde CamposVacios.
        (nombre@.len() == 0 || clave@.len() == 0) ==> (r matches Err(e) && e is CamposVacios),
        // [L2] Solo hay sesión para la cuenta nombrada y con su clave correcta.
        r matches Ok(s) ==> (backend.usuario_de(nombre@) matches Some(f) && backend.clave_coincide(clave@, f.hash_clave@)),
        // [L3] El id y el rol del token son los de esa cuenta.
        r matches Ok(s) ==> (backend.usuario_de(nombre@) matches Some(f) && s.claims.user_id == f.id && s.claims.rol == f.rol),
        // [L4] Una cuenta inexistente recibe NoAutorizado (o un fallo real del backend).
        (nombre@.len() > 0 && clave@.len() > 0 && backend.usuario_de(nombre@) is None)
            ==> (r matches Err(e) && (e is NoAutorizado || e is Sistema)),
        // [L5] Una clave errónea recibe NoAutorizado (o un fallo real del backend).
        (nombre@.len() > 0 && clave@.len() > 0 && (backend.usuario_de(nombre@) matches Some(f)
            && backend.hash_legible(f.hash_clave@) && !backend.clave_coincide(clave@, f.hash_clave@)))
            ==> (r matches Err(e) && (e is NoAutorizado || e is Sistema)),
        // [L6] La clave correcta obtiene sesión, salvo fallo real del backend o reloj fuera de rango.
        (nombre@.len() > 0 && clave@.len() > 0 && (backend.usuario_de(nombre@) matches Some(f)
            && backend.hash_legible(f.hash_clave@) && backend.clave_coincide(clave@, f.hash_clave@)))
            ==> (r is Ok || (r matches Err(e) && (e is Sistema || e is RelojFueraDeRango))),
        // [L7] Un hash ilegible produce fallo de sistema, nunca sesión.
        (nombre@.len() > 0 && clave@.len() > 0 && (backend.usuario_de(nombre@) matches Some(f)
            && !backend.hash_legible(f.hash_clave@)))
            ==> (r matches Err(e) && e is Sistema),
        // [L8] El token entregado es la firma de las claims entregadas.
        r matches Ok(s) ==> s.token@ == backend.token_de(s.claims),
        // [L9] La sesión se emite ahora y vence exactamente 1 hora después.
        r matches Ok(s) ==> s.claims.iat == ahora && s.claims.exp == ahora + DURACION_SESION_SEG,
        // [L10] RelojFueraDeRango solo si la expiración no cabe en un u64.
        (r matches Err(e) && e is RelojFueraDeRango) ==> ahora + DURACION_SESION_SEG > u64::MAX,
{
    if nombre.unicode_len() == 0 || clave.unicode_len() == 0 {
        return Err(ErrorLogin::CamposVacios);
    }
    let fila = match backend.buscar_usuario(nombre) {
        Ok(Some(f)) => f,
        Ok(None) => {
            backend.simular_comprobacion(clave);
            return Err(ErrorLogin::NoAutorizado);
        },
        Err(fallo) => return Err(ErrorLogin::Sistema(fallo)),
    };
    match backend.comprobar_clave(clave, fila.hash_clave.as_str()) {
        Ok(true) => {},
        Ok(false) => return Err(ErrorLogin::NoAutorizado),
        Err(fallo) => return Err(ErrorLogin::Sistema(fallo)),
    }
    let exp = match ahora.checked_add(DURACION_SESION_SEG) {
        Some(e) => e,
        None => return Err(ErrorLogin::RelojFueraDeRango),
    };
    let claims = Claims { user_id: fila.id, rol: fila.rol, iat: ahora, exp };
    match backend.firmar_token(&claims) {
        Ok(token) => Ok(Sesion { token, claims }),
        Err(fallo) => Err(ErrorLogin::Sistema(fallo)),
    }
}

} // verus!
