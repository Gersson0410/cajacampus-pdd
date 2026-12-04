//! Manejadores HTTP (confiables): desempaquetan la petición, llaman al núcleo
//! verificado y traducen el resultado a HTTP.

use crate::confianza::{self, rol_a_texto, BackendSqlite};
use crate::datos::{self, ErrorDatos, Operacion};
use axum::extract::State;
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use nucleo::libro::ErrorOp;
use nucleo::login::{flujo_login, Claims, ErrorLogin, Rol};
use serde::Deserialize;
use serde_json::json;
use std::path::PathBuf;
use std::sync::Arc;

pub struct Estado {
    pub ruta_bd: PathBuf,
    pub secreto: Vec<u8>,
}

type Compartido = Arc<Estado>;

pub fn rutas(estado: Compartido) -> Router {
    Router::new()
        .route("/", get(|| async { estatico("text/html; charset=utf-8", include_str!("web/index.html")) }))
        .route("/app.js", get(|| async { estatico("text/javascript; charset=utf-8", include_str!("web/app.js")) }))
        .route("/estilo.css", get(|| async { estatico("text/css; charset=utf-8", include_str!("web/estilo.css")) }))
        .route("/api/login", post(login))
        .route("/api/yo", get(yo))
        .route("/api/destinatarios", get(destinatarios))
        .route("/api/cuentas", get(cuentas))
        .route("/api/transferencias", post(transferir))
        .route("/api/recargas", post(recargar))
        .with_state(estado)
}

fn estatico(tipo: &'static str, cuerpo: &'static str) -> Response {
    ([(header::CONTENT_TYPE, tipo)], cuerpo).into_response()
}

fn error(estado: StatusCode, codigo: &str, mensaje: &str) -> Response {
    (estado, Json(json!({ "codigo": codigo, "mensaje": mensaje }))).into_response()
}

fn error_interno() -> Response {
    error(StatusCode::INTERNAL_SERVER_ERROR, "Sistema", "Error interno del sistema")
}

fn error_de_datos(e: ErrorDatos) -> Response {
    eprintln!("error de datos: {e:?}");
    error_interno()
}

fn error_de_operacion(e: ErrorOp) -> Response {
    use StatusCode as S;
    let (estado, codigo, mensaje) = match e {
        ErrorOp::SesionVencida => (S::UNAUTHORIZED, "SesionVencida", "La sesión venció"),
        ErrorOp::Prohibido => (S::FORBIDDEN, "Prohibido", "Solo un administrador puede recargar"),
        ErrorOp::MontoInvalido => (S::BAD_REQUEST, "MontoInvalido", "El monto debe ser mayor que cero"),
        ErrorOp::MismaCuenta => (S::BAD_REQUEST, "MismaCuenta", "No puedes transferirte a ti mismo"),
        ErrorOp::CuentaInexistente => (S::NOT_FOUND, "CuentaInexistente", "La cuenta no existe"),
        ErrorOp::SaldoInsuficiente => (S::CONFLICT, "SaldoInsuficiente", "Saldo insuficiente"),
        ErrorOp::TopeExcedido => (S::CONFLICT, "TopeExcedido", "Se superaría el saldo máximo"),
    };
    error(estado, codigo, mensaje)
}

/// Ejecuta trabajo bloqueante (SQLite, bcrypt) fuera del hilo asíncrono.
async fn bloqueante(f: impl FnOnce() -> Response + Send + 'static) -> Response {
    tokio::task::spawn_blocking(f).await.unwrap_or_else(|_| error_interno())
}

#[allow(clippy::result_large_err)]
fn sesion(cabeceras: &HeaderMap, secreto: &[u8]) -> Result<Claims, Response> {
    cabeceras
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .and_then(|t| confianza::verificar_token(t, secreto))
        .ok_or_else(|| error(StatusCode::UNAUTHORIZED, "NoAutorizado", "Sesión inválida o vencida"))
}

#[derive(Deserialize)]
pub struct PeticionLogin {
    #[serde(default)]
    usuario: String,
    #[serde(default)]
    clave: String,
}

