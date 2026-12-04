#!/usr/bin/env python3
"""Comprobación por mutación (como en pdd-prove): se planta un defecto por cada
cláusula `ensures` en una copia del núcleo y se exige que Verus lo rechace
señalando esa cláusula. Un mutante que sobrevive delata una cláusula débil.

Uso: python3 scripts/mutacion.py     (requiere `verus` en el PATH)
"""
import json, re, shutil, subprocess, sys, tempfile, time
from pathlib import Path

RAIZ = Path(__file__).resolve().parent.parent
FUENTES = RAIZ / "nucleo" / "src"

# (cláusula, archivo, función, texto original, texto mutado, defecto plantado)
M = [
 ("L1","login.rs","flujo_login","nombre.unicode_len() == 0 || clave.unicode_len() == 0","nombre.unicode_len() == 0","Acepta la clave vacía"),
 ("L2","login.rs","flujo_login","Ok(false) => return Err(ErrorLogin::NoAutorizado),","Ok(false) => {},","Ignora una clave errónea"),
 ("L3","login.rs","flujo_login","rol: fila.rol,","rol: Rol::Admin,","Todos reciben rol administrador"),
 ("L4","login.rs","flujo_login","backend.simular_comprobacion(clave);\n            return Err(ErrorLogin::NoAutorizado);","backend.simular_comprobacion(clave);\n            return Err(ErrorLogin::CamposVacios);","Respuesta distinta para usuario inexistente"),
 ("L5","login.rs","flujo_login","Ok(false) => return Err(ErrorLogin::NoAutorizado),","Ok(false) => return Err(ErrorLogin::CamposVacios),","Respuesta distinta para clave errónea"),
 ("L6","login.rs","flujo_login","Ok(true) => {},","Ok(true) => return Err(ErrorLogin::NoAutorizado),","Rechaza a quien tiene la clave correcta"),
 ("L7","login.rs","flujo_login","Err(fallo) => return Err(ErrorLogin::Sistema(fallo)),\n    }\n    let exp","Err(_fallo) => return Err(ErrorLogin::NoAutorizado),\n    }\n    let exp","Oculta un hash ilegible como clave errónea"),
 ("L8","login.rs","flujo_login","Ok(token) => Ok(Sesion { token, claims }),","Ok(token) => Ok(Sesion { token, claims: Claims { user_id: claims.user_id, rol: Rol::Admin, iat: claims.iat, exp: claims.exp } }),","Entrega claims distintas a las firmadas"),
 ("L9","login.rs","flujo_login","iat: ahora, exp };","iat: ahora, exp: u64::MAX };","Sesión que nunca vence"),
 ("L10","login.rs","flujo_login","let exp = match ahora.checked_add(DURACION_SESION_SEG) {","let exp = match (if ahora > 0 { None } else { ahora.checked_add(DURACION_SESION_SEG) }) {","Culpa al reloj sin motivo"),
 ("N1","libro.rs","nuevo","Some(Libro { cuentas })","Some(Libro { cuentas: Vec::new() })","Pierde todas las cuentas al cargar"),
 ("N2","libro.rs","nuevo","let n = cuentas.len();","let n = cuentas.len();\n        if n > 3 {\n            return None;\n        }","Rechaza libros válidos grandes"),
 ("T1","libro.rs","transferir","            return Err(ErrorOp::SaldoInsuficiente);","            let mut rota = self.copia();\n            rota.set(i, Cuenta { id: origen, saldo: 0 });\n            proof { assert(ids_unicos(rota@)); assert(dentro_del_tope(rota@)); }\n            *self = Libro { cuentas: rota };\n            return Err(ErrorOp::SaldoInsuficiente);","Un rechazo vacía la cuenta de origen"),
 ("T2","libro.rs","transferir","if origen == destino {\n            return Err(ErrorOp::MismaCuenta);\n        }","","Permite transferirse a uno mismo (crea dinero)"),
 ("T3","libro.rs","transferir","        if ahora >= actor.exp {\n            return Err(ErrorOp::SesionVencida);\n        }\n        if monto == 0 {\n            return Err(ErrorOp::MontoInvalido);\n        }\n        let origen","        if monto == 0 {\n            return Err(ErrorOp::MontoInvalido);\n        }\n        let origen","No comprueba la expiración de la sesión"),
 ("T4","libro.rs","transferir","saldo: saldo_origen - monto };","saldo: saldo_origen };","Abona al destino sin debitar al origen"),
 ("T5","libro.rs","transferir","        nuevas.set(j, abonada);\n        proof {\n            lema_total_actualizado(antes, i as int, debitada);","        nuevas.set(j, abonada);\n        if i != 0 && j != 0 {\n            let c = nuevas[0];\n            nuevas.set(0, Cuenta { id: c.id, saldo: 0 });\n        }\n        proof {\n            lema_total_actualizado(antes, i as int, debitada);","Toca la cuenta de un tercero"),
 ("T6","libro.rs","transferir","        if monto > SALDO_MAXIMO - saldo_destino {\n            return Err(ErrorOp::TopeExcedido);\n        }","","No respeta el saldo máximo"),
 ("T7","libro.rs","transferir","        let origen = actor.user_id;","        if monto > 100 {\n            return Err(ErrorOp::MontoInvalido);\n        }\n        let origen = actor.user_id;","Rechaza transferencias válidas"),
 ("P1","libro.rs","recargar","        if monto > SALDO_MAXIMO - saldo {\n            return Err(ErrorOp::TopeExcedido);","        if monto > SALDO_MAXIMO - saldo {\n            let mut rota = self.copia();\n            rota.set(j, Cuenta { id: destino, saldo: 0 });\n            proof { assert(ids_unicos(rota@)); assert(dentro_del_tope(rota@)); }\n            *self = Libro { cuentas: rota };\n            return Err(ErrorOp::TopeExcedido);","Un rechazo vacía la cuenta de destino"),
 ("P2","libro.rs","recargar","        match actor.rol {\n            Rol::Admin => {},\n            _ => return Err(ErrorOp::Prohibido),\n        }","","Cualquiera puede recargar"),
 ("P3","libro.rs","recargar","let abonada = Cuenta { id: destino, saldo: saldo + monto };\n        let mut nuevas = self.copia();","let abonada = Cuenta { id: destino, saldo: saldo };\n        let mut nuevas = self.copia();","La recarga no suma el monto"),
 ("P4","libro.rs","recargar","let j = match self.posicion(destino) {\n            Some(j) => j,\n            None => return Err(ErrorOp::CuentaInexistente),\n        };\n        let saldo = self.cuentas[j].saldo;","let j = match self.posicion(actor.user_id) {\n            Some(j) => j,\n            None => return Err(ErrorOp::CuentaInexistente),\n        };\n        let saldo = self.cuentas[j].saldo;","La recarga cae en la cuenta del administrador"),
 ("P5","libro.rs","recargar","_ => return Err(ErrorOp::Prohibido),","_ => return Err(ErrorOp::MontoInvalido),","Respuesta equivocada para quien no es administrador"),
 ("P6","libro.rs","recargar","        if monto > SALDO_MAXIMO - saldo {\n            return Err(ErrorOp::TopeExcedido);\n        }","        if monto > u64::MAX - saldo {\n            return Err(ErrorOp::TopeExcedido);\n        }","El tope pasa a ser el máximo de u64"),
 ("P7","libro.rs","recargar","        let j = match self.posicion(destino) {\n            Some(j) => j,\n            None => return Err(ErrorOp::CuentaInexistente),\n        };\n        let saldo = self.cuentas[j].saldo;","        if monto > 100 {\n            return Err(ErrorOp::MontoInvalido);\n        }\n        let j = match self.posicion(destino) {\n            Some(j) => j,\n            None => return Err(ErrorOp::CuentaInexistente),\n        };\n        let saldo = self.cuentas[j].saldo;","Rechaza recargas válidas"),
]


