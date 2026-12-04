"use strict";
const $ = (id) => document.getElementById(id);
let token = null; // solo en memoria

const soles = (c) => `S/ ${Math.floor(c / 100)}.${String(c % 100).padStart(2, "0")}`;

// Convierte "25.5" en 2550 sin usar coma flotante.
function aCentimos(texto) {
  const m = /^(\d{1,10})(?:[.,](\d{1,2}))?$/.exec(texto.trim());
  return m ? Number(m[1]) * 100 + Number((m[2] || "").padEnd(2, "0")) : null;
}

function avisar(texto, tipo) {
  const p = $("mensaje");
  p.textContent = texto;
  p.className = tipo;
  p.hidden = !texto;
}

async function api(ruta, cuerpo) {
  const cabeceras = { "content-type": "application/json" };
  if (token) cabeceras.authorization = `Bearer ${token}`;
  const r = await fetch(ruta, cuerpo
    ? { method: "POST", headers: cabeceras, body: JSON.stringify(cuerpo) }
    : { headers: cabeceras });
  const datos = await r.json().catch(() => ({}));
  if (!r.ok) throw new Error(`${datos.mensaje || "Error"} (${r.status} ${datos.codigo || ""})`);
  return datos;
}

function fila(valores, numerica) {
  const tr = document.createElement("tr");
  valores.forEach((v, i) => {
    const td = document.createElement("td");
    td.textContent = v;
    if (i === numerica) td.className = "num";
    tr.appendChild(td);
  });
  return tr;
}

function opciones(select, lista, yo) {
  const previo = select.value;
  select.replaceChildren(...lista.map((d) => new Option(d.id === yo ? `${d.nombre} (tu cuenta)` : d.nombre, d.id)));
  const otro = lista.find((d) => d.id !== yo);
  select.value = previo || (otro ? otro.id : "");
}

async function refrescar() {
  const { usuario, movimientos } = await api("/api/yo");
  const destinos = await api("/api/destinatarios");
  $("quien").textContent = `${usuario.nombre_visible} · ${usuario.rol}`;
  $("saldo").textContent = soles(usuario.saldo);
  opciones($("destino"), destinos, usuario.id);
  const filas = movimientos.map((m) => fila([m.tipo, m.origen || "—", m.destino, soles(m.monto)], 3));
  $("movimientos").replaceChildren(...(filas.length ? filas : [fila(["Sin movimientos", "", "", ""], 3)]));
  $("panel-admin").hidden = usuario.rol !== "admin";
  if (usuario.rol === "admin") {
    const { cuentas, total } = await api("/api/cuentas");
    $("total").textContent = soles(total);
    $("tabla-cuentas").replaceChildren(...cuentas.map((c) => fila([c.nombre_visible, c.rol, soles(c.saldo)], 2)));
    opciones($("rec-destino"), destinos, usuario.id);
  }
}

function mostrar(conSesion) {
  $("vista-login").hidden = conSesion;
  $("vista-panel").hidden = !conSesion;
  $("barra-sesion").hidden = !conSesion;
}

$("form-login").addEventListener("submit", async (ev) => {
  ev.preventDefault();
  try {
    const s = await api("/api/login", { usuario: $("usuario").value, clave: $("clave").value });
    token = s.token;
    $("clave").value = "";
    $("destino").replaceChildren();
    $("rec-destino").replaceChildren();
    await refrescar();
    mostrar(true);
    avisar("Sesión iniciada", "bien");
  } catch (e) {
    avisar(e.message, "mal");
  }
});

async function operar(ruta, idDestino, idMonto, exito) {
  const monto = aCentimos($(idMonto).value);
  if (monto === null) return avisar("Escribe un monto válido, por ejemplo 25.00", "mal");
  try {
    await api(ruta, { destino_id: Number($(idDestino).value), monto_centimos: monto });
    $(idMonto).value = "";
    await refrescar();
    avisar(exito, "bien");
  } catch (e) {
    await refrescar().catch(() => {});
    avisar(`Rechazado: ${e.message}`, "mal");
  }
}

$("form-transferir").addEventListener("submit", (ev) => {
  ev.preventDefault();
  operar("/api/transferencias", "destino", "monto", "Transferencia realizada");
});
$("form-recargar").addEventListener("submit", (ev) => {
  ev.preventDefault();
  operar("/api/recargas", "rec-destino", "rec-monto", "Recarga realizada");
});
$("salir").addEventListener("click", () => {
  token = null;
  document.querySelectorAll("form").forEach((f) => f.reset());
  avisar("", "");
  mostrar(false);
});