async fn login(State(e): State<Compartido>, Json(p): Json<PeticionLogin>) -> Response {
    bloqueante(move || {
        let conexion = match datos::abrir(&e.ruta_bd) {
            Ok(c) => c,
            Err(err) => return error_de_datos(err),
        };
        let backend = BackendSqlite { conexion: &conexion, secreto: &e.secreto };
        // Toda la decisión la toma la función verificada.
        match flujo_login(&backend, &p.usuario, &p.clave, confianza::ahora()) {
            Ok(s) => Json(json!({
                "token": s.token,
                "usuario_id": s.claims.user_id,
                "rol": rol_a_texto(s.claims.rol),
                "expira": s.claims.exp,
            }))
            .into_response(),
            Err(ErrorLogin::CamposVacios) => error(StatusCode::BAD_REQUEST, "CamposVacios", "Escribe usuario y clave"),
            Err(ErrorLogin::NoAutorizado) => error(StatusCode::UNAUTHORIZED, "NoAutorizado", "Usuario o clave incorrectos"),
            Err(ErrorLogin::Sistema(fallo)) => {
                eprintln!("fallo del backend: {fallo:?}");
                error_interno()
            }
            Err(ErrorLogin::RelojFueraDeRango) => error_interno(),
        }
    })
    .await
}

async fn yo(State(e): State<Compartido>, h: HeaderMap) -> Response {
    let claims = match sesion(&h, &e.secreto) {
        Ok(c) => c,
        Err(r) => return r,
    };
    bloqueante(move || {
        let consulta = || -> Result<Response, ErrorDatos> {
            let c = datos::abrir(&e.ruta_bd)?;
            let Some(u) = datos::listar_usuarios(&c)?.into_iter().find(|u| u.id == claims.user_id) else {
                return Ok(error(StatusCode::NOT_FOUND, "CuentaInexistente", "La cuenta no existe"));
            };
            let movimientos = datos::movimientos_de(&c, u.id)?;
            Ok(Json(json!({ "usuario": u, "movimientos": movimientos })).into_response())
        };
        consulta().unwrap_or_else(error_de_datos)
    })
    .await
}

async fn destinatarios(State(e): State<Compartido>, h: HeaderMap) -> Response {
    if let Err(r) = sesion(&h, &e.secreto) {
        return r;
    }
    bloqueante(move || match datos::abrir(&e.ruta_bd).and_then(|c| datos::listar_usuarios(&c)) {
        Ok(us) => Json(us.iter().map(|u| json!({ "id": u.id, "nombre": u.nombre_visible })).collect::<Vec<_>>())
            .into_response(),
        Err(err) => error_de_datos(err),
    })
    .await
}

async fn cuentas(State(e): State<Compartido>, h: HeaderMap) -> Response {
    let claims = match sesion(&h, &e.secreto) {
        Ok(c) => c,
        Err(r) => return r,
    };
    if !matches!(claims.rol, Rol::Admin) {
        return error(StatusCode::FORBIDDEN, "Prohibido", "Solo para administradores");
    }
    bloqueante(move || match datos::abrir(&e.ruta_bd).and_then(|c| datos::listar_usuarios(&c)) {
        Ok(us) => {
            let total: u64 = us.iter().map(|u| u.saldo).sum();
            Json(json!({ "cuentas": us, "total": total })).into_response()
        }
        Err(err) => error_de_datos(err),
    })
    .await
}

/// No existe un campo de origen: sale siempre del token (decisión D2).
#[derive(Deserialize)]
pub struct PeticionMonto {
    destino_id: u64,
    monto_centimos: u64,
}

async fn transferir(State(e): State<Compartido>, h: HeaderMap, Json(p): Json<PeticionMonto>) -> Response {
    ejecutar(e, h, p, Operacion::Transferencia).await
}

async fn recargar(State(e): State<Compartido>, h: HeaderMap, Json(p): Json<PeticionMonto>) -> Response {
    ejecutar(e, h, p, Operacion::Recarga).await
}

async fn ejecutar(e: Compartido, h: HeaderMap, p: PeticionMonto, operacion: Operacion) -> Response {
    let claims = match sesion(&h, &e.secreto) {
        Ok(c) => c,
        Err(r) => return r,
    };
    bloqueante(move || {
        let mut c = match datos::abrir(&e.ruta_bd) {
            Ok(c) => c,
            Err(err) => return error_de_datos(err),
        };
        match datos::operar(&mut c, operacion, &claims, p.destino_id, p.monto_centimos, confianza::ahora()) {
            Ok(Ok(())) => Json(json!({ "ok": true })).into_response(),
            Ok(Err(rechazo)) => error_de_operacion(rechazo),
            Err(err) => error_de_datos(err),
        }
    })
    .await
}
