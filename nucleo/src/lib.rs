//! Núcleo verificado de CajaCampus.
//!
//! Todo lo que está en este crate se comprueba con Verus, salvo lo declarado en
//! el trait `AuthBackend`, que es la frontera confiable (ver `pdd/03-tarjetas-de-confianza.md`).
//!
//! Regla de diseño: ninguna función pública tiene `requires`, para que el código
//! no verificado que llama al núcleo no pueda saltarse una precondición.

pub mod login;
pub mod libro;