def tramo_funcion(texto, funcion):
    """Posiciones (inicio, fin) de la función, para mutar solo dentro de ella."""
    ini = re.search(rf"fn {funcion}\b", texto).start()
    sig = re.search(r"\n    pub fn |\n    fn |\n} // verus!", texto[ini + 5:])
    return ini, ini + 5 + sig.start() if sig else len(texto)


def lineas_clausula(texto, etiqueta):
    """Líneas (base 1) que ocupa la cláusula marcada con // [etiqueta]."""
    lineas = texto.split("\n")
    ini = next(i for i, l in enumerate(lineas) if f"// [{etiqueta}]" in l)
    fin = ini + 1
    while fin < len(lineas) and not re.search(r"// \[[A-Z]\d+\]|^\s*(no_unwind|\{)\s*$", lineas[fin]):
        fin += 1
    return set(range(ini + 2, fin + 1))


def verificar(carpeta):
    r = subprocess.run(["verus", "--crate-type=lib", "--crate-name=nucleo", "lib.rs",
                        "--multiple-errors", "20", "--error-format=json"],
                       cwd=carpeta, capture_output=True, text=True, timeout=300)
    diags = []
    for l in (r.stderr + r.stdout).splitlines():
        if l.startswith("{"):
            try:
                diags.append(json.loads(l))
            except json.JSONDecodeError:
                pass
    return r.returncode, [d for d in diags if d.get("level") == "error"], r.stderr + r.stdout


