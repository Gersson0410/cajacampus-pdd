# Fase 1 · pdd-plan — Tarjetas de confianza (frontera confiable)

Código que la prueba **asume** correcto. Cada pieza lleva una prueba planificada.

| Pieza | Qué se asume | Prueba planificada (Dado / Cuando / Entonces) |
|-------|--------------|-----------------------------------------------|
| `find_user` | Devuelve la fila guardada para ese nombre, o ninguna. | Dado un usuario sembrado, cuando se busca, entonces se devuelve su fila; dado un nombre inexistente, ninguna. |
| `check_password` | `Ok(v)` solo si el hash es legible, y `v` es el veredicto de bcrypt. | Dado un hash válido, la clave correcta da `true` y otra `false`; dado un hash corrupto, error. |
| `simular_comprobacion` | Tarda lo mismo que una comprobación real (sin contrato formal). | Medición de tiempos (`scripts/medir_login.py`). |
| `sign_token` | El token firmado corresponde a las *claims* recibidas. | Dadas unas claims, cuando se firman y se verifican, entonces son iguales. |
| `verify_token` | Solo acepta tokens propios, íntegros y vigentes. | Dado un token alterado, de otra clave o vencido, entonces se rechaza. |
| Reloj | La hora que el servidor pasa al núcleo (`ahora`) es correcta. | Revisión manual. |
| Capa SQLite | Carga todas las cuentas y guarda todos los cambios en una sola transacción. | Dadas 200 transferencias simultáneas, entonces el total no cambia. |
| Manejadores HTTP | Pasan los campos sin modificarlos y toman el origen del token. | Dado un cuerpo con `origen_id` ajeno, entonces se ignora. |

Además se asume correcta la cadena de herramientas: Verus, `vstd`, el compilador de Rust y Z3.

**Fuera del alcance de la prueba:** tiempo de respuesta, terminación de las operaciones,
límite de intentos de login, seguridad del transporte (TLS) y requisitos no escritos.
