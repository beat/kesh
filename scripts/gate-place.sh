#!/usr/bin/env bash
# gate-place.sh — prend une PLACE de gate libre, attend s'il le faut, puis lance la
# commande donnée avec `KESH_DB_CONTAINER` et `KESH_DB_PORT` posés pour elle.
#
# Une place est un serveur MariaDB de dev à soi (un conteneur, son port publié) sur
# lequel ne tourne qu'une exécution lourde à la fois. Les places se décrivent par
# `KESH_GATE_PLACES` ; par défaut, la seule du dépôt : le service `mariadb` de
# `docker-compose.dev.yml` (`kesh-mariadb-dev`, port 3306). `docs/testing.md`
# § « Places de gate et gates en parallèle » explique la méthode.
#
# Ordre des opérations :
#   1. le GUICHET : un verrou `flock` bloquant, commun à toutes les places. Un seul
#      appel à la fois cherche une place ; les autres attendent derrière lui ;
#   2. au guichet, tant qu'il n'a pas de place : plancher de mémoire disponible
#      (`MemAvailable`), puis chaque place dans l'ordre de la liste — conteneur en
#      marche et verrou de la place libre (`flock -n`). Une place en redémarrage
#      s'attend ; une place arrêtée, absente ou hors service (verrou impossible à
#      ouvrir, port introuvable) est sautée. Sinon, une pause, et l'on recommence ;
#   3. la place prise, le guichet se rend, et la commande REMPLACE le script
#      (`exec`) en gardant le verrou de sa place : il tombe avec le dernier processus
#      qui détient le descripteur — la commande et tout ce qu'elle lance en tâche de
#      fond sans fermer ce descripteur.
#
# Ce que le script ne fait pas : il ne crée, ne redémarre ni ne modifie aucun
# conteneur, n'ouvre aucune base, et ne réécrit pas les scripts qu'il lance. Une
# commande qui vise `kesh-mariadb-dev` ou le port 3306 en dur (c'est le cas de
# `scripts/gate-ci.sh`) doit être enveloppée : cf. la section de `docs/testing.md`.
#
# Injections de test : KESH_DOCKER, KESH_FLOCK, KESH_MEMINFO, KESH_SLEEP.
#
# Codes, pris à `sysexits.h` pour ne pas se confondre avec ceux des commandes
# lancées (`scripts/gate-ci.sh` rend 2, 3, 4, 5 pour lui-même) : 64 usage ou
# configuration refusée, 69 aucune place en marche et utilisable (ou docker
# injoignable, ou guichet refusé), 75 attente dépassée (`KESH_GATE_ATTENTE_MAX`) ;
# sinon, celui de la commande.
#
# Ce que le script ne vérifie pas : qu'un conteneur de la liste est bien une place
# (un serveur de dev voué aux gates) — il prend ce qu'on lui nomme ; et qu'une place
# en boucle de redémarrage finira par démarrer — il l'attend, sans fin si
# `KESH_GATE_ATTENTE_MAX` vaut 0, et peut la prendre pendant un bref passage en
# `running`.

set -uo pipefail

aide() {
  cat <<'AIDE'
Usage : scripts/gate-place.sh [--help] [--] <commande> [arguments…]

Prend une place de gate libre (un serveur MariaDB de dev, une exécution à la fois),
attend qu'il y en ait une, puis lance <commande> avec, dans son environnement :

  KESH_DB_CONTAINER   le conteneur de la place          (ex. kesh-mariadb-dev)
  KESH_DB_PORT        son port publié sur 127.0.0.1     (ex. 3306)
  KESH_GATE_PLACE     le rang de la place dans la liste (1, 2, …)

Variables :
  KESH_GATE_PLACES         places, séparées par des espaces ou des virgules, chacune
                           « conteneur[:port] » ; sans port, il est lu par
                           `docker port <conteneur> 3306/tcp`.
                           Défaut : « kesh-mariadb-dev:3306 », le service du dépôt.
  KESH_GATE_LOCK_DIR       dossier des verrous ; tous les appels qui se partagent les
                           places doivent nommer le même. Défaut : ${TMPDIR:-/tmp}.
  KESH_GATE_MEM_MIN_MIO    aucune place ne se prend sous ce MemAvailable, en Mio.
                           Défaut : 6144 (6 Gio) ; 0 désactive le plancher.
  KESH_GATE_PAUSE          secondes entre deux essais. Défaut : 10.
  KESH_GATE_ATTENTE_MAX    attente maximale en secondes, guichet compris ;
                           0 = sans limite (défaut). Dépassée : code 75. Une
                           place en boucle de redémarrage s'attend jusque-là.

Le script ne vérifie pas qu'un conteneur nommé est bien une place : il prend ce
qu'on lui nomme.

Exemples :
  scripts/gate-place.sh scripts/test-fast.sh
  KESH_GATE_PLACES="mariadb-a:3401 mariadb-b:3402" \
    scripts/gate-place.sh sh -c 'docker exec "$KESH_DB_CONTAINER" mariadb -e "select 1"'

Codes : 64 usage, 69 aucune place en marche et utilisable (ou docker injoignable,
ou guichet refusé), 75 attente dépassée ; sinon celui de la commande. Méthode : docs/testing.md § « Places de gate et gates en parallèle ».
AIDE
}

