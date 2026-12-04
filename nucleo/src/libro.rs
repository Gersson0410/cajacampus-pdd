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

// ---------- Lemas ----------

/// Cambiar una cuenta cambia el total exactamente en la diferencia de saldos.
proof fn lema_total_actualizado(s: Seq<Cuenta>, i: int, c: Cuenta)
    requires
        0 <= i < s.len(),
    ensures
        total(s.update(i, c)) == total(s) - s[i].saldo + c.saldo,
    decreases s.len(),
{
    if i == s.len() - 1 {
        assert(s.update(i, c).drop_last() =~= s.drop_last());
    } else {
        lema_total_actualizado(s.drop_last(), i, c);
        assert(s.update(i, c).drop_last() =~= s.drop_last().update(i, c));
    }
}

/// Con ids únicos, `saldo_de` es el saldo de la posición que tiene ese id.
proof fn lema_saldo_de(s: Seq<Cuenta>, i: int)
    requires
        ids_unicos(s),
        0 <= i < s.len(),
    ensures
        existe(s, s[i].id),
        saldo_de(s, s[i].id) == s[i].saldo,
{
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
        let n = cuentas.len();
        let mut i: usize = 0;
        while i < n
            invariant
                n == cuentas@.len(),
                i <= n,
                forall|k: int| 0 <= k < i ==> #[trigger] cuentas@[k].saldo <= SALDO_MAXIMO,
                forall|a: int, b: int|
                    0 <= a < i && 0 <= b < n && #[trigger] cuentas@[a].id == #[trigger] cuentas@[b].id ==> a == b,
            decreases n - i,
        {
            if cuentas[i].saldo > SALDO_MAXIMO {
                return None;
            }
            let mut j: usize = 0;
            while j < n
                invariant
                    n == cuentas@.len(),
                    i < n,
                    j <= n,
                    forall|b: int| 0 <= b < j && #[trigger] cuentas@[b].id == cuentas@[i as int].id ==> b == i,
                decreases n - j,
            {
                if j != i && cuentas[j].id == cuentas[i].id {
                    return None;
                }
                j += 1;
            }
            i += 1;
        }
        Some(Libro { cuentas })
    }

    fn posicion(&self, id: u64) -> (r: Option<usize>)
        ensures
            r matches Some(i) ==> i < self@.len() && self@[i as int].id == id,
            r is None ==> !existe(self@, id),
    {
        let mut i: usize = 0;
        while i < self.cuentas.len()
            invariant
                i <= self.cuentas@.len(),
                forall|k: int| 0 <= k < i ==> #[trigger] self.cuentas@[k].id != id,
            decreases self.cuentas@.len() - i,
        {
            if self.cuentas[i].id == id {
                return Some(i);
            }
            i += 1;
        }
        None
    }

    fn copia(&self) -> (r: Vec<Cuenta>)
        ensures
            r@ == self@,
    {
        let mut r: Vec<Cuenta> = Vec::new();
        let mut i: usize = 0;
        while i < self.cuentas.len()
            invariant
                i <= self.cuentas@.len(),
                r@ =~= self.cuentas@.take(i as int),
            decreases self.cuentas@.len() - i,
        {
            r.push(self.cuentas[i]);
            i += 1;
        }
        r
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
        proof {
            use_type_invariant(&*self);
        }
        if ahora >= actor.exp {
            return Err(ErrorOp::SesionVencida);
        }
        if monto == 0 {
            return Err(ErrorOp::MontoInvalido);
        }
        let origen = actor.user_id;
        if origen == destino {
            return Err(ErrorOp::MismaCuenta);
        }
        let i = match self.posicion(origen) {
            Some(i) => i,
            None => return Err(ErrorOp::CuentaInexistente),
        };
        let j = match self.posicion(destino) {
            Some(j) => j,
            None => return Err(ErrorOp::CuentaInexistente),
        };
        let saldo_origen = self.cuentas[i].saldo;
        let saldo_destino = self.cuentas[j].saldo;
        proof {
            lema_saldo_de(self@, i as int);
            lema_saldo_de(self@, j as int);
        }
        if saldo_origen < monto {
            return Err(ErrorOp::SaldoInsuficiente);
        }
        if monto > SALDO_MAXIMO - saldo_destino {
            return Err(ErrorOp::TopeExcedido);
        }
        let ghost antes = self@;
        let debitada = Cuenta { id: origen, saldo: saldo_origen - monto };
        let abonada = Cuenta { id: destino, saldo: saldo_destino + monto };
        let mut nuevas = self.copia();
        nuevas.set(i, debitada);
        let ghost medio = nuevas@;
        nuevas.set(j, abonada);
        proof {
            lema_total_actualizado(antes, i as int, debitada);
            lema_total_actualizado(medio, j as int, abonada);
            assert(ids_unicos(nuevas@));
            assert(dentro_del_tope(nuevas@));
            lema_saldo_de(nuevas@, i as int);
            lema_saldo_de(nuevas@, j as int);
        }
        *self = Libro { cuentas: nuevas };
        Ok(())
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
        proof {
            use_type_invariant(&*self);
        }
        if ahora >= actor.exp {
            return Err(ErrorOp::SesionVencida);
        }
        match actor.rol {
            Rol::Admin => {},
            _ => return Err(ErrorOp::Prohibido),
        }
        if monto == 0 {
            return Err(ErrorOp::MontoInvalido);
        }
        let j = match self.posicion(destino) {
            Some(j) => j,
            None => return Err(ErrorOp::CuentaInexistente),
        };
        let saldo = self.cuentas[j].saldo;
        proof {
            lema_saldo_de(self@, j as int);
        }
        if monto > SALDO_MAXIMO - saldo {
            return Err(ErrorOp::TopeExcedido);
        }
        let ghost antes = self@;
        let abonada = Cuenta { id: destino, saldo: saldo + monto };
        let mut nuevas = self.copia();
        nuevas.set(j, abonada);
        proof {
            lema_total_actualizado(antes, j as int, abonada);
            assert(ids_unicos(nuevas@));
            assert(dentro_del_tope(nuevas@));
            lema_saldo_de(nuevas@, j as int);
        }
        *self = Libro { cuentas: nuevas };
        Ok(())
    }
}

} // verus!
