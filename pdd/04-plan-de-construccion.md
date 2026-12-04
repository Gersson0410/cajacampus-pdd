# Plan de construcción (grafo de tareas)

```mermaid
graph TD
  T1[T1 Especificación Verus con cuerpos pendientes] --> T2[T2 Línea base ingenua contra la especificación]
  T1 --> T3[T3 Probar login_flow]
  T1 --> T4[T4 Probar libro: new, transfer, deposit]
  T3 --> T5[T5 Capa confiable y API Axum + SQLite]
  T4 --> T5
  T5 --> T6[T6 Pruebas de la frontera y de extremo a extremo]
  T5 --> T7[T7 Interfaz web]
  T4 --> T8[T8 Comprobación por mutación]
  T6 --> T9[T9 Revisión de brechas]
  T7 --> T9
  T8 --> T9
  T9 --> T10[T10 pdd-ship: CI y recibo de verificación]
```

Regla de trabajo (tomada de PDD Kit): si una prueba no pasa, se corrige el código o la
prueba auxiliar. **No se debilita un contrato aprobado** sin registrarlo como decisión.
