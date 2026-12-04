# Fase 1 · pdd-plan — Decisiones tomadas antes de escribir código

Formato inspirado en la pestaña *Decisions* de PDD Kit: cada tarjeta plantea una pregunta,
las opciones y la elegida. Las propuso el agente de codificación (IA); el visto bueno
corresponde al desarrollador antes de integrar (ver `07-recibo.md`).

## Petición original
> Un monedero universitario ficticio (CajaCampus): los estudiantes inician sesión y se
> transfieren saldo; solo un administrador puede recargar. No se debe perder ni crear dinero.

| # | Pregunta | Opciones | Elegida y motivo |
|---|----------|----------|------------------|
| D1 | ¿Qué se prueba formalmente? | A: solo el login · B: login y núcleo contable | **B**. El dinero es la parte de mayor riesgo. |
| D2 | ¿De dónde sale la cuenta de origen? | A: del cuerpo de la petición · B: de las *claims* del token | **B**. El cliente no puede elegir a quién debitar. |
| D3 | ¿Se distingue "usuario inexistente" de "clave errónea"? | A: sí · B: no | **B**. Ambos dan `Unauthorized`; no se filtran usuarios. |
| D4 | ¿Cómo se representa el dinero? | A: decimales · B: enteros en céntimos con tope | **B**. Aritmética exacta y sin desbordamiento. |
| D5 | ¿Cómo se conecta el núcleo con SQLite? | A: probar solo el par de filas · B: probar sobre una copia de todo el libro, dentro de una transacción | **B**. La conservación se prueba sobre el total. Costo O(n), aceptable en la demo. |
| D6 | ¿Qué pasa con las precondiciones en la frontera? | A: `requires` en funciones públicas · B: sin `requires`; invariante de tipo y constructor verificado | **B**. El código no verificado que llama al núcleo no puede violar una precondición. |
| D7 | ¿Cuánto dura una sesión? | 1 hora · 24 horas | **1 hora**. Expirada cuando `ahora >= exp`. |
| D8 | ¿Quién puede recargar? | cualquiera · solo administrador | **Solo administrador**. |

## Decisión surgida durante `pdd-prove`

| # | Pregunta | Opciones | Elegida y motivo |
|---|----------|----------|------------------|
| D9 | La primera especificación del login la cumple un código inútil que siempre responde "fallo de sistema" (`logs/02-hueco-login-perezoso-verifica.txt`). ¿Cómo se cierra el hueco? | A: dejarlo y cubrirlo con tests · B: que el fallo de sistema solo pueda construirse a partir de un fallo real del backend (tipo asociado `Fallo`), y pasar el reloj como parámetro | **B**. Es un **refuerzo** del contrato: se añade L10 y se endurecen L6 y L9. |
