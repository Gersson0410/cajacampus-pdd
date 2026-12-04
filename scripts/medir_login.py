#!/usr/bin/env python3
"""Mide el tiempo de un login fallido con usuario existente e inexistente (brecha G3).
Uso: cargo build -p servidor && python3 scripts/medir_login.py"""
import json, os, statistics, subprocess, tempfile, time, urllib.error, urllib.request
from pathlib import Path

binario = Path(__file__).resolve().parent.parent / "target" / "debug" / "servidor"
URL = "http://127.0.0.1:18765/api/login"


def medir(usuario, n=30):
    tiempos = []
    for _ in range(n):
        req = urllib.request.Request(URL, data=json.dumps({"usuario": usuario, "clave": "mala"}).encode(),
                                     headers={"content-type": "application/json"})
        t0 = time.perf_counter()
        try:
            urllib.request.urlopen(req)
        except urllib.error.HTTPError as e:
            assert e.code == 401
        tiempos.append((time.perf_counter() - t0) * 1000)
    return statistics.median(tiempos)


with tempfile.TemporaryDirectory() as t:
    env = {**os.environ, "CAJA_BD": f"{t}/t.db", "CAJA_PUERTO": "18765"}
    s = subprocess.Popen([binario], env=env, stdout=subprocess.PIPE, text=True)
    s.stdout.readline()
    medir("no-existe", 1)  # calienta el hash señuelo
    print("Tiempo de respuesta de un login rechazado (401), mediana de 30 peticiones")
    print(f"  usuario inexistente : {medir('no-existe'):7.1f} ms")
    print(f"  usuario existente   : {medir('ana'):7.1f} ms")
    s.terminate()
    s.wait()
