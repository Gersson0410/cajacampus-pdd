# CajaCampus — demostración del ciclo Proof-Driven Development (PDD)

Monedero universitario **ficticio** (aplicación web en Rust) desarrollado con el ciclo
`pdd-plan → pdd-prove → pdd-ship` que describe Microsoft Research en
[Formally verifying agent-written full-stack web apps with PDD Kit](https://www.microsoft.com/en-us/research/blog/formally-verifying-agent-written-full-stack-web-apps-with-pdd-kit/).

> **Alcance honesto.** PDD Kit está en vista previa limitada dentro de Chopin (GitHub Next) y
> no se pudo instalar. Este repositorio **reproduce su método a mano** con el mismo
> verificador, [Verus](https://github.com/verus-lang/verus). El código, la especificación y las
> pruebas los escribió un agente de IA y los comprueba Verus.

## Resultados

| Comprobación | Resultado |
|---|---|
| Verificación formal del núcleo (Verus 0.2026.11.29) | 20 verificadas, 0 errores (≈ 1,7 s en 2 vCPU) |
| Cláusulas `ensures` | 26, que cubren 11 requisitos |
| Comprobación por mutación | 26 mutantes, 26 rechazados (24 en su cláusula, 2 antes, en una aserción) |
| Pruebas de frontera y API | 17 aprobadas |
| Prueba en navegador | 7 pasos aprobados |
| Línea base sin PDD | pasa sus pruebas felices; Verus la rechaza (T2, T3, T6) |

## Arquitectura

```mermaid
graph LR
  UI[Interfaz web<br/>empírico] --> API[API Axum<br/>confiable]
  API --> N[[nucleo<br/>VERIFICADO con Verus]]
  N -. trait AuthBackend .-> C[SQLite · bcrypt · JWT<br/>confiable]
  API --> D[(SQLite)]
```

| Carpeta | Contenido |
|---|---|
| `nucleo/` | Especificación, implementación y pruebas matemáticas (login y libro de saldos) |
| `servidor/` | API, frontera confiable, interfaz web y sus pruebas |
| `linea_base/` | Transferencia ingenua, con defectos a propósito |
| `pdd/` | Artefactos del ciclo: decisiones, intención, confianza, plan, bitácora, mutación, brechas, recibo y registros |
| `scripts/` | `verificar.sh`, `mutacion.py`, `recibo.py`, `medir_login.py` |
| `e2e/` | Prueba en navegador (Playwright) |

## Cómo ejecutarlo (Linux x86-64 o WSL)

1. Instalar [rustup](https://rustup.rs) y luego `rustup toolchain install 1.100.0`.
2. Descargar Verus `0.2026.11.29.f823b28` desde sus
   [releases](https://github.com/verus-lang/verus/releases), descomprimirlo y añadir la carpeta al `PATH`.
3. Ejecutar:

```bash
./scripts/verificar.sh                  # verificación formal
cargo run -p servidor                   # aplicación en http://127.0.0.1:8080
cargo test -p servidor                  # pruebas de la frontera y de la API
cargo test -p linea_base                # la línea base "pasa"...
cargo verus verify -p linea_base        # ...pero Verus la rechaza
python3 scripts/mutacion.py             # comprobación por mutación
pip install playwright && playwright install chromium
cargo build -p servidor && python3 e2e/test_e2e.py
python3 scripts/recibo.py               # ejecuta todo y genera pdd/08-recibo.md
```

Solo para ejecutar la aplicación (sin verificar) basta Rust.

## Usuarios de demostración (datos ficticios)

| Usuario | Clave de prueba | Rol | Saldo inicial |
|---|---|---|---|
| `ana` | `ana-demo-2026` | estudiante | S/ 150.00 |
| `luis` | `luis-demo-2026` | estudiante | S/ 50.00 |
| `rosa` | `rosa-demo-2026` | estudiante | S/ 0.00 |
| `tesoreria` | `tesoreria-demo-2026` | administrador | S/ 0.00 |

El servidor escucha solo en `127.0.0.1`. No está pensado para producción (ver brechas
abiertas en `pdd/07-revision-de-brechas.md`).

## Video demostrativo

[`video/demo-cajacampus-pdd.mp4`](video/demo-cajacampus-pdd.mp4)

## Autor

Gersson André Huichi Santander — Escuela Profesional de Ingeniería de Sistemas, UNSA (Arequipa), 2026.
