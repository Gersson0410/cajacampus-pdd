#!/usr/bin/env python3
"""Graba el video demostrativo: ejecuta de verdad las comprobaciones, muestra su salida
en una terminal dibujada en el navegador y recorre la aplicación en vivo.

Uso (requiere cargo-verus, verus, playwright y ffmpeg):  python3 video/grabar.py
"""
import html, os, re, shutil, socket, subprocess, sys, tempfile, time
from pathlib import Path
from playwright.sync_api import sync_playwright, expect

RAIZ = Path(__file__).resolve().parent.parent
SALIDA = RAIZ / "video" / "demo-cajacampus-pdd.mp4"
ANCHO, ALTO = 1280, 720


def correr(orden, filtro=None, cwd=RAIZ):
    print("ejecutando:", orden, flush=True)
    r = subprocess.run(orden, shell=True, cwd=cwd, capture_output=True, text=True, timeout=600)
    lineas = (r.stdout + r.stderr).replace(str(RAIZ) + "/", "").splitlines()
    lineas = [l for l in lineas if not re.match(r"\s*(Compiling|Checking|Finished|Running|Blocking|warning)", l)
              and "2357 verified" not in l]
    return [l for l in lineas if filtro is None or re.search(filtro, l)]


def clausulas_fallidas(lineas):
    """Resume la salida de Verus: mensaje + texto de la cláusula que falla."""
    limpiar = lambda l: re.sub(r"^\s*\d*\s*\|\s*[/|]?", "", l).strip()
    out = []
    for j, l in enumerate(lineas):
        if "failed this postcondition" in l:
            if re.search(r"\|_+\^", l):  # cláusula de varias líneas
                k = j - 1
                while k > 0 and not re.search(r"\|\s*/", lineas[k]):
                    k -= 1
                texto = " ".join(limpiar(x) for x in lineas[k:j])
            else:
                texto = limpiar(lineas[j - 1] if re.search(r"\|\s+\^", l) else l)
            out += ["error: postcondition not satisfied", "    " + (texto if len(texto) <= 108 else texto[:105] + "...")]
        if "verification results" in l:
            out.append(l)
    return out


# ---------- escenas ----------
ESTILO = """<!DOCTYPE html><meta charset=utf-8><style>
body{margin:0;width:1280px;height:720px;overflow:hidden;background:#14213d;color:#fff;font-family:Inter,system-ui,sans-serif}
.c{padding:70px 100px}.k{color:#6fd3ad;font-weight:600;letter-spacing:2px;text-transform:uppercase;font-size:18px}
h1{font-size:46px;margin:14px 0 30px;line-height:1.15}li{font-size:25px;margin:14px 0;line-height:1.4}p{font-size:22px;opacity:.85}
.t{margin:26px 40px 0;background:#0b0f1a;border-radius:12px;height:560px;overflow:hidden;border:1px solid #2a3558}
.tb{padding:9px 18px;background:#1b2440;font-size:15px;color:#aab4d4}
pre{margin:0;padding:14px 20px;font:16px/1.45 'DejaVu Sans Mono',monospace;height:495px;overflow:hidden;white-space:pre-wrap;color:#d8deea}
.ok{color:#6fd3ad;font-weight:bold}.mal{color:#ff8f7d;font-weight:bold}.cm{color:#8f9bc0}.cmd{color:#ffd479;font-weight:bold}</style>"""


def rotulo(pagina, texto):
    pagina.evaluate("""t => { let d = document.getElementById('rotulo');
      if (!d) { d = document.createElement('div'); d.id = 'rotulo';
        d.style.cssText = 'position:fixed;left:0;right:0;bottom:0;z-index:99;padding:16px 36px;background:rgba(7,10,20,.94);color:#fff;font:600 21px/1.35 Inter,system-ui,sans-serif;text-align:center;min-height:30px';
        document.body.appendChild(d); }
      d.textContent = t; }""", texto)


def espera(pagina, s):
    pagina.wait_for_timeout(int(s * 1000))


def diapositiva(pagina, etiqueta, titulo, puntos, segundos, pie=None):
    cuerpo = "".join(f"<li>{p}</li>" for p in puntos)
    pagina.set_content(f"{ESTILO}<div class=c><div class=k>{etiqueta}</div><h1>{titulo}</h1><ul>{cuerpo}</ul></div>")
    if pie:
        rotulo(pagina, pie)
    espera(pagina, segundos)


def pintar(linea):
    e = html.escape(linea)
    if re.search(r"verified, 0 errors|test result: ok|\.\.\. ok|0 supervivientes", linea):
        return f"<span class=ok>{e}</span>"
    if re.search(r"^error|verified, [1-9]\d* errors|SOBREVIVE|FAILED", linea):
        return f"<span class=mal>{e}</span>"
    if re.search(r"^\s*//", linea):
        return f"<span class=cm>{e}</span>"
    return e


