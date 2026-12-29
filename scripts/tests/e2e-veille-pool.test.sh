#!/usr/bin/env bash
# e2e-veille-pool.test.sh — éprouve `scripts/e2e-veille-pool.sh` avec un client SQL factice (aucune base,
# aucun docker réel : le client de la plupart des cas est factice) ; les cas 10 et 11 placent un faux `docker` et un faux
# `mariadb` en tête du PATH pour éprouver les deux vraies commandes construites. Lançable seul :
# `bash scripts/tests/e2e-veille-pool.test.sh`. Ce test n'est pas lancé par la CI (`.github/workflows/ci.yml`).
set -euo pipefail

SCRIPTS_DIR="$(cd "$(dirname "$0")/.." && pwd)"
VEILLE="$SCRIPTS_DIR/e2e-veille-pool.sh"
WORK=$(mktemp -d "${TMPDIR:-/tmp}/e2e-veille-test.XXXXXX")
trap 'rm -rf "$WORK"' EXIT
ECHECS=0
fail() { echo "    ✗ $*"; ECHECS=$((ECHECS + 1)); }
ok() { echo "    ✓ $*"; }

# Client factice : consigne son argv et rend trois lignes de relevé.
cat > "$WORK/client" <<'FACTICE'
#!/usr/bin/env bash
echo "ARGV $*" >> "$STUB_LOG"
if [ -n "${STUB_SANS_PROCESS:-}" ] && [[ "$*" == *innodb_trx* ]]; then echo "ERROR 1227 (42000): Access denied; you need the PROCESS privilege" >&2; exit 1; fi
if [ -n "${STUB_ECHEC:-}" ]; then echo "ERROR 2002 : refus factice" >&2; exit 1; fi
if [ -n "${STUB_DORT:-}" ]; then exec sleep 30; fi
case "$*" in
  *"'processlist'"*) printf 'processlist\t11\tkesh\tSleep\t5\t\t\n' ;;
  *innodb_trx*) printf 'innodb_trx\t12\tRUNNING\t2026-12-22 10:00:00\t\tUPDATE x\n' ;;
  *) printf 'threads_connected\t7\n' ;;
esac
FACTICE
chmod +x "$WORK/client"
export STUB_LOG="$WORK/stub.log"
export KESH_VEILLE_CLIENT="$WORK/client"
SECRET='mdp-distinctif-111-3-Xk9'

echo "cas 1 : arguments manquants et mot de passe absent refusés"
if MSG=$(MYSQL_PWD=x timeout 10 bash "$VEILLE" --hote h --utilisateur u 2>&1); then fail "sans --sortie accepté"
elif grep -qF -- "--sortie est obligatoire" <<< "$MSG"; then ok "sans --sortie refusé, pour la bonne raison"
else fail "sans --sortie refusé pour une autre raison : ${MSG:0:80}"; fi
if env -u MYSQL_PWD timeout 10 bash "$VEILLE" --sortie "$WORK/a.tsv" --hote h --utilisateur u 2>/dev/null; then fail "sans MYSQL_PWD accepté"; else ok "sans MYSQL_PWD refusé"; fi
if MYSQL_PWD=x timeout 10 bash "$VEILLE" --sortie "$WORK/a.tsv" --hote h --utilisateur u --utilisateur-session "a'; DROP" 2>/dev/null; then fail "utilisateur injectable accepté"; else ok "utilisateur hors liste blanche refusé"; fi

echo "cas 2 : s'arrête à la fin du PID suivi et relève les trois sources"
sleep 3 & PIDSUIVI=$!
MYSQL_PWD="$SECRET" timeout 20 bash "$VEILLE" --sortie "$WORK/b.tsv" --pid "$PIDSUIVI" --hote h --utilisateur u > "$WORK/b.out" 2>&1 || fail "code de sortie non nul"
grep -q $'\tprocesslist\t11' "$WORK/b.tsv" && ok "processlist relevée" || fail "processlist absente"
grep -q $'\tinnodb_trx\t12' "$WORK/b.tsv" && ok "innodb_trx relevée" || fail "innodb_trx absente"
grep -q $'\tthreads_connected\t7' "$WORK/b.tsv" && ok "Threads_connected relevé" || fail "Threads_connected absent"
tail -n 1 "$WORK/b.tsv" | grep -q "fin du pid $PIDSUIVI" && ok "dernière ligne : fin du pid" || fail "pas de ligne de fin"
[ "$(grep -c $'\tthreads_connected' "$WORK/b.tsv")" -ge 2 ] && ok "au moins deux relevés en 3 s" || fail "moins de deux relevés"

