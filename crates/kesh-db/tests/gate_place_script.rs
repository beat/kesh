//! Enveloppe le test shell de la file des places de gate, `scripts/gate-place.sh`,
//! pour qu'il tourne au gate (`cargo test` / nextest) et en CI.
//!
//! Le test lui-même vit dans `scripts/tests/gate-place.test.sh` : il éprouve le
//! script avec un `docker`, un `flock`, un `/proc/meminfo` et une pause factices
//! (`KESH_DOCKER`, `KESH_FLOCK`, `KESH_MEMINFO`, `KESH_SLEEP`) — jamais le vrai
//! `docker` ni un serveur MariaDB — et ses verrous dans un dossier `mktemp -d`. Trois
//! cas emploient le vrai `flock` (verrou tenu par la commande, par un processus laissé en
//! arrière-plan, et deux appels concurrents), sautés s'il manque.
//!
//! Il loge ici, à côté des enveloppes de `check-dev-grants.test.sh` et de
//! `gate-ci.test.sh`, dont il reprend la forme : les places sont des serveurs de dev
//! sur lesquels tournent les tests de ce crate. Un test shell que rien ne lance serait
//! un test muet.

use std::path::Path;
use std::process::Command;

#[test]
fn gate_place_script_takes_a_free_place_and_waits_politely() {
    let test_script =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts/tests/gate-place.test.sh");
    assert!(
        test_script.is_file(),
        "test shell introuvable : {}",
        test_script.display()
    );

    let mut commande = Command::new("bash");
    commande.arg(&test_script);
    // Le script ne doit rien hériter de l'appelant : un poste qui travaille par places
    // porte justement ces variables.
    for v in [
        "KESH_GATE_PLACES",
        "KESH_GATE_LOCK_DIR",
        "KESH_GATE_MEM_MIN_MIO",
        "KESH_GATE_PAUSE",
        "KESH_GATE_ATTENTE_MAX",
        "KESH_DB_CONTAINER",
        "KESH_DB_PORT",
        "KESH_GATE_PLACE",
        "KESH_DOCKER",
        "KESH_FLOCK",
        "KESH_MEMINFO",
        "KESH_SLEEP",
    ] {
        commande.env_remove(v);
    }
    let output = commande.output().expect("impossible de lancer bash");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "le test de gate-place.sh a échoué ({}):\n{stdout}\n{stderr}",
        output.status
    );
    // Garde contre un test muet : le résumé final doit avoir été atteint.
    assert!(
        stdout.contains("aucune assertion en échec"),
        "le test shell n'a pas rendu son résumé :\n{stdout}\n{stderr}"
    );
}
