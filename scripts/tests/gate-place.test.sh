#!/usr/bin/env bash
# gate-place.test.sh — éprouve `scripts/gate-place.sh` sans jamais toucher au vrai
# `docker` ni à un vrai serveur MariaDB, sur le poste comme en CI.
#
# Injections (celles du script) :
#   KESH_DOCKER   un `docker` factice : `ps` rend les conteneurs listés dans
#                 `$ETAT/en-marche`, `port` le port écrit dans `$ETAT/port-<conteneur>`,
#                 toute autre sous-commande échoue bruyamment (code 97) ;
#   KESH_FLOCK    un `flock` factice : il retrouve le fichier du descripteur reçu
#                 (`/proc/$$/fd/N`) et refuse le verrou d'une place dont le nom figure
#                 dans `$ETAT/occupees` ; le guichet est toujours accordé ;
#   KESH_MEMINFO  un `/proc/meminfo` écrit par le cas ;
#   KESH_SLEEP    une pause factice, qui compte ses appels et peut, à la Nᵉ, libérer
#                 les places ou relever la mémoire — l'attente se teste sans attendre.
#
# Un seul cas emploie le vrai `flock` (util-linux), pour éprouver la sémantique réelle
# du verrou tenu par la commande ; il est sauté, en le disant, sans `flock`.
#
# Lançable seul : `bash scripts/tests/gate-place.test.sh`.

set -euo pipefail

SCRIPTS_DIR="$(cd "$(dirname "$0")/.." && pwd)"
SCRIPT="$SCRIPTS_DIR/gate-place.sh"
[ -f "$SCRIPT" ] || { echo "gate-place.sh introuvable : $SCRIPT" >&2; exit 2; }

WORK=$(mktemp -d "${TMPDIR:-/tmp}/gate-place-test.XXXXXX")
trap 'rm -rf "$WORK"' EXIT

# Rien de l'environnement de l'appelant ne doit atteindre le script.
unset KESH_GATE_PLACES KESH_GATE_LOCK_DIR KESH_GATE_MEM_MIN_MIO KESH_GATE_PAUSE \
  KESH_GATE_ATTENTE_MAX KESH_DB_CONTAINER KESH_DB_PORT KESH_GATE_PLACE \
  KESH_DOCKER KESH_FLOCK KESH_MEMINFO KESH_SLEEP

ECHECS=0
CAS=0
fail() { echo "    ✗ $*"; ECHECS=$((ECHECS + 1)); }
ok()   { echo "    ✓ $*"; }

BIN="$WORK/bin"
mkdir -p "$BIN"

cat > "$BIN/docker" <<'FACTICE'
#!/usr/bin/env bash
echo "docker $*" >> "$ETAT/journal"
case "${1:-}" in
  ps)
    nom=; for a in "$@"; do case "$a" in name=*) nom=${a#name=^}; nom=${nom%\$};; esac; done
    grep -qxF -- "$nom" "$ETAT/en-marche" 2>/dev/null && echo "$nom"
    exit 0 ;;
  port)
    [ -f "$ETAT/port-$2" ] || exit 1
    echo "127.0.0.1:$(cat "$ETAT/port-$2")"; exit 0 ;;
  *) echo "docker factice : sous-commande imprévue « $* »" >&2; exit 97 ;;
esac
FACTICE

cat > "$BIN/flock" <<'FACTICE'
#!/usr/bin/env bash
fd=${!#}
cible=$(readlink "/proc/$$/fd/$fd")
nom=$(basename "$cible")
echo "flock $* -> $nom" >> "$ETAT/journal"
case "$nom" in
  kesh-gate-guichet.lock) exit 0 ;;
  kesh-gate-place-*.lock)
    c=${nom#kesh-gate-place-}; c=${c%.lock}
    grep -qxF -- "$c" "$ETAT/occupees" 2>/dev/null && exit 1
    exit 0 ;;
  *) echo "flock factice : verrou imprévu « $cible »" >&2; exit 97 ;;
esac
FACTICE

cat > "$BIN/sleep" <<'FACTICE'
#!/usr/bin/env bash
n=$(( $(cat "$ETAT/pauses" 2>/dev/null || echo 0) + 1 ))
echo "$n" > "$ETAT/pauses"
if [ -n "${STUB_LIBERER_A:-}" ] && [ "$n" -ge "$STUB_LIBERER_A" ]; then : > "$ETAT/occupees"; fi
if [ -n "${STUB_MEMOIRE_A:-}" ] && [ "$n" -ge "$STUB_MEMOIRE_A" ]; then
  echo "MemAvailable:   16777216 kB" > "$ETAT/meminfo"