echo "cas 3 : arrêt propre sur SIGTERM"
MYSQL_PWD="$SECRET" bash "$VEILLE" --sortie "$WORK/c.tsv" --hote h --utilisateur u &
V=$!
( sleep 20; kill -KILL "$V" 2>/dev/null ) & GARDE=$!
sleep 2; kill -TERM "$V"; wait "$V" || fail "sortie non nulle sur SIGTERM"
kill "$GARDE" 2>/dev/null || true
tail -n 1 "$WORK/c.tsv" | grep -q $'\tveille\tfin\tsignal' && ok "fin sur signal consignée" || fail "pas de fin sur signal"

echo "cas 4 : le mot de passe n'apparaît ni dans l'argv ni dans le relevé (le chemin ERREUR : cas 5)"
if grep -rqF "$SECRET" "$WORK/b.tsv" "$WORK/c.tsv" "$STUB_LOG" "$WORK/b.out"; then fail "mot de passe divulgué"; else ok "mot de passe absent des traces"; fi

echo "cas 5 : une erreur du client est consignée sans arrêter la veille"
sleep 2 & P2=$!
STUB_ECHEC=1 MYSQL_PWD="$SECRET" timeout 20 bash "$VEILLE" --sortie "$WORK/d.tsv" --pid "$P2" --hote h --utilisateur u >/dev/null 2>&1 || fail "code non nul sur erreur du client"
grep -q $'\tERREUR\t' "$WORK/d.tsv" && ok "erreur consignée" || fail "erreur non consignée"
if grep -qF "$SECRET" "$WORK/d.tsv"; then fail "mot de passe dans le relevé d'erreur"; else ok "chemin ERREUR : mot de passe absent du relevé"; fi
grep -qF "refus factice" "$WORK/d.tsv" && ok "message du client recopié au relevé" || fail "message du client absent du relevé"

echo "cas 6 : un relevé existant n'est jamais écrasé"
if MYSQL_PWD=x timeout 10 bash "$VEILLE" --sortie "$WORK/b.tsv" --hote h --utilisateur u 2>/dev/null; then fail "écrasement accepté"; else ok "écrasement refusé"; fi

echo "cas 7 : sans le privilège PROCESS, innodb_trx est en ERREUR mais les deux autres relevés continuent"
sleep 2 & P3=$!
STUB_SANS_PROCESS=1 MYSQL_PWD="$SECRET" timeout 20 bash "$VEILLE" --sortie "$WORK/e.tsv" --pid "$P3" --hote h --utilisateur u >/dev/null 2>&1 || fail "code non nul"
grep -q $'\tERREUR\tinnodb_trx\t' "$WORK/e.tsv" && ok "innodb_trx en ERREUR" || fail "ERREUR innodb_trx absente"
grep -q $'\tprocesslist\t11' "$WORK/e.tsv" && grep -q $'\tthreads_connected\t7' "$WORK/e.tsv" && ok "processlist et Threads_connected relevés" || fail "relevés masqués"

echo "cas 8 : la requête processlist relève DB et HOST, dans cet ordre (cas indépendant des précédents)"
STUB_LOG_SAVE=$STUB_LOG; export STUB_LOG="$WORK/stub8.log"
sleep 2 & P8=$!
MYSQL_PWD="$SECRET" timeout 20 bash "$VEILLE" --sortie "$WORK/h.tsv" --pid "$P8" --hote h --utilisateur u >/dev/null 2>&1 || fail "code non nul"
grep -qE "ID, USER, IFNULL\(DB,''\), HOST, COMMAND" "$STUB_LOG" && ok "DB et HOST dans la requête processlist" || fail "DB ou HOST absents de la requête"

export STUB_LOG=$STUB_LOG_SAVE

