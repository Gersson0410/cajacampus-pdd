# Revisión de brechas (fase pdd-prove)

Después de verificar, se comparó plan, especificación, código y resultados buscando
requisitos sin cubrir. En PDD Kit esta revisión la hace un LLM verificador aparte; aquí la
hizo **el mismo agente que escribió el código**, lo que la vuelve menos independiente.

| # | Brecha encontrada | Cómo se detectó | Estado | Evidencia |
|---|-------------------|-----------------|--------|-----------|
| G1 | La especificación v1 aceptaba un login que nunca daba sesión. | Sonda con implementación perezosa | **Cerrada** (D9) | `logs/02`, `logs/03` |
| G2 | bcrypt solo usa 72 bytes: se aceptaba una clave con cualquier sufijo. | Prueba de la frontera confiable | **Cerrada** | `logs/09` |
| G3 | Un usuario inexistente respondía mucho antes que uno existente (1,3 ms frente a 62,7 ms), lo que permitía enumerar usuarios pese a D3. | Medición de tiempos | **Cerrada** (62,4 ms frente a 62,0 ms); fuera del alcance de la prueba | `logs/12`, `logs/13` |
| G4 | El rol viaja en el token: si se degrada a un administrador, conserva el rol hasta que venza (máx. 1 h). | Lectura de la especificación | Abierta, aceptada | — |
| G5 | No hay límite de intentos de login. | Lectura del plan | Abierta, fuera de alcance | — |
| G6 | La prueba no cubre que el servidor guarde todas las cuentas ni la atomicidad en SQLite. | Revisión de la frontera | Cubierta solo empíricamente (E4) | `api::transferencias_concurrentes_conservan_el_total` |
