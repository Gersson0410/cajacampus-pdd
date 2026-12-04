//! Libro de saldos: requisitos R5 a R11.

use vstd::prelude::*;
use crate::login::{Claims, Rol};

verus! {

/// Tope de saldo por cuenta, en céntimos (S/ 10 000 000 000,00).
pub const SALDO_MAXIMO: u64 = 1_000_000_000_000;

#[derive(Clone, Copy)]
pub struct Cuenta {
    pub id: u64,
    pub saldo: u64,
}

#[derive(Clone, Copy)]
pub enum ErrorOp {
    SesionVencida,
    Prohibido,
    MontoInvalido,
    MismaCuenta,
    CuentaInexistente,
    SaldoInsuficiente,
    TopeExcedido,
}

pub struct Libro {
    cuentas: Vec<Cuenta>,
}

// ---------- Especificación ----------

pub open spec fn total(s: Seq<Cuenta>) -> int
    decreases s.len(),
{
    if s.len() == 0 { 0 } else { total(s.drop_last()) + s.last().saldo }
}

pub open spec fn ids_unicos(s: Seq<Cuenta>) -> bool {
    forall|i: int, j: int|
        0 <= i < s.len() && 0 <= j < s.len() && #[trigger] s[i].id == #[trigger] s[j].id ==> i == j
}

pub open spec fn dentro_del_tope(s: Seq<Cuenta>) -> bool {
    forall|i: int| 0 <= i < s.len() ==> #[trigger] s[i].saldo <= SALDO_MAXIMO
}

pub open spec fn bien_formado(s: Seq<Cuenta>) -> bool {
    ids_unicos(s) && dentro_del_tope(s)
}

pub open spec fn existe(s: Seq<Cuenta>, id: u64) -> bool {
    exists|i: int| 0 <= i < s.len() && #[trigger] s[i].id == id
}

pub open spec fn saldo_de(s: Seq<Cuenta>, id: u64) -> int {
    s[choose|i: int| 0 <= i < s.len() && #[trigger] s[i].id == id].saldo as int
}

/// Mismas cuentas, y las que no son `a` ni `b` quedan idénticas.
pub open spec fn terceros_intactos(antes: Seq<Cuenta>, despues: Seq<Cuenta>, a: u64, b: u64) -> bool {
    &&& despues.len() == antes.len()
    &&& forall|i: int| 0 <= i < antes.len() ==> (#[trigger] despues[i]).id == antes[i].id
    &&& forall|i: int| 0 <= i < antes.len() && antes[i].id != a && antes[i].id != b
            ==> #[trigger] despues[i] == antes[i]
}

pub open spec fn transferencia_valida(s: Seq<Cuenta>, actor: Claims, destino: u64, monto: u64, ahora: u64) -> bool {
    &&& ahora < actor.exp
    &&& monto > 0
    &&& actor.user_id != destino
    &&& existe(s, actor.user_id)
    &&& existe(s, destino)
    &&& saldo_de(s, actor.user_id) >= monto
    &&& saldo_de(s, destino) + monto <= SALDO_MAXIMO
}

pub open spec fn recarga_valida(s: Seq<Cuenta>, actor: Claims, destino: u64, monto: u64, ahora: u64) -> bool {
    &&& ahora < actor.exp
    &&& actor.rol is Admin
    &&& monto > 0
    &&& existe(s, destino)
    &&& saldo_de(s, destino) + monto <= SALDO_MAXIMO
}

impl View for Libro {
    type V = Seq<Cuenta>;

    closed spec fn view(&self) -> Seq<Cuenta> {
        self.cuentas@
    }
}

impl Libro {
    #[verifier::type_invariant]
    spec fn invariante(self) -> bool {
        bien_formado(self.cuentas@)
    }

    pub fn nuevo(cuentas: Vec<Cuenta>) -> (r: Option<Libro>)
        ensures
            // [N1] Si se construye, contiene lo recibido y está bien formado.
            r matches Some(l) ==> l@ == cuentas@ && bien_formado(l@),
            // [N2] Toda entrada bien formada se acepta.
            bien_formado(cuentas@) ==> r is Some,
    {
        // PENDIENTE
        None
    }

    pub fn cuentas(&self) -> (r: &Vec<Cuenta>)
        ensures
            r@ == self@,
    {
        &self.cuentas
    }

    pub fn transferir(&mut self, actor: &Claims, destino: u64, monto: u64, ahora: u64) -> (r: Result<(), ErrorOp>)
        ensures
            // [T1] Una operación rechazada no cambia nada.
            r is Err ==> final(self)@ == old(self)@,
            // [T2] El total de dinero se conserva siempre.
            total(final(self)@) == total(old(self)@),
            // [T3] Solo con sesión vigente, monto positivo y cuentas distintas.
            r is Ok ==> ahora < actor.exp && monto > 0 && actor.user_id != destino,
            // [T4] El origen (la cuenta del actor) baja y el destino sube exactamente el monto.
            r is Ok ==> {
                &&& existe(old(self)@, actor.user_id) && existe(old(self)@, destino)
                &&& saldo_de(old(self)@, actor.user_id) >= monto
                &&& saldo_de(final(self)@, actor.user_id) == saldo_de(old(self)@, actor.user_id) - monto
                &&& saldo_de(final(self)@, destino) == saldo_de(old(self)@, destino) + monto
            },
            // [T5] Ninguna otra cuenta cambia.
            terceros_intactos(old(self)@, final(self)@, actor.user_id, destino),
            // [T6] El libro sigue bien formado (sin saldos fuera de rango).
            bien_formado(final(self)@),
            // [T7] Toda transferencia válida se ejecuta.
            transferencia_valida(old(self)@, *actor, destino, monto, ahora) ==> r is Ok,
    {
        // PENDIENTE
        Err(ErrorOp::Prohibido)
    }

    pub fn recargar(&mut self, actor: &Claims, destino: u64, monto: u64, ahora: u64) -> (r: Result<(), ErrorOp>)
        ensures
            // [P1] Una recarga rechazada no cambia nada.
            r is Err ==> final(self)@ == old(self)@,
            // [P2] Solo un administrador con sesión vigente recarga montos positivos.
            r is Ok ==> ahora < actor.exp && actor.rol is Admin && monto > 0,
            // [P3] El total sube exactamente el monto.
            r is Ok ==> total(final(self)@) == total(old(self)@) + monto,
            // [P4] Sube solo la cuenta de destino.
            r is Ok ==> {
                &&& existe(old(self)@, destino)
                &&& saldo_de(final(self)@, destino) == saldo_de(old(self)@, destino) + monto
                &&& terceros_intactos(old(self)@, final(self)@, destino, destino)
            },
            // [P5] Quien no es administrador recibe Prohibido.
            (ahora < actor.exp && !(actor.rol is Admin)) ==> (r matches Err(e) && e is Prohibido),
            // [P6] El libro sigue bien formado.
            bien_formado(final(self)@),
            // [P7] Toda recarga válida se ejecuta.
            recarga_valida(old(self)@, *actor, destino, monto, ahora) ==> r is Ok,
    {
        // PENDIENTE
        Err(ErrorOp::Prohibido)
    }
}

} // verus!
