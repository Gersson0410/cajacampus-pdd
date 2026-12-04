# Comprobación por mutación

Generado por `scripts/mutacion.py`. Un defecto plantado por cada cláusula `ensures`.

**26 mutantes · 26 rechazados · 24 señalando su cláusula objetivo · 0 supervivientes**

| Cláusula | Defecto plantado | Resultado | Cláusulas que fallan |
|---|---|---|---|
| L1 | Acepta la clave vacía | rechazado en su cláusula | L1 |
| L2 | Ignora una clave errónea | rechazado en su cláusula | L2, L5 |
| L3 | Todos reciben rol administrador | rechazado en su cláusula | L3 |
| L4 | Respuesta distinta para usuario inexistente | rechazado en su cláusula | L4 |
| L5 | Respuesta distinta para clave errónea | rechazado en su cláusula | L5 |
| L6 | Rechaza a quien tiene la clave correcta | rechazado en su cláusula | L6 |
| L7 | Oculta un hash ilegible como clave errónea | rechazado en su cláusula | L7 |
| L8 | Entrega claims distintas a las firmadas | rechazado en su cláusula | L3, L8 |
| L9 | Sesión que nunca vence | rechazado en su cláusula | L9 |
| L10 | Culpa al reloj sin motivo | rechazado en su cláusula | L10 |
| N1 | Pierde todas las cuentas al cargar | rechazado en su cláusula | N1 |
| N2 | Rechaza libros válidos grandes | rechazado en su cláusula | N2 |
| T1 | Un rechazo vacía la cuenta de origen | rechazado en su cláusula | T1, T2 |
| T2 | Permite transferirse a uno mismo (crea dinero) | rechazado en su cláusula | T2, T3, T4 |
| T3 | No comprueba la expiración de la sesión | rechazado en su cláusula | T3 |
| T4 | Abona al destino sin debitar al origen | rechazado en su cláusula | T2, T4 |
| T5 | Toca la cuenta de un tercero | rechazado en su cláusula | T2, T5 |
| T6 | No respeta el saldo máximo | rechazado antes (invariante o aserción) | — |
| T7 | Rechaza transferencias válidas | rechazado en su cláusula | T7 |
| P1 | Un rechazo vacía la cuenta de destino | rechazado en su cláusula | P1 |
| P2 | Cualquiera puede recargar | rechazado en su cláusula | P2, P5 |
| P3 | La recarga no suma el monto | rechazado en su cláusula | P3, P4 |
| P4 | La recarga cae en la cuenta del administrador | rechazado en su cláusula | P4, P7 |
| P5 | Respuesta equivocada para quien no es administrador | rechazado en su cláusula | P5 |
| P6 | El tope pasa a ser el máximo de u64 | rechazado antes (invariante o aserción) | — |
| P7 | Rechaza recargas válidas | rechazado en su cláusula | P7 |
