#!/usr/bin/env bash
# Script tests-pdfium.sh — joue les tests `#[ignore]` de `qr_decode.rs` qui lisent un PDF avec pdfium (#2144).
# La bibliothèque est celle de l'image : version et empreinte se lisent dans le `Dockerfile`. Lancé par le job
# `backend` de la CI ; lançable seul, depuis n'importe où.
#
#   scripts/tests-pdfium.sh               télécharge l'archive, contrôle son empreinte, joue les tests
#   KESH_PDFIUM_TGZ=<archive> scripts/…   la même archive, déjà téléchargée
#
# Un test renommé ferait un « 0 passed » vert : le script exige que chaque test nommé ait passé.

set -euo pipefail

cd "$(dirname "$0")/.."
TESTS=(t17_texte_du_pdf_du_portail_propose_de_bout_en_bout t17b_la_piece_de_portail_des_e2e_se_lit
  decode_spc_from_pdf_single_page t4_pdfium_scans_synthetiques)

arg() { sed -n "s/^ARG $1=//p" Dockerfile; }
VERSION=$(arg PDFIUM_RELEASE)
EMPREINTE=$(arg PDFIUM_SHA256)
[ -n "$VERSION" ] && [ -n "$EMPREINTE" ] || { echo "version ou empreinte de pdfium absente du Dockerfile" >&2; exit 2; }

DOSSIER=$(mktemp -d)
trap 'rm -rf "$DOSSIER"' EXIT
ARCHIVE=${KESH_PDFIUM_TGZ:-$DOSSIER/pdfium.tgz}
if [ -z "${KESH_PDFIUM_TGZ:-}" ]; then
  curl -fsSL --retry 3 -o "$ARCHIVE" \
    "https://github.com/bblanchon/pdfium-binaries/releases/download/${VERSION//\//%2F}/pdfium-linux-x64.tgz"
fi
echo "$EMPREINTE  $ARCHIVE" | sha256sum -c - >&2
tar -xzf "$ARCHIVE" -C "$DOSSIER" lib/libpdfium.so

# `--workspace --lib` : les fonctionnalités du `cargo test --workspace` de la CI, donc rien à recompiler.
LD_LIBRARY_PATH="$DOSSIER/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" \
  cargo test --workspace --lib -- --ignored --test-threads=1 "${TESTS[@]}" | tee "$DOSSIER/sortie.txt"
for t in "${TESTS[@]}"; do
  grep -qE "^test qr_decode::tests::$t \.\.\. ok$" "$DOSSIER/sortie.txt" \
    || { echo "test non joué ou non passé : $t" >&2; exit 1; }
done
