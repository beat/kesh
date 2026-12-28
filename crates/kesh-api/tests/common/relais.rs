//! Un relais TCP devant MariaDB, pour agir **au milieu** d'un échange SQL
//! (Story 124-7) : perdre la réponse d'un `COMMIT` (#768, point 3), ou écrire
//! entre deux lectures d'un même service (#749, O1).
//!
//! Le relais transmet tout, octet pour octet, jusqu'à ce qu'il voie passer ses
//! `marqueurs`, dans l'ordre ; il joue alors son [`Geste`], **une** fois, puis
//! redevient transparent. Connexions sans TLS : le texte SQL se lit.

use std::sync::{Arc, Mutex};

use sqlx::MySqlPool;
use sqlx::mysql::{MySqlPoolOptions, MySqlSslMode};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

/// Ce que fait le relais au dernier marqueur.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Geste {
    /// Transmettre l'instruction, attendre la réponse du serveur, puis couper
    /// sans la rendre : elle a pris effet, le client l'ignore.
    CouperApres,
    /// Couper sans transmettre l'instruction : elle n'a pas pris effet.
    CouperAvant,
    /// Exécuter ce SQL par le pool direct, puis transmettre l'instruction.
    Intercaler(&'static str),
}

/// Un pool qui passe par le relais.
pub struct Relais {
    pub pool: MySqlPool,
    marqueurs_vus: Arc<Mutex<usize>>,
    attendus: usize,
}

impl Relais {
    /// Le geste a-t-il été joué ? Témoin de montage de chaque test.
    pub fn joue(&self) -> bool {
        *self.marqueurs_vus.lock().unwrap() == self.attendus
    }
}

/// Ouvre un relais devant la base de `direct`.
pub async fn relais(
    direct: &MySqlPool,
    marqueurs: &'static [&'static str],
    geste: Geste,
) -> Relais {
    let options = (*direct.connect_options()).clone();
    let serveur = (options.get_host().to_string(), options.get_port());
    let ecoute = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = ecoute.local_addr().unwrap().port();
    let vus = Arc::new(Mutex::new(0));
    let (compte, direct) = (vus.clone(), direct.clone());
    tokio::spawn(async move {
        while let Ok((client, _)) = ecoute.accept().await {
            let base = TcpStream::connect(serveur.clone()).await.unwrap();
            tokio::spawn(transmettre(
                client,
                base,
                direct.clone(),
                marqueurs,
                geste,
                compte.clone(),
            ));
        }
    });
    Relais {
        pool: MySqlPoolOptions::new()
            .max_connections(4)
            .connect_lazy_with(
                options
                    .host("127.0.0.1")
                    .port(port)
                    .ssl_mode(MySqlSslMode::Disabled),
            ),
        marqueurs_vus: vus,
        attendus: marqueurs.len(),
    }
}

async fn transmettre(
    mut client: TcpStream,
    mut base: TcpStream,
    direct: MySqlPool,
    marqueurs: &[&str],
    geste: Geste,
    vus: Arc<Mutex<usize>>,
) {
    let (mut aller, mut retour) = (vec![0u8; 65_536], vec![0u8; 65_536]);
    let mut lu: Vec<u8> = Vec::new();
    loop {
        tokio::select! {
            n = client.read(&mut aller) => {
                let Ok(n @ 1..) = n else { return };
                lu.extend_from_slice(&aller[..n]);
                if avancer(&mut lu, marqueurs, &vus) {
                    match geste {
                        Geste::CouperAvant => return,
                        Geste::CouperApres => {
                            base.write_all(&aller[..n]).await.unwrap();
                            assert!(base.read(&mut retour).await.unwrap() > 0);
                            return;
                        }
                        Geste::Intercaler(sql) => {
                            sqlx::raw_sql(sql).execute(&direct).await.expect("écriture intercalée");
                        }
                    }
                }
                if base.write_all(&aller[..n]).await.is_err() { return }
            }
            n = base.read(&mut retour) => {
                let Ok(n @ 1..) = n else { return };
                if client.write_all(&retour[..n]).await.is_err() { return }
            }
        }
    }
}

/// Avance dans les marqueurs que porte `lu` ; vrai quand le **dernier** vient
/// d'être vu. N'en garde ensuite que de quoi reconnaître un marqueur coupé.
fn avancer(lu: &mut Vec<u8>, marqueurs: &[&str], vus: &Mutex<usize>) -> bool {
    let mut vus = vus.lock().unwrap();
    while let Some(m) = marqueurs.get(*vus) {
        let Some(pos) = lu.windows(m.len()).position(|f| f == m.as_bytes()) else {
            lu.drain(..lu.len().saturating_sub(m.len() - 1));
            return false;
        };
        lu.drain(..pos + m.len());
        *vus += 1;
        if *vus == marqueurs.len() {
            return true;
        }
    }
    lu.clear();
    false
}
