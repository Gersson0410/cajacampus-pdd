#!/usr/bin/env bash
# Verifica el núcleo con Verus. Requiere cargo-verus en el PATH (ver README).
set -euo pipefail
cd "$(dirname "$0")/.."
touch nucleo/src/lib.rs   # fuerza que Verus vuelva a comprobar el núcleo
cargo-verus verus verify -p nucleo -- --multiple-errors 20 "$@"
