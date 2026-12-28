#!/usr/bin/env bash
# Script tests-pdfium.sh — joue les tests `#[ignore]` de `qr_decode.rs` qui lisent un PDF avec pdfium (#2144).
# La bibliothèque est celle de l'image : version et empreinte se lisent dans le `Dockerfile`. Lancé par le job
# `backend` de la CI ; lançable seul, depuis n'importe où.
#
#   scripts/tests-pdfium.sh               télécharge l'archive, contrôle son empreinte, joue les tests
#   KESH_PDFIUM_TGZ=<archive> scripts/…   la même archive, déjà téléchargée
#
# Un test renommé ferait un « 0 passed » vert : le script exige que chaque test nommé ait passé. Un test neuf
# dont l'`#[ignore]` nomme libpdfium et qui manque à la liste fait échouer le script.

set -euo pipefail

# Résolu avant de changer de dossier.
FOURNIE=${KESH_PDFIUM_TGZ:+$(realpath "$KESH_PDFIUM_TGZ")}
cd "$(dirname "$0")/.."
TESTS=(t17_texte_du_pdf_du_portail_propose_de_bout_en_bout t17b_la_piece_de_portail_des_e2e_se_lit
  decode_spc_from_pdf_single_page t4_pdfium_scans_synthetiques
  t4_pdfium_page_de_3000_sur_1000_rendue_sans_deformation)
# Un banc de mesure, joué à la main en `--release`.
EXEMPTES=(banc_cout)

DECLARES=$(awk '/#\[ignore = ".*libpdfium/ { vu = 1; next }
  vu && match($0, /fn [a-z0-9_]+/) { print substr($0, RSTART + 3, RLENGTH - 3); vu = 0 }' crates/kesh-api/src/qr_decode.rs | sort)
if ! diff <(printf '%s\n' "$DECLARES") <(printf '%s\n' "${TESTS[@]}" "${EXEMPTES[@]}" | sort) >&2; then
  echo "les tests ignorés qui nomment libpdfium (<) et la liste de ce script (>) diffèrent" >&2
  exit 1
fi

arg() { sed -n "s/^ARG $1=//p" Dockerfile; }
VERSION=$(arg PDFIUM_RELEASE)
EMPREINTE=$(arg PDFIUM_SHA256)
[ -n "$VERSION" ] && [ -n "$EMPREINTE" ] || { echo "version ou empreinte de pdfium absente du Dockerfile" >&2; exit 2; }

DOSSIER=$(mktemp -d)
trap 'rm -rf "$DOSSIER"' EXIT
ARCHIVE=${FOURNIE:-$DOSSIER/pdfium.tgz}
if [ -z "$FOURNIE" ]; then
  curl -fsSL --retry 3 --retry-all-errors --connect-timeout 20 --max-time 120 -o "$ARCHIVE" \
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