def terminal(pagina, titulo, bloques, pie, pausa=4.0, ritmo=0.09):
    """bloques: lista de (comando, líneas de salida)."""
    pagina.set_content(f"{ESTILO}<div class=t><div class=tb>{html.escape(titulo)}</div><pre id=p></pre></div>")
    rotulo(pagina, pie)
    anadir = "h => { const p = document.getElementById('p'); p.insertAdjacentHTML('beforeend', h); p.scrollTop = p.scrollHeight; }"
    for comando, lineas in bloques:
        pagina.evaluate(anadir, "<span class=cmd>$ </span>")
        for i in range(0, len(comando), 3):
            pagina.evaluate(anadir, f"<span class=cmd>{html.escape(comando[i:i+3])}</span>")
            espera(pagina, 0.03)
        pagina.evaluate(anadir, "\n")
        espera(pagina, 0.7)
        for l in lineas:
            pagina.evaluate(anadir, pintar(l) + "\n")
            espera(pagina, ritmo)
        pagina.evaluate(anadir, "\n")
        espera(pagina, 1.2)
    espera(pagina, pausa)


def puerto_libre():
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


def main():
    # 1) Ejecuciones reales
    fuente = (RAIZ / "nucleo/src/libro.rs").read_text(encoding="utf-8").splitlines()
    ini = next(i for i, l in enumerate(fuente) if "pub fn transferir" in l)
    fin = next(i for i in range(ini, len(fuente)) if "[T7]" in fuente[i]) + 2
    spec = fuente[ini:fin]

    registro = (RAIZ / "pdd/logs/01-especificacion-con-cuerpos-pendientes.txt").read_text(encoding="utf-8").splitlines()
    roja = clausulas_fallidas(registro)

    v1 = correr("verus login_v1_perezoso.rs", "verification results", RAIZ / "pdd/evidencia")
    v2 = clausulas_fallidas(correr("verus login_v2_perezoso.rs --multiple-errors 20", cwd=RAIZ / "pdd/evidencia"))
    lb_t = correr("cargo test -p linea_base --lib", r"^test ")
    lb_v = clausulas_fallidas(correr("touch linea_base/src/lib.rs && cargo verus verify -p linea_base -- --multiple-errors 20"))
    ok = correr("./scripts/verificar.sh", "verification results")
    mut = correr("python3 scripts/mutacion.py")
    mut = [re.sub(r"\s+\d+\.\d+s\s+", "  ", l.split("  | ")[0]) for l in mut]
    pru = correr("cargo test -p servidor", r"^test ")
    assert any("20 verified, 0 errors" in l for l in ok), ok
    correr("cargo build -p servidor")

    # 2) Grabación
    puerto = puerto_libre()
    with tempfile.TemporaryDirectory() as tmp:
        env = {**os.environ, "CAJA_BD": f"{tmp}/v.db", "CAJA_PUERTO": str(puerto)}
        servidor = subprocess.Popen([RAIZ / "target/debug/servidor"], env=env, stdout=subprocess.PIPE, text=True)
        servidor.stdout.readline()
        try:
            with sync_playwright() as p:
                nav = p.chromium.launch()
                ctx = nav.new_context(viewport={"width": ANCHO, "height": ALTO},
                                      record_video_dir=f"{tmp}/video", record_video_size={"width": ANCHO, "height": ALTO})
                pg = ctx.new_page()
                guion(pg, f"http://127.0.0.1:{puerto}", spec, roja, v1, v2, lb_t, lb_v, ok, mut, pru)
                video = pg.video
                ctx.close()
                crudo = video.path()
                nav.close()
            subprocess.run(["ffmpeg", "-y", "-loglevel", "error", "-i", crudo, "-c:v", "libx264", "-preset", "medium",
                            "-crf", "27", "-pix_fmt", "yuv420p", "-r", "25", "-movflags", "+faststart", str(SALIDA)], check=True)
        finally:
            servidor.terminate()
    print("video:", SALIDA)


