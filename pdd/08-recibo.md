# Fase 3 · pdd-ship — Recibo de verificación

Generado por `scripts/recibo.py` el 2026-12-04 07:53 sobre el commit `3744326`.

## Resultado de las comprobaciones

| Comprobación | Resultado |
|---|---|
| Verus 0.2026.11.29.f823b28 sobre `nucleo` | 20 verificadas, 0 errores |
| Mutación | 26 mutantes, 26 rechazados, 0 supervivientes |
| `cargo test -p servidor` | 17 pruebas aprobadas |
| Navegador (`e2e/test_e2e.py`) | 7 pasos aprobados |

## Requisitos

| Req. | Requisito | Etiqueta | Respaldo |
|---|---|---|---|
| R1 | Solo se obtiene sesión con la contraseña correcta. | ✅ Verificado formalmente | L1, L2, L4, L5, L7 |
| R2 | Solo las cuentas de administrador obtienen sesión de administrador. | ✅ Verificado formalmente | L3 |
| R3 | A quien tiene la clave correcta no se le rechaza (salvo fallo real del sistema). | ✅ Verificado formalmente | L6, L10 |
| R4 | El token entregado corresponde a esas *claims* y vence en 1 hora. | ✅ Verificado formalmente | L8, L9 |
| R5 | Nadie debita una cuenta que no es suya, ni con sesión vencida. | ✅ Verificado formalmente | T3, T4, T5 (origen = `claims.user_id`) |
| R6 | Un saldo nunca queda negativo ni supera el tope. | ✅ Verificado formalmente | T4, T6, P6 |
| R7 | Una transferencia no crea ni destruye dinero. | ✅ Verificado formalmente | T2, T4, T5 |
| R8 | Una operación rechazada no cambia nada. | ✅ Verificado formalmente | T1, P1 |
| R9 | Una transferencia válida se ejecuta. | ✅ Verificado formalmente | T7 |
| R10 | Solo un administrador recarga, y el total sube exactamente lo recargado. | ✅ Verificado formalmente | P2, P3, P4, P5, P7 |
| R11 | El núcleo no acepta un libro mal formado (ids repetidos o saldos fuera de rango). | ✅ Verificado formalmente | N1, N2 |
| E1 | bcrypt compara bien las contraseñas. | 🧪 Comprobado empíricamente | `confianza::bcrypt_*` |
| E2 | La base de datos devuelve la fila guardada. | 🧪 Comprobado empíricamente | `confianza::find_user_*` |
| E3 | Un token alterado, vencido o firmado con otra clave se rechaza. | 🧪 Comprobado empíricamente | `confianza::token_*` |
| E4 | Los cambios se guardan completos y atómicos, también con peticiones simultáneas. | 🧪 Comprobado empíricamente | `api::transferencias_concurrentes_*` |
| E5 | Códigos HTTP correctos y el cliente no puede imponer la cuenta de origen. | 🧪 Comprobado empíricamente | `api::*` |
| E6 | La interfaz web permite iniciar sesión, transferir y recargar. | 🧪 Comprobado empíricamente | `e2e/test_e2e.py` (navegador) |

## Visto bueno del desarrollador (pendiente)

- [ ] Revisé las decisiones D1–D9.
- [ ] Revisé la especificación (`ensures`) y acepto que dice lo que quiero.
- [ ] Revisé y acepto la frontera confiable.
- [ ] Acepto las brechas abiertas G4–G6.
