//! FRONTERA CONFIABLE. Nada de este archivo está probado con Verus.
//! Cada función cumple (se asume) un contrato del trait `AuthBackend` o de las
//! tarjetas de confianza, y se comprueba con `tests/confianza.rs`.

use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use nucleo::login::{AuthBackend, Claims, FilaUsuario, Rol};
use rusqlite::{Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

/// Costo de bcrypt de la aplicación.
pub const COSTO_BCRYPT: u32 = 10;

/// bcrypt solo usa los primeros 72 bytes de una contraseña.
const MAX_BYTES_CLAVE: usize = 72;

#[derive(Debug)]
pub enum Fallo {
    BaseDeDatos(String),
    HashIlegible,
    Firma,
}

pub struct BackendSqlite<'a> {
    pub conexion: &'a Connection,
    pub secreto: &'a [u8],
}

pub fn rol_a_texto(rol: Rol) -> &'static str {
    match rol {
        Rol::Admin => "admin",
        Rol::Estudiante => "estudiante",
    }
}

/// Cualquier texto distinto de "admin" se trata como el rol sin privilegios.
pub fn rol_de_texto(texto: &str) -> Rol {
    if texto == "admin" {
        Rol::Admin
    } else {
        Rol::Estudiante
    }
}

pub fn ahora() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(u64::MAX)
}

impl AuthBackend for BackendSqlite<'_> {
    type Fallo = Fallo;

    fn buscar_usuario(&self, nombre: &str) -> Result<Option<FilaUsuario>, Fallo> {
        self.conexion
            .query_row(
                "SELECT id, rol, hash_clave FROM usuarios WHERE nombre = ?1",
                [nombre],
                |f| Ok((f.get::<_, i64>(0)?, f.get::<_, String>(1)?, f.get::<_, String>(2)?)),
            )
            .optional()
            .map_err(|e| Fallo::BaseDeDatos(e.to_string()))?
            .map(|(id, rol, hash_clave)| {
                let id = u64::try_from(id).map_err(|_| Fallo::BaseDeDatos("id negativo".into()))?;
                Ok(FilaUsuario { id, rol: rol_de_texto(&rol), hash_clave })
            })
            .transpose()
    }

    fn comprobar_clave(&self, clave: &str, hash: &str) -> Result<bool, Fallo> {
        comprobar_bcrypt(clave, hash)
    }

    fn simular_comprobacion(&self, clave: &str) {
        static SENUELO: OnceLock<String> = OnceLock::new();
        let hash = SENUELO.get_or_init(|| bcrypt::hash("senuelo", COSTO_BCRYPT).unwrap_or_default());
        let _ = std::hint::black_box(comprobar_bcrypt(clave, hash));
    }

    fn firmar_token(&self, claims: &Claims) -> Result<String, Fallo> {
        firmar(claims, self.secreto)
    }
}

pub fn comprobar_bcrypt(clave: &str, hash: &str) -> Result<bool, Fallo> {
    let veredicto = bcrypt::verify(clave, hash).map_err(|_| Fallo::HashIlegible)?;
    // Sin este límite, cualquier sufijo tras el byte 72 sería aceptado.
    Ok(veredicto && clave.len() <= MAX_BYTES_CLAVE)
}

#[derive(Serialize, Deserialize)]
struct ClaimsJwt {
    sub: u64,
    rol: String,
    iat: u64,
    exp: u64,
}

pub fn firmar(claims: &Claims, secreto: &[u8]) -> Result<String, Fallo> {
    let jwt = ClaimsJwt {
        sub: claims.user_id,
        rol: rol_a_texto(claims.rol).to_string(),
        iat: claims.iat,
        exp: claims.exp,
    };
    encode(&Header::new(Algorithm::HS256), &jwt, &EncodingKey::from_secret(secreto)).map_err(|_| Fallo::Firma)
}

/// Devuelve las claims solo si el token es propio (HS256), íntegro y vigente.
pub fn verificar_token(token: &str, secreto: &[u8]) -> Option<Claims> {
    let mut validacion = Validation::new(Algorithm::HS256);
    validacion.leeway = 0;
    let datos = decode::<ClaimsJwt>(token, &DecodingKey::from_secret(secreto), &validacion).ok()?;
    let c = datos.claims;
    Some(Claims { user_id: c.sub, rol: rol_de_texto(&c.rol), iat: c.iat, exp: c.exp })
}
