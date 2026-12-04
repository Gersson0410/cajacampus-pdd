#!/usr/bin/env python3
"""Verificación empírica de la interfaz (E6) en un navegador real (Playwright).

Uso:  cargo build -p servidor && python3 e2e/test_e2e.py [carpeta-de-capturas]
"""
import os, socket, subprocess, sys, tempfile, time
from pathlib import Path
from playwright.sync_api import sync_playwright, expect

RAIZ = Path(__file__).resolve().parent.parent
BINARIO = RAIZ / "target" / "debug" / "servidor"
CLAVES = {u: f"{u}-demo-2026" for u in ("ana", "luis", "rosa", "tesoreria")}  # ver servidor/src/datos.rs


def puerto_libre():
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


def main():
    capturas = Path(sys.argv[1]) if len(sys.argv) > 1 else None
    puerto = puerto_libre()
    with tempfile.TemporaryDirectory() as tmp:
        env = {**os.environ, "CAJA_BD": f"{tmp}/e2e.db", "CAJA_PUERTO": str(puerto)}
        servidor = subprocess.Popen([BINARIO], env=env, stdout=subprocess.PIPE, text=True)
        try:
            servidor.stdout.readline()  # "CajaCampus escuchando en ..."
            correr(f"http://127.0.0.1:{puerto}", capturas)
        finally:
            servidor.terminate()
            servidor.wait()


def correr(url, capturas):
    with sync_playwright() as p:
        navegador = p.chromium.launch()
        pagina = navegador.new_page(viewport={"width": 1100, "height": 860})
        errores = []
        pagina.on("pageerror", lambda e: errores.append(str(e)))

        def foto(nombre):
            if capturas:
                capturas.mkdir(parents=True, exist_ok=True)
                pagina.screenshot(path=str(capturas / f"{nombre}.png"), full_page=True)

        def entrar(usuario, clave=None):
            pagina.fill("#usuario", usuario)
            pagina.fill("#clave", clave or CLAVES[usuario])
            pagina.click("#entrar")

        def transferir(destino, monto):
            pagina.select_option("#destino", label=destino)
            pagina.fill("#monto", monto)
            pagina.click("#transferir")

        def paso(nombre):
            print(f"  ok  {nombre}")

        pagina.goto(url)
        entrar("ana", "clave-mala")
        expect(pagina.locator("#mensaje")).to_contain_text("401")
        expect(pagina.locator("#vista-panel")).to_be_hidden()
        foto("01-clave-erronea"); paso("clave errónea: no hay sesión")

        entrar("ana")
        expect(pagina.locator("#saldo")).to_have_text("S/ 150.00")
        expect(pagina.locator("#panel-admin")).to_be_hidden()
        paso("estudiante entra y no ve el panel de administración")

        transferir("Luis Mamani", "25.50")
        expect(pagina.locator("#mensaje")).to_have_text("Transferencia realizada")
        expect(pagina.locator("#saldo")).to_have_text("S/ 124.50")
        foto("02-transferencia"); paso("transferencia válida actualiza el saldo")

        transferir("Ana Quispe (tu cuenta)", "100")
        expect(pagina.locator("#mensaje")).to_contain_text("MismaCuenta")
        expect(pagina.locator("#saldo")).to_have_text("S/ 124.50")
        foto("03-autotransferencia-rechazada"); paso("autotransferencia rechazada sin crear dinero")

        transferir("Rosa Flores", "5000")
        expect(pagina.locator("#mensaje")).to_contain_text("SaldoInsuficiente")
        expect(pagina.locator("#saldo")).to_have_text("S/ 124.50")
        foto("04-saldo-insuficiente"); paso("sin saldo: rechazo sin cambios")

        pagina.click("#salir")
        entrar("tesoreria")
        expect(pagina.locator("#panel-admin")).to_be_visible()
        expect(pagina.locator("#total")).to_have_text("S/ 200.00")
        paso("administrador ve el total del sistema")

        pagina.select_option("#rec-destino", label="Rosa Flores")
        pagina.fill("#rec-monto", "40")
        pagina.click("#recargar")
        expect(pagina.locator("#mensaje")).to_have_text("Recarga realizada")
        expect(pagina.locator("#total")).to_have_text("S/ 240.00")
        foto("05-recarga-administrador"); paso("la recarga sube el total exactamente en S/ 40.00")

        assert not errores, errores
        navegador.close()
    print("E2E: todos los pasos pasaron")


if __name__ == "__main__":
    main()