def guion(pg, url, spec, roja, v1, v2, lb_t, lb_v, ok, mut, pru):
    diapositiva(pg, "Demostración · Proof-Driven Development", "CajaCampus: un monedero universitario<br>con reglas probadas matemáticamente",
                ["Gersson André Huichi Santander · Ingeniería de Sistemas, UNSA",
                 "Aplicación web en Rust + verificador Verus",
                 "Método de PDD Kit (Microsoft Research y GitHub Next), reproducido paso a paso"], 7)
    diapositiva(pg, "El ciclo de trabajo", "En PDD la persona revisa la intención;<br>el verificador revisa el código",
                ["<b>1. pdd-plan</b>: preguntas, requisitos, especificación y frontera confiable",
                 "<b>2. pdd-prove</b>: el agente escribe código y pruebas; Verus los comprueba",
                 "<b>3. pdd-ship</b>: la verificación entra a CI y se entrega un recibo"], 10,
                "PDD Kit está en vista previa limitada: aquí se reproduce su método con Verus, el mismo verificador.")
    terminal(pg, "pdd-plan · nucleo/src/libro.rs · especificación de transferir", [("sed -n '/fn transferir/,/T7/p' nucleo/src/libro.rs", spec)],
             "Cada requisito se vuelve una cláusula ensures. Ejemplo: T2, el total de dinero se conserva siempre.", 9, 0.12)
    terminal(pg, "pdd-prove · fase roja (registro de la primera ejecución)", [("cat pdd/logs/01-especificacion-con-cuerpos-pendientes.txt  # resumido", roja)],
             "Con los cuerpos vacíos, Verus rechaza la especificación: todavía no hay nada que la cumpla.", 5)
    terminal(pg, "Hallazgo 1 · una especificación débil", [("verus login_v1_perezoso.rs", v1)],
             "Un login inútil, que nunca deja entrar a nadie, ¡cumplía la primera especificación!", 6)
    terminal(pg, "Contrato reforzado (decisión D9)", [("verus login_v2_perezoso.rs", v2[-9:])],
             "Con el contrato reforzado, esa implementación perezosa ya es rechazada.", 6)
    terminal(pg, "Línea base sin PDD", [("cargo test -p linea_base", lb_t), ("cargo verus verify -p linea_base", lb_v)],
             "Una transferencia ingenua pasa sus pruebas, pero Verus la rechaza: transferirse a uno mismo crea dinero.", 8)
    terminal(pg, "pdd-prove · núcleo definitivo", [("./scripts/verificar.sh", ok)],
             "El núcleo final: 20 comprobaciones verificadas y 0 errores, para todas las entradas posibles.", 6)
    terminal(pg, "Comprobación por mutación", [("python3 scripts/mutacion.py", mut)],
             "Se planta un defecto por cada una de las 26 cláusulas. Verus rechaza los 26.", 7, 0.2)
    terminal(pg, "Frontera confiable: verificación empírica", [("cargo test -p servidor", pru)],
             "Lo que no se puede probar (SQLite, bcrypt, tokens, HTTP, concurrencia) se comprueba con 17 pruebas.", 5)

    # Aplicación en vivo
    pg.goto(url)
    def r(t, s=2.5):
        rotulo(pg, t); espera(pg, s)
    def escribir(sel, texto):
        pg.fill(sel, ""); pg.type(sel, texto, delay=55)
    def entrar(u, c):
        escribir("#usuario", u); escribir("#clave", c); espera(pg, .4); pg.click("#entrar")
    def transferir(destino, monto):
        pg.select_option("#destino", label=destino); espera(pg, .6); escribir("#monto", monto); espera(pg, .5); pg.click("#transferir")

    r("La aplicación en funcionamiento (servidor Rust + SQLite).", 3)
    r("Intento con una clave errónea.", 1)
    entrar("ana", "clave-mala"); expect(pg.locator("#mensaje")).to_contain_text("401"); r("R1: sin la contraseña correcta no hay sesión.", 3.5)
    entrar("ana", "ana-demo-2026"); expect(pg.locator("#saldo")).to_have_text("S/ 150.00"); r("Ana entra como estudiante: no ve el panel de administración.", 4)
    transferir("Luis Mamani", "25.50"); expect(pg.locator("#saldo")).to_have_text("S/ 124.50"); r("Transferencia válida: el origen baja exactamente lo que sube el destino (T4).", 4.5)
    transferir("Ana Quispe (tu cuenta)", "100"); expect(pg.locator("#mensaje")).to_contain_text("MismaCuenta"); r("Autotransferencia: rechazada por el núcleo verificado; no se crea dinero (T2, T3).", 5)
    transferir("Rosa Flores", "5000"); expect(pg.locator("#mensaje")).to_contain_text("SaldoInsuficiente"); r("Saldo insuficiente: una operación rechazada no cambia nada (T1).", 4.5)
    pg.click("#salir"); entrar("tesoreria", "tesoreria-demo-2026"); expect(pg.locator("#total")).to_have_text("S/ 200.00")
    r("La administradora ve que el total sigue siendo S/ 200.00.", 3)
    pg.locator("#panel-admin").scroll_into_view_if_needed(); pg.mouse.wheel(0, 180); espera(pg, 3)
    pg.select_option("#rec-destino", label="Rosa Flores"); escribir("#rec-monto", "40"); pg.click("#recargar")
    expect(pg.locator("#total")).to_have_text("S/ 240.00"); r("Solo el administrador recarga, y el total sube exactamente S/ 40.00 (P2, P3).", 5)

    diapositiva(pg, "pdd-ship · recibo de verificación", "Resultados",
                ["11 requisitos <b>verificados formalmente</b> (26 cláusulas)",
                 "6 requisitos <b>comprobados empíricamente</b> (17 pruebas y 7 pasos en navegador)",
                 "26 de 26 mutantes rechazados",
                 "3 brechas halladas y cerradas; 3 abiertas y documentadas",
                 "La verificación queda configurada en GitHub Actions"], 9)
    diapositiva(pg, "Conclusión", "Una prueba garantiza que el código cumple<br>la especificación, no que ella sea la correcta",
                ["La revisión humana pasa de leer todo el código a revisar intención, contratos y frontera confiable",
                 "Gracias."], 8)


if __name__ == "__main__":
    main()
