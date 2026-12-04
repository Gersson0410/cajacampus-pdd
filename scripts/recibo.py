#!/usr/bin/env python3
"""Fase pdd-ship: ejecuta las comprobaciones y genera el recibo que acompaña al
cambio, marcando cada requisito como verificado formalmente o empíricamente.

Uso: python3 scripts/recibo.py   (requiere cargo-verus y verus en el PATH)
"""
import json, re, subprocess, sys
from datetime import datetime
from pathlib import Path

RAIZ = Path(__file__).resolve().parent.parent


def correr(*orden):
    r = subprocess.run(orden, cwd=RAIZ, capture_output=True, text=True)
    return r.returncode, r.stdout + r.stderr


cod_v, sal_v = correr("./scripts/verificar.sh")
verificadas, errores = re.findall(r"(\d+) verified, (\d+) errors", sal_v)[-1]
cod_m, sal_m = correr(sys.executable, "scripts/mutacion.py")
mut = json.loads((RAIZ / "pdd" / "mutacion.json").read_text(encoding="utf-8"))
cod_t, sal_t = correr("cargo", "test", "-p", "servidor")
pruebas = sum(int(n) for n in re.findall(r"test result: \w+\. (\d+) passed", sal_t))
cod_b, _ = correr("cargo", "build", "-p", "servidor")
cod_e, sal_e = correr(sys.executable, "e2e/test_e2e.py")
pasos = len(re.findall(r"^  ok  ", sal_e, re.M))
_, version = correr("verus", "--version")
version = re.search(r"Version: (\S+)", version).group(1)
_, commit = correr("git", "rev-parse", "--short", "HEAD")

intencion = (RAIZ / "pdd" / "02-intencion.md").read_text(encoding="utf-8")
formales = re.findall(r"^\| (R\d+) \| (.+?) \| (.+?) \|$", intencion, re.M)
empiricos = re.findall(r"^\| (E\d+) \| (.+?) \| (.+?) \|$", intencion, re.M)

ok_v = cod_v == 0 and errores == "0"
ok_e = cod_t == 0 and cod_e == 0
vivos = sum(m["veredicto"] == "SOBREVIVE" for m in mut)

md = ["# Fase 3 · pdd-ship — Recibo de verificación", "",
      f"Generado por `scripts/recibo.py` el {datetime.now():%Y-%m-%d %H:%M} sobre el commit `{commit.strip()}`.", "",
      "## Resultado de las comprobaciones", "",
      "| Comprobación | Resultado |", "|---|---|",
      f"| Verus {version} sobre `nucleo` | {verificadas} verificadas, {errores} errores |",
      f"| Mutación | {len(mut)} mutantes, {len(mut) - vivos} rechazados, {vivos} supervivientes |",
      f"| `cargo test -p servidor` | {pruebas} pruebas aprobadas{'' if cod_t == 0 else ' (HAY FALLOS)'} |",
      f"| Navegador (`e2e/test_e2e.py`) | {pasos} pasos aprobados{'' if cod_e == 0 else ' (HAY FALLOS)'} |", "",
      "## Requisitos", "", "| Req. | Requisito | Etiqueta | Respaldo |", "|---|---|---|---|"]
md += [f"| {r} | {t} | {'✅ Verificado formalmente' if ok_v else '❌ Sin verificar'} | {c} |" for r, t, c in formales]
md += [f"| {r} | {t} | {'🧪 Comprobado empíricamente' if ok_e else '❌ Falla'} | {c} |" for r, t, c in empiricos]
md += ["", "## Visto bueno del desarrollador (pendiente)", "",
       "- [ ] Revisé las decisiones D1–D9.",
       "- [ ] Revisé la especificación (`ensures`) y acepto que dice lo que quiero.",
       "- [ ] Revisé y acepto la frontera confiable.",
       "- [ ] Acepto las brechas abiertas G4–G6.", ""]
(RAIZ / "pdd" / "08-recibo.md").write_text("\n".join(md), encoding="utf-8")
print("\n".join(md))
sys.exit(0 if ok_v and ok_e and vivos == 0 else 1)
