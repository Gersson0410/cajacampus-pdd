//! LÍNEA BASE (con defectos a propósito). No la usa la aplicación.
//!
//! Es la transferencia "que parece correcta": pasa las pruebas del camino feliz,
//! pero se le exige la misma especificación que al núcleo y Verus la rechaza.

use vstd::prelude::*;
use nucleo::libro::{Cuenta, ErrorOp};
use nucleo::login::Claims;
#[cfg(verus_only)]
use nucleo::libro::{bien_formado, existe, saldo_de, terceros_intactos, total, transferencia_valida};

verus! {

pub struct LibroIngenuo {
    pub cuentas: Vec<Cuenta>,
}

fn posicion(v: &Vec<Cuenta>, id: u64) -> (r: Option<usize>)
    ensures
        r matches Some(i) ==> i < v@.len() && v@[i as int].id == id,
{
    let mut i: usize = 0;
    while i < v.len()
        invariant
            i <= v@.len(),
        decreases v@.len() - i,
    {
        if v[i].id == id {
            return Some(i);
        }
        i += 1;
    }
    None
}

impl LibroIngenuo {
    pub fn transferir(&mut self, actor: &Claims, destino: u64, monto: u64, ahora: u64) -> (r: Result<(), ErrorOp>)
        requires
            bien_formado(old(self).cuentas@),
        ensures
            // [T1]
            r is Err ==> final(self).cuentas@ == old(self).cuentas@,
            // [T2]
            total(final(self).cuentas@) == total(old(self).cuentas@),
            // [T3]
            r is Ok ==> ahora < actor.exp && monto > 0 && actor.user_id != destino,
            // [T6]
            bien_formado(final(self).cuentas@),
    {
        if monto == 0 {
            return Err(ErrorOp::MontoInvalido);
        }
        let i = match posicion(&self.cuentas, actor.user_id) {
            Some(i) => i,
            None => return Err(ErrorOp::CuentaInexistente),
        };
        let j = match posicion(&self.cuentas, destino) {
            Some(j) => j,
            None => return Err(ErrorOp::CuentaInexistente),
        };
        let saldo_origen = self.cuentas[i].saldo;
        let saldo_destino = self.cuentas[j].saldo;
        if saldo_origen < monto {
            return Err(ErrorOp::SaldoInsuficiente);
        }
        self.cuentas.set(i, Cuenta { id: actor.user_id, saldo: saldo_origen - monto });
        self.cuentas.set(j, Cuenta { id: destino, saldo: saldo_destino + monto });
        Ok(())
    }
}

} // verus!

#[cfg(test)]
mod pruebas {
    use super::*;
    use nucleo::login::Rol;

    fn libro() -> LibroIngenuo {
        LibroIngenuo { cuentas: vec![Cuenta { id: 1, saldo: 100 }, Cuenta { id: 2, saldo: 50 }] }
    }
    fn ana(exp: u64) -> Claims {
        Claims { user_id: 1, rol: Rol::Estudiante, iat: 0, exp }
    }
    fn suma(l: &LibroIngenuo) -> u64 {
        l.cuentas.iter().map(|c| c.saldo).sum()
    }

    #[test]
    fn feliz_transfiere_entre_dos_cuentas() {
        let mut l = libro();
        assert!(l.transferir(&ana(10), 2, 30, 0).is_ok());
        assert_eq!((l.cuentas[0].saldo, l.cuentas[1].saldo), (70, 80));
    }

    #[test]
    fn feliz_rechaza_saldo_insuficiente() {
        let mut l = libro();
        assert!(l.transferir(&ana(10), 2, 500, 0).is_err());
        assert_eq!(suma(&l), 150);
    }

    #[test]
    fn feliz_rechaza_monto_cero() {
        let mut l = libro();
        assert!(l.transferir(&ana(10), 2, 0, 0).is_err());
    }

    /// Confirma el defecto que señala Verus (T2): transferirse a uno mismo crea dinero.
    #[test]
    fn defecto_autotransferencia_crea_dinero() {
        let mut l = libro();
        assert!(l.transferir(&ana(10), 1, 100, 0).is_ok());
        assert_eq!(suma(&l), 250); // había 150
    }

    /// Confirma el defecto que señala Verus (T3): una sesión vencida puede operar.
    #[test]
    fn defecto_sesion_vencida_transfiere() {
        let mut l = libro();
        assert!(l.transferir(&ana(10), 2, 30, 999).is_ok());
    }
}
