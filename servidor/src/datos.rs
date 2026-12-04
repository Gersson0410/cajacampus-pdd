//! Capa SQLite (confiable): esquema, datos de demostración y operaciones del libro.

use crate::confianza::{rol_a_texto, rol_de_texto};
use nucleo::libro::{Cuenta, ErrorOp, Libro};
use nucleo::login::{Claims, Rol};
use rusqlite::{params, Connection, TransactionBehavior};
use serde::Serialize;
use std::path::Path;
use std::time::Duration;

#[derive(Debug)]
pub enum ErrorDatos {
    Sql(rusqlite::Error),
    /// La base de datos no cumple el invariante del libro (R11).
    LibroInconsistente,
}

impl From<rusqlite::Error> for ErrorDatos {
    fn from(e: rusqlite::Error) -> Self {
        ErrorDatos::Sql(e)
    }
}

pub enum Operacion {
    Transferencia,
    Recarga,
}

#[derive(Serialize)]
pub struct Usuario {
    pub id: u64,
    pub nombre: String,
    pub nombre_visible: String,
    pub rol: &'static str,
    pub saldo: u64,
}

#[derive(Serialize)]
pub struct Movimiento {
    pub tipo: String,
    pub origen: Option<String>,
    pub destino: String,
    pub monto: u64,
    pub creado: u64,
}

/// Usuarios ficticios de demostración. Las claves son valores de prueba.
pub const USUARIOS_DEMO: [(u64, &str, &str, Rol, &str, u64); 4] = [
    (1, "ana", "Ana Quispe", Rol::Estudiante, "ana-demo-2026", 15_000),
    (2, "luis", "Luis Mamani", Rol::Estudiante, "luis-demo-2026", 5_000),
    (3, "rosa", "Rosa Flores", Rol::Estudiante, "rosa-demo-2026", 0),
    (4, "tesoreria", "Tesorería", Rol::Admin, "tesoreria-demo-2026", 0),
];

pub fn abrir(ruta: &Path) -> Result<Connection, ErrorDatos> {
    let c = Connection::open(ruta)?;
    c.busy_timeout(Duration::from_secs(30))?;
    Ok(c)
}

pub fn inicializar(ruta: &Path, costo_bcrypt: u32) -> Result<(), ErrorDatos> {
    let c = abrir(ruta)?;
    c.execute_batch(
        "CREATE TABLE IF NOT EXISTS usuarios (
            id INTEGER PRIMARY KEY,
            nombre TEXT NOT NULL UNIQUE,
            nombre_visible TEXT NOT NULL,
            rol TEXT NOT NULL CHECK (rol IN ('admin','estudiante')),
            hash_clave TEXT NOT NULL,
            saldo INTEGER NOT NULL
         );
         CREATE TABLE IF NOT EXISTS movimientos (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            tipo TEXT NOT NULL,
            origen_id INTEGER,
            destino_id INTEGER NOT NULL,
            monto INTEGER NOT NULL,
            creado INTEGER NOT NULL
         );",
    )?;
    let hay: i64 = c.query_row("SELECT COUNT(*) FROM usuarios", [], |f| f.get(0))?;
    if hay == 0 {
        for (id, nombre, visible, rol, clave, saldo) in USUARIOS_DEMO {
            let hash = bcrypt::hash(clave, costo_bcrypt).map_err(|_| ErrorDatos::LibroInconsistente)?;
            c.execute(
                "INSERT INTO usuarios VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![id as i64, nombre, visible, rol_a_texto(rol), hash, saldo as i64],
            )?;
        }
    }
    Ok(())
}

pub fn listar_usuarios(c: &Connection) -> Result<Vec<Usuario>, ErrorDatos> {
    let mut q = c.prepare("SELECT id, nombre, nombre_visible, rol, saldo FROM usuarios ORDER BY id")?;
    let filas = q.query_map([], |f| {
        Ok((f.get::<_, i64>(0)?, f.get(1)?, f.get(2)?, f.get::<_, String>(3)?, f.get::<_, i64>(4)?))
    })?;
    let mut salida = Vec::new();
    for fila in filas {
        let (id, nombre, nombre_visible, rol, saldo) = fila?;
        salida.push(Usuario {
            id: u64::try_from(id).map_err(|_| ErrorDatos::LibroInconsistente)?,
            nombre,
            nombre_visible,
            rol: rol_a_texto(rol_de_texto(&rol)),
            saldo: u64::try_from(saldo).map_err(|_| ErrorDatos::LibroInconsistente)?,
        });
    }
    Ok(salida)
}

pub fn movimientos_de(c: &Connection, usuario: u64) -> Result<Vec<Movimiento>, ErrorDatos> {
    let mut q = c.prepare(
        "SELECT m.tipo, o.nombre_visible, d.nombre_visible, m.monto, m.creado
         FROM movimientos m
         LEFT JOIN usuarios o ON o.id = m.origen_id
         JOIN usuarios d ON d.id = m.destino_id
         WHERE m.origen_id = ?1 OR m.destino_id = ?1
         ORDER BY m.id DESC LIMIT 10",
    )?;
    let filas = q.query_map([usuario as i64], |f| {
        Ok(Movimiento {
            tipo: f.get(0)?,
            origen: f.get(1)?,
            destino: f.get(2)?,
            monto: f.get::<_, i64>(3)? as u64,
            creado: f.get::<_, i64>(4)? as u64,
        })
    })?;
    Ok(filas.collect::<Result<_, _>>()?)
}

/// Ejecuta una operación del libro verificado dentro de una transacción exclusiva
/// de escritura: cargar todo el libro, aplicar la función probada, guardar todo.
pub fn operar(
    c: &mut Connection,
    operacion: Operacion,
    actor: &Claims,
    destino: u64,
    monto: u64,
    ahora: u64,
) -> Result<Result<(), ErrorOp>, ErrorDatos> {
    let tx = c.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let cuentas: Vec<Cuenta> = listar_usuarios(&tx)?
        .into_iter()
        .map(|u| Cuenta { id: u.id, saldo: u.saldo })
        .collect();
    let mut libro = Libro::nuevo(cuentas).ok_or(ErrorDatos::LibroInconsistente)?;
    let resultado = match operacion {
        Operacion::Transferencia => libro.transferir(actor, destino, monto, ahora),
        Operacion::Recarga => libro.recargar(actor, destino, monto, ahora),
    };
    if let Err(e) = resultado {
        return Ok(Err(e)); // al soltar `tx` sin commit se revierte
    }
    for cuenta in libro.cuentas() {
        tx.execute(
            "UPDATE usuarios SET saldo = ?1 WHERE id = ?2",
            params![cuenta.saldo as i64, cuenta.id as i64],
        )?;
    }
    let (tipo, origen) = match operacion {
        Operacion::Transferencia => ("transferencia", Some(actor.user_id as i64)),
        Operacion::Recarga => ("recarga", None),
    };
    tx.execute(
        "INSERT INTO movimientos (tipo, origen_id, destino_id, monto, creado) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![tipo, origen, destino as i64, monto as i64, ahora as i64],
    )?;
    tx.commit()?;
    Ok(Ok(()))
}