def main():
    etiquetas = []
    for f in ("login.rs", "libro.rs"):
        etiquetas += re.findall(r"// \[([A-Z]\d+)\]", (FUENTES / f).read_text(encoding="utf-8"))
    sin_mutante = sorted(set(etiquetas) - {m[0] for m in M})
    assert not sin_mutante, f"cláusulas sin mutante: {sin_mutante}"

    with tempfile.TemporaryDirectory() as t:
        shutil.copytree(FUENTES, f"{t}/src")
        codigo, _, salida = verificar(f"{t}/src")
        assert codigo == 0, "el núcleo sin mutar debe verificar:\n" + salida[-3000:]

    resultados = []
    for etiqueta, archivo, funcion, original, mutado, defecto in M:
        with tempfile.TemporaryDirectory() as t:
            shutil.copytree(FUENTES, f"{t}/src")
            ruta = Path(t, "src", archivo)
            texto = ruta.read_text(encoding="utf-8")
            a, b = tramo_funcion(texto, funcion)
            cuerpo = texto[a:b]
            assert cuerpo.count(original) >= 1, f"{etiqueta}: no se encontró el texto a mutar"
            nuevo = texto[:a] + cuerpo.replace(original, mutado, 1) + texto[b:]
            ruta.write_text(nuevo, encoding="utf-8")
            t0 = time.time()
            codigo, errores, salida = verificar(f"{t}/src")
            segundos = time.time() - t0
            objetivo = lineas_clausula(nuevo, etiqueta)
            tocadas = set()
            for d in errores:
                for s in d.get("spans", []):
                    if s["file_name"].endswith(archivo) and "postcondition" in (s.get("label") or ""):
                        tocadas.update(range(s["line_start"], s["line_end"] + 1))
            todas = sorted({e for e in etiquetas if e[0] == etiqueta[0] and lineas_clausula(nuevo, e) & tocadas},
                           key=lambda e: int(e[1:]))
            mensajes = sorted({d["message"] for d in errores if not d["message"].startswith("aborting")})
            if codigo == 0:
                veredicto = "SOBREVIVE"
            elif objetivo & tocadas:
                veredicto = "rechazado en su cláusula"
            elif any("type invariant" in m or "precondition" in m or "assertion" in m for m in mensajes):
                veredicto = "rechazado antes (invariante o aserción)"
            else:
                veredicto = "rechazado por otra causa"
            print(f"{etiqueta:4} {veredicto:40} {segundos:5.1f}s  fallan: {','.join(todas) or '-'}  | {'; '.join(mensajes)[:110]}", flush=True)
            resultados.append(dict(clausula=etiqueta, defecto=defecto, veredicto=veredicto,
                                   clausulas_que_fallan=todas, mensajes=mensajes, segundos=round(segundos, 2)))

    (RAIZ / "pdd" / "mutacion.json").write_text(json.dumps(resultados, ensure_ascii=False, indent=1), encoding="utf-8")
    n = len(resultados)
    en_clausula = sum(r["veredicto"] == "rechazado en su cláusula" for r in resultados)
    vivos = sum(r["veredicto"] == "SOBREVIVE" for r in resultados)
    md = ["# Comprobación por mutación", "",
          "Generado por `scripts/mutacion.py`. Un defecto plantado por cada cláusula `ensures`.", "",
          f"**{n} mutantes · {n - vivos} rechazados · {en_clausula} señalando su cláusula objetivo · {vivos} supervivientes**", "",
          "| Cláusula | Defecto plantado | Resultado | Cláusulas que fallan |", "|---|---|---|---|"]
    md += [f"| {r['clausula']} | {r['defecto']} | {r['veredicto']} | {', '.join(r['clausulas_que_fallan']) or '—'} |" for r in resultados]
    (RAIZ / "pdd" / "06-informe-de-mutacion.md").write_text("\n".join(md) + "\n", encoding="utf-8")
    print(md[4])
    sys.exit(1 if vivos else 0)


if __name__ == "__main__":
    main()
