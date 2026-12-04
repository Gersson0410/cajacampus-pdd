# Fase 2 · pdd-prove — Bitácora del ciclo agente ↔ verificador

Cada fila corresponde a una ejecución real de Verus 0.2026.11.29.f823b28.

| Paso | Cambio | Resultado | Evidencia |
|------|--------|-----------|-----------|
| 0 | Especificación v1 con cuerpos pendientes | 8 verificadas, 4 funciones con error | `logs/01-…` |
| 0b | Sonda: login que nunca da sesión, contra la especificación v1 | **Verifica** (4 verificadas, 0 errores): hueco en la especificación | `logs/02-…`, `evidencia/login_v1_perezoso.rs` |
| 0c | Contrato reforzado (D9) y nueva sonda perezosa | Rechazada | `logs/03-…`, `evidencia/login_v2_perezoso.rs` |
| 1 | Implementación de `flujo_login` y del libro | El login pasa; el libro es rechazado: mutar el campo con `Vec::set` choca con el invariante de tipo (`no_unwind`) | `logs/04-…` |
| 2 | Se anota `no_unwind` en las funciones | Mismo error | — |
| 3 | Asignación por índice `cuentas[i] = …` | 16 verificadas, 2 errores: el invariante de tipo puede no cumplirse | `logs/05-…` |
| 4 | Actualizar una copia, probar sus propiedades y reconstruir el `Libro` | **20 verificadas, 0 errores** | `logs/06-…` |

En ningún paso se debilitó un contrato. El único cambio de especificación (D9) la hizo más estricta.

## Después de la revisión de brechas

| Paso | Cambio | Resultado | Evidencia |
|------|--------|-----------|-----------|
| 5 | G2: límite de 72 bytes en la envoltura de bcrypt | La prueba que fallaba pasa | `logs/09` |
| 6 | Mutación de las 26 cláusulas | 26 rechazados, 0 supervivientes | `logs/10` |
| 7 | G3: `simular_comprobacion` cuando el usuario no existe | Se vuelve a verificar (20/0) y se repite la mutación | `logs/12`, `logs/13`, `logs/14` |
