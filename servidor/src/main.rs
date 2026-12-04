use servidor::{api, datos};
use std::{env, path::PathBuf, sync::Arc};

#[tokio::main]
async fn main() {
    let ruta_bd = PathBuf::from(env::var("CAJA_BD").unwrap_or_else(|_| "cajacampus.db".into()));
    let puerto = env::var("CAJA_PUERTO").unwrap_or_else(|_| "8080".into());
    // Sin secreto configurado se genera uno aleatorio: las sesiones no sobreviven al reinicio.
    let secreto = env::var("CAJA_JWT_SECRETO")
        .map(String::into_bytes)
        .unwrap_or_else(|_| rand::random::<[u8; 32]>().to_vec());

    datos::inicializar(&ruta_bd, servidor::confianza::COSTO_BCRYPT).expect("no se pudo preparar la base de datos");
    let estado = Arc::new(api::Estado { ruta_bd, secreto });
    let direccion = format!("127.0.0.1:{puerto}");
    let escucha = tokio::net::TcpListener::bind(&direccion).await.expect("puerto ocupado");
    println!("CajaCampus escuchando en http://{direccion}");
    axum::serve(escucha, api::rutas(estado)).await.expect("el servidor se detuvo");
}
