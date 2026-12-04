//! Verificación EMPÍRICA de extremo a extremo sobre la API (E4 y E5).

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use servidor::{api, datos};
use std::sync::Arc;
use tower::ServiceExt;

fn app() -> (tempfile::TempDir, Router) {
    let dir = tempfile::tempdir().unwrap();
    let ruta = dir.path().join("t.db");
    datos::inicializar(&ruta, 4).unwrap();
    let estado = Arc::new(api::Estado { ruta_bd: ruta, secreto: b"secreto-solo-para-pruebas-0123456789".to_vec() });
    (dir, api::rutas(estado))
}

async fn pedir(app: &Router, metodo: &str, ruta: &str, token: Option<&str>, cuerpo: Option<Value>) -> (StatusCode, Value) {
    let mut r = Request::builder().method(metodo).uri(ruta).header("content-type", "application/json");
    if let Some(t) = token {
        r = r.header("authorization", format!("Bearer {t}"));
    }
    let cuerpo = cuerpo.map(|c| Body::from(c.to_string())).unwrap_or_else(Body::empty);
    let resp = app.clone().oneshot(r.body(cuerpo).unwrap()).await.unwrap();
    let estado = resp.status();
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    (estado, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

async fn entrar(app: &Router, usuario: &str) -> String {
    let clave = datos::USUARIOS_DEMO.iter().find(|u| u.1 == usuario).unwrap().4;
    let (s, v) = pedir(app, "POST", "/api/login", None, Some(json!({"usuario": usuario, "clave": clave}))).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    v["token"].as_str().unwrap().to_string()
}

async fn estado_cuentas(app: &Router) -> (u64, Vec<u64>) {
    let t = entrar(app, "tesoreria").await;
    let (_, v) = pedir(app, "GET", "/api/cuentas", Some(&t), None).await;
    let saldos = v["cuentas"].as_array().unwrap().iter().map(|c| c["saldo"].as_u64().unwrap()).collect();
    (v["total"].as_u64().unwrap(), saldos)
}

#[tokio::test]
async fn login_codigos_http() {
    let (_d, app) = app();
    for (cuerpo, esperado) in [
        (json!({"usuario": "", "clave": ""}), StatusCode::BAD_REQUEST),
        (json!({"usuario": "nadie", "clave": "x"}), StatusCode::UNAUTHORIZED),
        (json!({"usuario": "ana", "clave": "mala"}), StatusCode::UNAUTHORIZED),
    ] {
        let (s, v) = pedir(&app, "POST", "/api/login", None, Some(cuerpo)).await;
        assert_eq!(s, esperado);
        assert!(v.get("token").is_none());
    }
    entrar(&app, "ana").await;
}

#[tokio::test]
async fn transferencia_valida_mueve_el_saldo_y_conserva_el_total() {
    let (_d, app) = app();
    let ana = entrar(&app, "ana").await;
    let (s, _) = pedir(&app, "POST", "/api/transferencias", Some(&ana), Some(json!({"destino_id": 2, "monto_centimos": 2500}))).await;
    assert_eq!(s, StatusCode::OK);
    let (total, saldos) = estado_cuentas(&app).await;
    assert_eq!(total, 20_000);
    assert_eq!(saldos, vec![12_500, 7_500, 0, 0]);
}

#[tokio::test]
async fn el_cliente_no_puede_imponer_la_cuenta_de_origen() {
    let (_d, app) = app();
    let rosa = entrar(&app, "rosa").await; // saldo 0
    let cuerpo = json!({"origen_id": 1, "user_id": 1, "destino_id": 3, "monto_centimos": 1000});
    let (s, v) = pedir(&app, "POST", "/api/transferencias", Some(&rosa), Some(cuerpo)).await;
    assert_eq!((s, v["codigo"].as_str()), (StatusCode::BAD_REQUEST, Some("MismaCuenta")));
    assert_eq!(estado_cuentas(&app).await.1, vec![15_000, 5_000, 0, 0]);
}

#[tokio::test]
async fn rechazos_no_cambian_saldos() {
    let (_d, app) = app();
    let ana = entrar(&app, "ana").await;
    for (destino, monto, esperado) in [
        (1, 100, StatusCode::BAD_REQUEST),
        (2, 0, StatusCode::BAD_REQUEST),
        (99, 100, StatusCode::NOT_FOUND),
        (2, 999_999, StatusCode::CONFLICT),
    ] {
        let (s, _) = pedir(&app, "POST", "/api/transferencias", Some(&ana), Some(json!({"destino_id": destino, "monto_centimos": monto}))).await;
        assert_eq!(s, esperado, "destino {destino} monto {monto}");
    }
    let (s, _) = pedir(&app, "POST", "/api/recargas", Some(&ana), Some(json!({"destino_id": 1, "monto_centimos": 100}))).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let (s, _) = pedir(&app, "POST", "/api/transferencias", None, Some(json!({"destino_id": 2, "monto_centimos": 1}))).await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    assert_eq!(estado_cuentas(&app).await.1, vec![15_000, 5_000, 0, 0]);
}

#[tokio::test]
async fn recarga_de_administrador_sube_el_total_exactamente() {
    let (_d, app) = app();
    let t = entrar(&app, "tesoreria").await;
    let (s, _) = pedir(&app, "POST", "/api/recargas", Some(&t), Some(json!({"destino_id": 3, "monto_centimos": 4200}))).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(estado_cuentas(&app).await, (24_200, vec![15_000, 5_000, 4_200, 0]));
}

#[tokio::test]
async fn un_estudiante_no_lista_las_cuentas() {
    let (_d, app) = app();
    let ana = entrar(&app, "ana").await;
    let (s, _) = pedir(&app, "GET", "/api/cuentas", Some(&ana), None).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
}

/// E4: 200 transferencias simultáneas, cada una con su propia conexión a SQLite.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn transferencias_concurrentes_conservan_el_total() {
    let (_d, app) = app();
    let ana = entrar(&app, "ana").await;
    let luis = entrar(&app, "luis").await;
    let mut tareas = Vec::new();
    for i in 0..200 {
        let app = app.clone();
        let (token, destino) = if i % 2 == 0 { (ana.clone(), 2) } else { (luis.clone(), 1) };
        tareas.push(tokio::spawn(async move {
            pedir(&app, "POST", "/api/transferencias", Some(&token), Some(json!({"destino_id": destino, "monto_centimos": 700}))).await.0
        }));
    }
    let mut aceptadas = 0;
    for t in tareas {
        let s = t.await.unwrap();
        assert!(s == StatusCode::OK || s == StatusCode::CONFLICT, "estado inesperado {s}");
        if s == StatusCode::OK {
            aceptadas += 1;
        }
    }
    assert!(aceptadas > 0);
    assert_eq!(estado_cuentas(&app).await.0, 20_000);
}