fi
[ "$n" -lt 50 ] || { echo "sleep factice : boucle sans fin" >&2; exit 98; }
FACTICE
chmod +x "$BIN"/*

# Commande lancée par le script : elle rend ce qu'elle reçoit.
MONTRE='echo "C=$KESH_DB_CONTAINER P=$KESH_DB_PORT R=$KESH_GATE_PLACE"'

# nouveau_cas <titre> : un état neuf, une seule place en marche (kesh-mariadb-dev),
# libre, 16 Gio disponibles.
nouveau_cas() {
  CAS=$((CAS + 1))
  echo "  cas $CAS — $1"
  ETAT="$WORK/cas-$CAS"
  mkdir -p "$ETAT/verrous"
  echo kesh-mariadb-dev > "$ETAT/en-marche"
  : > "$ETAT/occupees"
  : > "$ETAT/journal"
  echo "MemAvailable:   16777216 kB" > "$ETAT/meminfo"
  export ETAT
}

# lance [VAR=val…] -- <commande…> : exécute le script, remplit SORTIE, ERREUR, CODE.
lance() {
  local env_cas=()
  while [ "$1" != -- ]; do env_cas+=("$1"); shift; done
  shift
  set +e
  env KESH_DOCKER="$BIN/docker" KESH_FLOCK="$BIN/flock" KESH_SLEEP="$BIN/sleep" \
    KESH_MEMINFO="$ETAT/meminfo" KESH_GATE_LOCK_DIR="$ETAT/verrous" \
    ${env_cas[@]+"${env_cas[@]}"} \
    bash "$SCRIPT" "$@" > "$ETAT/out" 2> "$ETAT/err"
  CODE=$?
  set -e
  SORTIE=$(cat "$ETAT/out")
  ERREUR=$(cat "$ETAT/err")
}

attendu() { # attendu <code> <sortie exacte | -> <libellé>
  if [ "$CODE" = "$1" ] && { [ "$2" = - ] || [ "$SORTIE" = "$2" ]; }; then
    ok "$3"
  else
    fail "$3 — code $CODE (attendu $1), sortie « $SORTIE », erreur « $ERREUR »"
  fi
}

echo "gate-place.test.sh"

nouveau_cas "--help"
lance -- --help
[ "$CODE" = 0 ] && grep -q KESH_GATE_PLACES <<<"$SORTIE" && grep -q 'KESH_DB_PORT' <<<"$SORTIE" \
  && ok "aide affichée, code 0" || fail "aide : code $CODE"

nouveau_cas "sans commande"
lance --
attendu 2 - "refus, code 2"

nouveau_cas "option inconnue"
lance -- --vite true
attendu 2 - "refus, code 2"

nouveau_cas "défaut : le service du dépôt"
lance -- sh -c "$MONTRE"
attendu 0 "C=kesh-mariadb-dev P=3306 R=1" "kesh-mariadb-dev, port 3306, place 1"

nouveau_cas "deux places, la première prise"
printf 'dev-a\ndev-b\n' > "$ETAT/en-marche"
echo dev-a > "$ETAT/occupees"
lance KESH_GATE_PLACES="dev-a:3401 dev-b:3402" -- sh -c "$MONTRE"
attendu 0 "C=dev-b P=3402 R=2" "la seconde, avec son port"

nouveau_cas "liste à virgules, port lu par docker port"
printf 'dev-a\ndev-b\n' > "$ETAT/en-marche"
echo 3499 > "$ETAT/port-dev-a"
lance KESH_GATE_PLACES="dev-a,dev-b:3402" -- sh -c "$MONTRE"
attendu 0 "C=dev-a P=3499 R=1" "port de dev-a lu par docker port"

nouveau_cas "place arrêtée sautée"
echo dev-b > "$ETAT/en-marche"
lance KESH_GATE_PLACES="dev-a:3401 dev-b:3402" -- sh -c "$MONTRE"
attendu 0 "C=dev-b P=3402 R=2" "dev-a arrêtée, dev-b prise"
grep -q 'kesh-gate-place-dev-a.lock' "$ETAT/journal" \
  && fail "le verrou d'une place arrêtée a été demandé" || ok "aucun verrou demandé pour dev-a"

nouveau_cas "aucune place en marche"
: > "$ETAT/en-marche"
lance KESH_GATE_PLACES="dev-a:3401 dev-b:3402" -- true
attendu 3 - "refus, code 3"

nouveau_cas "port introuvable : place sautée"
printf 'dev-a\ndev-b\n' > "$ETAT/en-marche"
lance KESH_GATE_PLACES="dev-a dev-b:3402" -- sh -c "$MONTRE"
attendu 0 "C=dev-b P=3402 R=2" "dev-a sans port, dev-b prise"

nouveau_cas "configuration refusée"
for mauvais in "dev-a:34x" "-dev:3306" "a;b:3306"; do
  lance KESH_GATE_PLACES="$mauvais" -- true
  attendu 2 - "« $mauvais » refusé"
done
lance KESH_GATE_PAUSE=abc -- true
attendu 2 - "KESH_GATE_PAUSE non entier refusé"
lance KESH_GATE_LOCK_DIR="$ETAT/absent" -- true
attendu 2 - "dossier de verrous absent refusé"

nouveau_cas "toutes prises, puis libérées : attente polie"
printf 'dev-a\ndev-b\n' > "$ETAT/en-marche"
printf 'dev-a\ndev-b\n' > "$ETAT/occupees"
lance STUB_LIBERER_A=3 KESH_GATE_PLACES="dev-a:3401 dev-b:3402" -- sh -c "$MONTRE"
attendu 0 "C=dev-a P=3401 R=1" "dev-a prise après l'attente"
[ "$(cat "$ETAT/pauses")" = 3 ] && ok "trois pauses" || fail "pauses : $(cat "$ETAT/pauses")"
[ "$(grep -c 'attente —' <<<"$ERREUR")" = 1 ] && ok "l'attente n'est dite qu'une fois" \
  || fail "messages d'attente : « $ERREUR »"

nouveau_cas "plancher de mémoire"
echo "MemAvailable:    4194304 kB" > "$ETAT/meminfo"
lance STUB_MEMOIRE_A=2 -- sh -c "$MONTRE"
attendu 0 "C=kesh-mariadb-dev P=3306 R=1" "lancé une fois la mémoire revenue"
grep -q 'mémoire disponible' <<<"$ERREUR" && ok "la raison de l'attente est dite" || fail "erreur : « $ERREUR »"
[ "$(grep -c 'kesh-gate-place-' "$ETAT/journal")" = 1 ] \
  && ok "aucune place demandée sous le plancher" || fail "verrous demandés : $(grep -c 'kesh-gate-place-' "$ETAT/journal")"

nouveau_cas "plancher désactivé, meminfo illisible"
lance KESH_GATE_MEM_MIN_MIO=0 KESH_MEMINFO="$ETAT/absent" -- sh -c "$MONTRE"
attendu 0 "C=kesh-mariadb-dev P=3306 R=1" "lancé sans lire la mémoire"

nouveau_cas "attente dépassée"
echo kesh-mariadb-dev > "$ETAT/occupees"
lance KESH_SLEEP=sleep KESH_GATE_PAUSE=1 KESH_GATE_ATTENTE_MAX=1 -- true
attendu 75 - "code 75"

nouveau_cas "code de la commande rendu"
lance -- sh -c 'exit 7'
attendu 7 "" "code 7"

nouveau_cas "la commande tient le verrou de sa place, pas le guichet"
lance -- sh -c 'ls -l /proc/$$/fd'
if grep -q 'kesh-gate-place-kesh-mariadb-dev.lock' <<<"$SORTIE" && ! grep -q 'guichet' <<<"$SORTIE"; then
  ok "verrou de place ouvert, guichet fermé"
else
  fail "descripteurs de la commande : « $SORTIE »"
fi

nouveau_cas "vrai flock : une place tenue par une autre exécution"
if command -v flock >/dev/null 2>&1; then
  (
    env KESH_DOCKER="$BIN/docker" KESH_MEMINFO="$ETAT/meminfo" KESH_GATE_LOCK_DIR="$ETAT/verrous" \
      bash "$SCRIPT" sh -c "touch '$ETAT/tenue'; sleep 3" > /dev/null 2>&1
  ) &
  for _ in $(seq 1 50); do [ -f "$ETAT/tenue" ] && break; sleep 0.1; done
  lance KESH_FLOCK=flock KESH_SLEEP=sleep KESH_GATE_PAUSE=1 KESH_GATE_ATTENTE_MAX=1 -- true
  attendu 75 - "la seconde exécution attend, puis renonce"
  wait
  lance KESH_FLOCK=flock -- sh -c "$MONTRE"
  attendu 0 "C=kesh-mariadb-dev P=3306 R=1" "la place se reprend une fois rendue"
else
  echo "    – sauté : flock absent"
fi

nouveau_cas "aucun chemin de poste ni place codée en dur"
if grep -nE '/home/|kesh-mariadb-dev[0-9]|330[7-9]|3310' "$SCRIPT"; then
  fail "le script nomme un chemin ou une place propre à un poste"
else
  ok "rien de propre à un poste"
fi

echo
if [ "$ECHECS" -eq 0 ]; then
  echo "gate-place.test.sh : $CAS cas, aucune assertion en échec"
else
  echo "gate-place.test.sh : $CAS cas, $ECHECS assertion(s) en échec"
  exit 1
fi