refus() {
  echo "gate-place : refus : $1" >&2
  exit "$2"
}

case "${1:-}" in
  -h|--help) aide; exit 0 ;;
  --) shift ;;
  -*) refus "option inconnue « $1 » (--help)" 64 ;;
esac
[ $# -gt 0 ] || { aide >&2; exit 64; }

DOCKER=${KESH_DOCKER:-docker}
FLOCK=${KESH_FLOCK:-flock}
MEMINFO=${KESH_MEMINFO:-/proc/meminfo}
SLEEP=${KESH_SLEEP:-sleep}

PLACES=${KESH_GATE_PLACES:-kesh-mariadb-dev:3306}
LOCK_DIR=${KESH_GATE_LOCK_DIR:-${TMPDIR:-/tmp}}
MEM_MIN_MIO=${KESH_GATE_MEM_MIN_MIO:-6144}
PAUSE=${KESH_GATE_PAUSE:-10}
ATTENTE_MAX=${KESH_GATE_ATTENTE_MAX:-0}

for v in MEM_MIN_MIO PAUSE ATTENTE_MAX; do
  [[ "${!v}" =~ ^[0-9]+$ ]] || refus "KESH_GATE_${v} « ${!v} » : un entier positif est attendu" 64
done
[ -d "$LOCK_DIR" ] && [ -w "$LOCK_DIR" ] || refus "dossier de verrous « $LOCK_DIR » absent ou non inscriptible" 64

# --- Les places --------------------------------------------------------------
CONTENEURS=()
PORTS=()
for p in ${PLACES//,/ }; do
  c=${p%%:*}
  port=
  [ "$c" = "$p" ] || port=${p#*:}
  [[ "$c" =~ ^[A-Za-z0-9][A-Za-z0-9_.-]*$ ]] || refus "place « $p » : nom de conteneur invalide" 64
  [ -z "$port" ] || [[ "$port" =~ ^[0-9]+$ ]] || refus "place « $p » : port invalide" 64
  CONTENEURS+=("$c")
  PORTS+=("$port")
done
[ ${#CONTENEURS[@]} -gt 0 ] || refus "KESH_GATE_PLACES ne nomme aucune place" 64

# États des conteneurs, relus à chaque tour : une ligne « nom état » par conteneur.
# Docker injoignable (démon arrêté, socket interdit) se dit comme tel : ce n'est pas
# « aucune place en marche ».
lire_etats() {
  ETATS=$("$DOCKER" ps -a --format '{{.Names}} {{.State}}' 2>/dev/null) \
    || refus "docker injoignable (« $DOCKER ps » a échoué) : démon arrêté, ou socket interdit" 69
}
etat_de() {
  awk -v n="$1" '$1 == n { print $2; trouve = 1; exit } END { if (!trouve) print "absent" }' <<<"$ETATS"
}

port_de() {
  local sortie
  sortie=$("$DOCKER" port "$1" 3306/tcp 2>/dev/null | head -n1) || return 1
  sortie=${sortie##*:}
  [[ "$sortie" =~ ^[0-9]+$ ]] && echo "$sortie"
}

# MemAvailable en Mio ; un fichier illisible compte pour zéro (on attend plutôt que
# de démarrer à l'aveugle).
mem_ok() {
  [ "$MEM_MIN_MIO" -eq 0 ] && return 0
  local kio
  kio=$(awk '/^MemAvailable:/ { print $2; exit }' "$MEMINFO" 2>/dev/null)
  [[ "${kio:-}" =~ ^[0-9]+$ ]] || kio=0
  [ $((kio / 1024)) -ge "$MEM_MIN_MIO" ]
}

DEBUT=$SECONDS
delai_depasse() {
  [ "$ATTENTE_MAX" -gt 0 ] && [ $((SECONDS - DEBUT)) -ge "$ATTENTE_MAX" ]
}

# --- Le guichet --------------------------------------------------------------
exec {GUICHET}>>"$LOCK_DIR/kesh-gate-guichet.lock" || refus "verrou du guichet impossible à ouvrir" 64
if [ "$ATTENTE_MAX" -gt 0 ]; then
  "$FLOCK" -w "$ATTENTE_MAX" "$GUICHET" || refus "attente du guichet dépassée (${ATTENTE_MAX} s)" 75
else
  "$FLOCK" "$GUICHET" || refus "verrou du guichet refusé" 69
fi

# Une place hors service — fichier de verrou impossible à ouvrir, port introuvable —
# est écartée pour tout l'appel, dite une fois, et ne compte plus parmi les places
# utilisables : sans quoi l'appel attendrait sans fin une place qu'il ne peut prendre.
declare -A HORS_SERVICE=()
hors_service() {
  HORS_SERVICE[$1]=$2
  echo "gate-place : place « $1 » écartée : $2" >&2
}

dit_attente=
while :; do
  if mem_ok; then
    lire_etats
    vivantes=0
    redemarrent=
    bilan=
    for i in "${!CONTENEURS[@]}"; do
      c=${CONTENEURS[$i]}
      if [ -n "${HORS_SERVICE[$c]:-}" ]; then
        bilan+=" $c (${HORS_SERVICE[$c]})"
        continue
      fi
      etat=$(etat_de "$c")
      case "$etat" in
        running) ;;
        restarting) redemarrent+=" $c"; bilan+=" $c (en redémarrage)"; continue ;;
        *) bilan+=" $c ($etat)"; continue ;;
      esac
      verrou="$LOCK_DIR/kesh-gate-place-$c.lock"
      if ! { exec {PLACE}>>"$verrou"; } 2>/dev/null; then
        hors_service "$c" "fichier de verrou « $verrou » impossible à ouvrir (propriétaire, droits ?)"
        bilan+=" $c (${HORS_SERVICE[$c]})"
        continue
      fi
      if "$FLOCK" -n "$PLACE"; then
        port=${PORTS[$i]}
        [ -n "$port" ] || port=$(port_de "$c") || port=
        if [ -z "$port" ]; then
          exec {PLACE}>&-
          hors_service "$c" "port introuvable (docker port $c 3306/tcp)"
          bilan+=" $c (${HORS_SERVICE[$c]})"
          continue
        fi
        exec {GUICHET}>&-
        export KESH_DB_CONTAINER=$c KESH_DB_PORT=$port KESH_GATE_PLACE=$((i + 1))
        echo "gate-place : place $KESH_GATE_PLACE ($c, port $port), après $((SECONDS - DEBUT)) s d'attente" >&2
        exec "$@"
      fi
      exec {PLACE}>&-
      vivantes=$((vivantes + 1))
    done
    if [ "$vivantes" -gt 0 ]; then
      raison="toutes les places sont prises"
    elif [ -n "$redemarrent" ]; then
      raison="aucune place libre ; en redémarrage :$redemarrent"
    else
      refus "aucune place en marche et utilisable :$bilan" 69
    fi
  else
    raison="moins de ${MEM_MIN_MIO} Mio de mémoire disponible"
  fi
  delai_depasse && refus "attente dépassée (${ATTENTE_MAX} s) : $raison" 75
  if [ "$dit_attente" != "$raison" ]; then
    echo "gate-place : attente — $raison" >&2
    dit_attente=$raison
  fi
  "$SLEEP" "$PAUSE"
done
