# Fase 1 · pdd-plan — Artefacto de intención

Cada requisito en lenguaje llano se enlaza con las cláusulas `ensures` (Verus) que lo
formalizan o con las pruebas que lo comprueban empíricamente.

## Requisitos formalizables

| Req. | En palabras del solicitante | Cláusulas formales |
|------|-----------------------------|--------------------|
| R1 | Solo se obtiene sesión con la contraseña correcta. | L1, L2, L4, L5, L7 |
| R2 | Solo las cuentas de administrador obtienen sesión de administrador. | L3 |
| R3 | A quien tiene la clave correcta no se le rechaza (salvo fallo real del sistema). | L6, L10 |
| R4 | El token entregado corresponde a esas *claims* y vence en 1 hora. | L8, L9 |
| R5 | Nadie debita una cuenta que no es suya, ni con sesión vencida. | T3, T4, T5 (origen = `claims.user_id`) |
| R6 | Un saldo nunca queda negativo ni supera el tope. | T4, T6, P6 |
| R7 | Una transferencia no crea ni destruye dinero. | T2, T4, T5 |
| R8 | Una operación rechazada no cambia nada. | T1, P1 |
| R9 | Una transferencia válida se ejecuta. | T7 |
| R10 | Solo un administrador recarga, y el total sube exactamente lo recargado. | P2, P3, P4, P5, P7 |
| R11 | El núcleo no acepta un libro mal formado (ids repetidos o saldos fuera de rango). | N1, N2 |

## Requisitos que quedan en verificación empírica

| Req. | Requisito | Comprobación |
|------|-----------|--------------|
| E1 | bcrypt compara bien las contraseñas. | `confianza::bcrypt_*` |
| E2 | La base de datos devuelve la fila guardada. | `confianza::find_user_*` |
| E3 | Un token alterado, vencido o firmado con otra clave se rechaza. | `confianza::token_*` |
| E4 | Los cambios se guardan completos y atómicos, también con peticiones simultáneas. | `api::transferencias_concurrentes_*` |
| E5 | Códigos HTTP correctos y el cliente no puede imponer la cuenta de origen. | `api::*` |
| E6 | La interfaz web permite iniciar sesión, transferir y recargar. | `e2e/test_e2e.py` (navegador) |