echo "cas 9 : un client qui dort plus que la borne est tué, consigné en ERREUR, et l'arrêt reste rapide"
MYSQL_PWD="$SECRET" STUB_DORT=1 KESH_VEILLE_BORNE=1 bash "$VEILLE" --sortie "$WORK/i.tsv" --hote h --utilisateur u &
V8=$!
( sleep 25; kill -KILL "$V8" 2>/dev/null ) & GARDE8=$!
sleep 6; T0=$SECONDS; kill -TERM "$V8"; wait "$V8" || fail "sortie non nulle sur SIGTERM"
DUREE=$((SECONDS - T0)); kill "$GARDE8" 2>/dev/null || true
grep -q $'\tERREUR\t.*délai de 1 s dépassé' "$WORK/i.tsv" && ok "client bloqué consigné en ERREUR" || fail "pas d'ERREUR de délai"
[ "$(grep -c $'\tERREUR\t' "$WORK/i.tsv")" -ge 4 ] && ok "la veille continue après chaque blocage" || fail "la veille n'a pas continué"
[ "$DUREE" -le 3 ] && ok "arrêt en ${DUREE} s malgré un client qui dort 30 s" || fail "arrêt trop lent : ${DUREE} s"
tail -n 1 "$WORK/i.tsv" | grep -q $'\tveille\tfin\tsignal' && ok "fin sur signal consignée" || fail "pas de fin sur signal"

# Cas 10 et 11 : sans KESH_VEILLE_CLIENT, avec un faux `docker` et un faux `mariadb` en tête du PATH ; ils consignent
# leur argv (le nom de la commande en tête) et leur environnement MYSQL_PWD, puis rendent des lignes de relevé.
mkdir "$WORK/bin"
for CMD in docker mariadb; do
  cat > "$WORK/bin/$CMD" <<'FAUX'
#!/usr/bin/env bash
echo "$(basename "$0") $*" >> "$FAUX_LOG"
echo "ENV_PWD=${MYSQL_PWD:-}" >> "$FAUX_LOG"
case "$*" in
  *"'processlist'"*) printf 'processlist\t11\tkesh\tkesh_e2e\th:1\tSleep\t5\t\t\n' ;;
  *innodb_trx*) printf 'innodb_trx\t12\tRUNNING\t2026-12-22 10:00:00\t\tUPDATE x\n' ;;
  *) printf 'threads_connected\t7\n' ;;
esac
FAUX
  chmod +x "$WORK/bin/$CMD"
done
echo "cas 9 bis : chaque session est rattachée au processus qui tient son port source (#2211)"
cat > "$WORK/client-ports" <<'FACTICE'
#!/usr/bin/env bash
case "$*" in
  *"'processlist'"*) printf 'processlist\t21\tkesh\tkesh_e2e\t172.20.0.1:40001\tSleep\t5\t\t\nprocesslist\t22\tkesh\tkesh_e2e\t172.20.0.1:40002\tSleep\t9\t\t\nprocesslist\t23\tkesh\t\tlocalhost\tQuery\t0\t\tSELECT 1\nprocesslist\t24\tkesh\tkesh_e2e\t172.20.0.1:40005\tSleep\t1\t\t\n' ;;
  *) printf 'threads_connected\t7\n' ;;
esac
FACTICE
cat > "$WORK/ss" <<'FACTICE'
#!/usr/bin/env bash
cat <<'LIGNES'
ESTAB 0 0 172.20.0.1:40001 172.20.0.2:3306 users:(("kesh-api",pid=111,fd=9))
ESTAB 0 0 172.20.0.1:40002 172.20.0.2:3306
ESTAB 0 0 [::ffff:172.20.0.1]:40005 [::ffff:172.20.0.2]:3306 users:(("java",pid=555,fd=9))
ESTAB 0 0 127.0.0.1:40002 127.0.0.1:3309 users:(("tiers",pid=666,fd=9))
ESTAB 0 0 127.0.0.1:40003 127.0.0.1:3309 users:(("node",pid=222,fd=20),("node",pid=223,fd=20))
ESTAB 0 0 127.0.0.1:40004 127.0.0.1:443 users:(("autre",pid=333,fd=1))
LISTEN 0 0 127.0.0.1:3306 0.0.0.0:* users:(("serveur",pid=444,fd=1))
LIGNES
FACTICE
chmod +x "$WORK/client-ports" "$WORK/ss"
sleep 1 & P9=$!
KESH_VEILLE_CLIENT="$WORK/client-ports" KESH_VEILLE_SS="$WORK/ss" MYSQL_PWD="$SECRET" timeout 20 bash "$VEILLE" --sortie "$WORK/j.tsv" --pid "$P9" --hote h --port 3309 --utilisateur u >/dev/null 2>&1 || fail "code non nul"
grep -qP '\tprocesslist\t21\t.*\tkesh-api/111$' "$WORK/j.tsv" && ok "session rattachée au processus de son port" || fail "session 21 non rattachée"
[ "$(grep -cP '\tprocesslist\t2[23]\t.*\t\?$' "$WORK/j.tsv")" -ge 2 ] && ok "client inconnu dit « ? »" || fail "client inconnu mal dit"
grep -qP '\tprocesslist\t24\t.*\tjava/555$' "$WORK/j.tsv" && ok "adresse notée en IPv6 (::ffff:) rapprochée" || fail "session 24 non rattachée"
grep -qP '\tprocesslist\t.*\ttiers/666$' "$WORK/j.tsv" && fail "même port, autre adresse : un tiers est nommé" || ok "même port vers une autre adresse : aucun tiers nommé"
grep -qP '\tclient\t127.0.0.1:40003\t127.0.0.1:3309\tnode/222$' "$WORK/j.tsv" && ok "connexion par le port publié relevée" || fail "ligne client absente"
grep -qE '40004|serveur' "$WORK/j.tsv" && fail "connexion étrangère à la base relevée" || ok "connexions étrangères à la base ignorées"
sleep 1 & P9=$!
KESH_VEILLE_CLIENT="$WORK/client-ports" KESH_VEILLE_SS="$WORK/absent" MYSQL_PWD="$SECRET" timeout 20 bash "$VEILLE" --sortie "$WORK/k.tsv" --pid "$P9" --hote h --utilisateur u >/dev/null 2>&1 || fail "code non nul sans ss"
grep -qP '\tprocesslist\t21\t.*\t\?$' "$WORK/k.tsv" && ok "sans ss, la veille continue" || fail "sans ss, relevé perdu"

