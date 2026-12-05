//! IPC léger pour piloter l'instance Binamp en cours (ou ouvrir des fichiers sans doublon) :
//! socket Unix sous Linux/macOS, boucle locale TCP (`127.0.0.1`) sous Windows.

use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{BufRead, BufReader, Write};
#[cfg(not(unix))]
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, TcpStream};
#[cfg(unix)]
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

fn vrai_defaut() -> bool {
    true
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum MessageIpc {
    Ouvrir {
        chemins: Vec<PathBuf>,
        remplacer: bool,
        #[serde(default = "vrai_defaut")]
        lancer: bool,
    },
    PlayPause,
    Stop,
    Suivant,
    Precedent,
    BasculerLeger,
    DemanderEtat,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ReponseIpc {
    pub ok: bool,
    pub message: String,
}

pub fn chemin_socket() -> PathBuf {
    let base = dirs::runtime_dir()
        .or_else(dirs::cache_dir)
        .unwrap_or_else(std::env::temp_dir);
    #[cfg(unix)]
    {
        base.join("binamp").join("ipc.sock")
    }
    #[cfg(not(unix))]
    {
        base.join("binamp").join("ipc.port")
    }
}

/// Tente d'envoyer une commande à une instance Binamp déjà lancée.
pub fn envoyer_instance_active(msg: &MessageIpc) -> Option<ReponseIpc> {
    #[cfg(unix)]
    {
        let chemin = chemin_socket();
        let mut flux = UnixStream::connect(&chemin).ok()?;
        let _ = flux.set_read_timeout(Some(Duration::from_millis(800)));
        let _ = flux.set_write_timeout(Some(Duration::from_millis(800)));
        let ligne = serde_json::to_string(msg).ok()?;
        writeln!(flux, "{ligne}").ok()?;
        flux.flush().ok()?;

        let mut lecteur = BufReader::new(flux);
        let mut rep = String::new();
        lecteur.read_line(&mut rep).ok()?;
        serde_json::from_str::<ReponseIpc>(rep.trim()).ok()
    }
    #[cfg(not(unix))]
    {
        let chemin = chemin_socket();
        let port: u16 = fs::read_to_string(&chemin).ok()?.trim().parse().ok()?;
        // Sur Windows, TcpStream::connect sur un port loopback fermé attend ~2 s de retransmissions SYN :
        // borner l'essai à 80 ms (un serveur local répond en < 1 ms).
        let addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), port);
        let mut flux = TcpStream::connect_timeout(&addr, Duration::from_millis(80)).ok()?;
        let _ = flux.set_read_timeout(Some(Duration::from_millis(800)));
        let _ = flux.set_write_timeout(Some(Duration::from_millis(800)));
        let ligne = serde_json::to_string(msg).ok()?;
        writeln!(flux, "{ligne}").ok()?;
        flux.flush().ok()?;

        let mut lecteur = BufReader::new(flux);
        let mut rep = String::new();
        lecteur.read_line(&mut rep).ok()?;
        serde_json::from_str::<ReponseIpc>(rep.trim()).ok()
    }
}

/// Démarre l'écouteur IPC sur un fil dédié.
pub fn demarrer_serveur(
    envoi: Sender<MessageIpc>,
    reveil: Arc<dyn Fn() + Send + Sync>,
) {
    let chemin = chemin_socket();
    if let Some(parent) = chemin.parent() {
        let _ = fs::create_dir_all(parent);
    }

    #[cfg(unix)]
    {
        if chemin.exists() {
            if UnixStream::connect(&chemin).is_err() {
                let _ = fs::remove_file(&chemin);
            } else {
                return;
            }
        }

        let Ok(ecoute) = UnixListener::bind(&chemin) else {
            return;
        };

        let _ = thread::Builder::new()
            .name("binamp-ipc".into())
            .spawn(move || {
                for connexion in ecoute.incoming() {
                    let Ok(mut flux) = connexion else {
                        continue;
                    };
                    let Ok(clone) = flux.try_clone() else {
                        continue;
                    };
                    let mut lecteur = BufReader::new(clone);
                    let mut ligne = String::new();
                    if lecteur.read_line(&mut ligne).is_ok() {
                        if let Ok(msg) = serde_json::from_str::<MessageIpc>(ligne.trim()) {
                            let _ = envoi.send(msg);
                            reveil();
                            let rep = ReponseIpc {
                                ok: true,
                                message: "commande transmise".into(),
                            };
                            if let Ok(js) = serde_json::to_string(&rep) {
                                let _ = writeln!(flux, "{js}");
                            }
                        }
                    }
                }
            });
    }

    #[cfg(not(unix))]
    {
        // Tout se fait sur le fil de fond : sur Windows, tester un ancien port loopback fermé bloque sinon le thread UI.
        let _ = thread::Builder::new()
            .name("binamp-ipc".into())
            .spawn(move || {
                if let Ok(contenu) = fs::read_to_string(&chemin) {
                    if let Ok(port) = contenu.trim().parse::<u16>() {
                        let addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), port);
                        if TcpStream::connect_timeout(&addr, Duration::from_millis(80)).is_ok() {
                            return;
                        }
                    }
                }

                let Ok(ecoute) = TcpListener::bind(("127.0.0.1", 0)) else {
                    return;
                };
                let Ok(addr) = ecoute.local_addr() else {
                    return;
                };
                let _ = fs::write(&chemin, addr.port().to_string());

                for connexion in ecoute.incoming() {
                    let Ok(mut flux) = connexion else {
                        continue;
                    };
                    let Ok(clone) = flux.try_clone() else {
                        continue;
                    };
                    let mut lecteur = BufReader::new(clone);
                    let mut ligne = String::new();
                    if lecteur.read_line(&mut ligne).is_ok() {
                        if let Ok(msg) = serde_json::from_str::<MessageIpc>(ligne.trim()) {
                            let _ = envoi.send(msg);
                            reveil();
                            let rep = ReponseIpc {
                                ok: true,
                                message: "commande transmise".into(),
                            };
                            if let Ok(js) = serde_json::to_string(&rep) {
                                let _ = writeln!(flux, "{js}");
                            }
                        }
                    }
                }
            });
    }
}