export -n KESH_VEILLE_CLIENT; unset KESH_VEILLE_CLIENT

echo "cas 10 : --conteneur passe par docker exec, sans mot de passe en argument"
export FAUX_LOG="$WORK/faux-docker.log"
sleep 2 & P4=$!
PATH="$WORK/bin:$PATH" MYSQL_PWD="$SECRET" timeout 20 bash "$VEILLE" --sortie "$WORK/f.tsv" --pid "$P4" --conteneur cnt --utilisateur u >/dev/null 2>&1 || fail "code non nul (conteneur)"
grep -q '^docker exec -e MYSQL_PWD cnt mariadb ' "$FAUX_LOG" && ok "docker exec -e MYSQL_PWD (sans valeur) vers le conteneur" || fail "commande docker inattendue : $(head -n 1 "$FAUX_LOG")"
grep -q '^mariadb ' "$FAUX_LOG" && fail "mariadb appelé en direct avec --conteneur" || ok "mariadb non appelé en direct"
grep -F "$SECRET" "$FAUX_LOG" | grep -v '^ENV_PWD=' >/dev/null && fail "mot de passe dans l'argv de docker" || ok "aucun argument de docker ne porte le mot de passe"
grep -q -- '--connect-timeout=5' "$FAUX_LOG" && ok "délai de connexion posé" || fail "pas de --connect-timeout"

echo "cas 11 : --hote passe par mariadb, sans mot de passe en argument"
export FAUX_LOG="$WORK/faux-mariadb.log"
sleep 2 & P5=$!
PATH="$WORK/bin:$PATH" MYSQL_PWD="$SECRET" timeout 20 bash "$VEILLE" --sortie "$WORK/g.tsv" --pid "$P5" --hote hh --port 3307 --utilisateur u >/dev/null 2>&1 || fail "code non nul (hôte)"
grep -q '^mariadb --connect-timeout=5 -h hh -P 3307 -u u ' "$FAUX_LOG" && ok "mariadb -h hh -P 3307" || fail "commande mariadb inattendue : $(head -n 1 "$FAUX_LOG")"
grep -q '^docker ' "$FAUX_LOG" && fail "docker appelé avec --hote" || ok "docker non appelé"
grep -F "$SECRET" "$FAUX_LOG" | grep -v '^ENV_PWD=' >/dev/null && fail "mot de passe dans l'argv de mariadb" || ok "aucun argument de mariadb ne porte le mot de passe"
grep -q "^ENV_PWD=$SECRET" "$FAUX_LOG" && ok "le mot de passe passe par l'environnement" || fail "MYSQL_PWD absent de l'environnement du client"

[ "$ECHECS" -eq 0 ] && { echo "OK"; exit 0; } || { echo "$ECHECS échec(s)"; exit 1; }
